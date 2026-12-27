//! Proof facts for native matches over fresh local constructors.
//!
//! The observer and proof model are shared by live diagnostics and the focused
//! native census seam. Diagnostics remain provisional until whole-unit
//! invalidation has finished.

use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::Rc,
};

use crate::analysis::pattern::{DeconPattern, deconstruct_pattern};
use crate::ast::{
    sexpr::{NameRes, QualifiedCallId, SExpr},
    surface::{MatchClause, Pattern, SurfaceForm},
};
use crate::codegen::names::to_js_identifier;

use super::{
    CollectedAnalysisInputs,
    local_types::{CaseRef, OwnerRef},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum UnprovedReason {
    NotFreshConstructorCall,
    ShadowedProducer,
    NonLocalProducer,
    UnsafeRepresentation,
    OpaqueEvaluation,
    ObservablePattern,
    EffectfulGuard,
    IncompleteOwnerProjection,
    ZeroFieldProducer,
    MutatedProducer,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum SubjectProof {
    Proven {
        owner: OwnerRef,
        producer_cases: Vec<CaseRef>,
    },
    Unproved(UnprovedReason),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct MissingCase {
    pub(super) name: String,
    pub(super) case: CaseRef,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct WrongOwnerArm {
    pub(super) index: usize,
    pub(super) name: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct MatchObservation {
    pub(super) root_ordinal: usize,
    pub(super) path: Vec<usize>,
    pub(super) span: crate::reader::source_loc::Span,
    /// Authenticated outer case occurrences, in source arm order. These let
    /// the applied-type checker join its expression traversal to this exact
    /// observer result without relying on spans or constructor spellings.
    pub(super) pattern_occurrences: Vec<Option<u64>>,
    pub(super) proof: SubjectProof,
    pub(super) missing: Vec<MissingCase>,
    pub(super) wrong_owner: Option<WrongOwnerArm>,
    pub(super) pending_diagnostics: Vec<crate::diagnostics::Diagnostic>,
    pub(super) explicit_any_diagnostic: Option<crate::diagnostics::Diagnostic>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct ProducerScope {
    shadowed: HashSet<String>,
    namespace_aliases: std::collections::HashMap<String, OwnerRef>,
    frozen_instance_bindings: std::collections::HashMap<String, OwnerRef>,
    frozen_owners: HashMap<String, OwnerRef>,
    frozen_flat_cases: HashMap<String, (OwnerRef, bool)>,
    frozen_singletons: HashSet<(OwnerRef, String)>,
    frozen_constructors: HashSet<(OwnerRef, String)>,
    frozen_profile_diagnostics: Rc<RefCell<Vec<crate::diagnostics::Diagnostic>>>,
    explicit_any_formals: HashSet<String>,
    producer_bindings: std::collections::HashMap<String, ProducerBindingId>,
    producer_facts: std::collections::HashMap<ProducerBindingId, ProducerFact>,
    origin_bindings: std::collections::HashMap<String, ProducerBindingId>,
    binding_origins: std::collections::HashMap<ProducerBindingId, ValueOrigins>,
    invalidated_value_origins: Rc<RefCell<HashSet<ValueOriginId>>>,
    singleton_representatives:
        Rc<RefCell<std::collections::HashMap<CaseRef, HashSet<ValueOriginId>>>>,
    derived_origins: Rc<RefCell<std::collections::HashMap<ValueOriginId, HashSet<ValueOriginId>>>>,
    expression_facts: SharedExpressionFacts,
    expression_origins: SharedExpressionOrigins,
    capture_origins: std::collections::HashMap<String, ValueOrigins>,
    pending_captures: std::collections::HashMap<String, Rc<Cell<bool>>>,
    in_deferred_callable: bool,
    opaque_eval: Rc<Cell<bool>>,
    invalidated_producers: Rc<RefCell<HashSet<String>>>,
    deferred_callables: Vec<HashSet<String>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct ProducerBindingId {
    root: usize,
    path: Vec<usize>,
    slot: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum ValueOriginId {
    Qualified(QualifiedCallId),
    Join { root: usize, path: Vec<usize> },
}

#[derive(Clone, Debug)]
struct ProducerCaseFact {
    case: CaseRef,
    singleton: bool,
    is_instance: bool,
    source_origins: HashSet<ValueOriginId>,
}

#[derive(Clone, Debug)]
struct ProducerFact {
    token: ValueOriginId,
    cases: Vec<ProducerCaseFact>,
}

#[derive(Clone, Debug, Default)]
struct ValueOrigins {
    values: HashSet<ValueOriginId>,
    singleton_cases: HashSet<CaseRef>,
}

type SharedExpressionFacts = Rc<RefCell<HashMap<(usize, Vec<usize>), ProducerFact>>>;
type SharedExpressionOrigins = Rc<RefCell<HashMap<(usize, Vec<usize>), ValueOrigins>>>;

impl ValueOrigins {
    fn from_producer_fact(fact: &ProducerFact) -> Self {
        let mut origins = Self {
            values: HashSet::from([fact.token.clone()]),
            singleton_cases: HashSet::new(),
        };
        for producer_case in &fact.cases {
            origins
                .values
                .extend(producer_case.source_origins.iter().cloned());
            if producer_case.singleton {
                origins.singleton_cases.insert(producer_case.case.clone());
            }
        }
        origins
    }

    fn join(facts: &[ValueOrigins]) -> Option<Self> {
        let mut joined = Self::default();
        for fact in facts {
            joined.values.extend(fact.values.iter().cloned());
            joined
                .singleton_cases
                .extend(fact.singleton_cases.iter().cloned());
        }
        (!joined.values.is_empty() || !joined.singleton_cases.is_empty()).then_some(joined)
    }

    fn is_empty(&self) -> bool {
        self.values.is_empty() && self.singleton_cases.is_empty()
    }
}

impl ProducerFact {
    fn single(token: ValueOriginId, case: CaseRef, singleton: bool, is_instance: bool) -> Self {
        Self {
            token: token.clone(),
            cases: vec![ProducerCaseFact {
                case,
                singleton,
                is_instance,
                source_origins: HashSet::from([token]),
            }],
        }
    }

    fn owner(&self) -> Option<&OwnerRef> {
        self.cases.first().map(|case| &case.case.owner)
    }

    fn join(token: ValueOriginId, facts: &[ProducerFact]) -> Option<Self> {
        let owner = facts.first()?.owner()?;
        if facts
            .iter()
            .any(|fact| fact.owner().is_none_or(|candidate| candidate != owner))
        {
            return None;
        }
        let mut cases: Vec<ProducerCaseFact> = Vec::new();
        for fact in facts {
            for branch_case in &fact.cases {
                if let Some(existing) = cases
                    .iter_mut()
                    .find(|existing| existing.case == branch_case.case)
                {
                    existing.is_instance &= branch_case.is_instance;
                    existing.source_origins.insert(fact.token.clone());
                    existing
                        .source_origins
                        .extend(branch_case.source_origins.iter().cloned());
                } else {
                    let mut source_origins = branch_case.source_origins.clone();
                    source_origins.insert(fact.token.clone());
                    cases.push(ProducerCaseFact {
                        case: branch_case.case.clone(),
                        singleton: branch_case.singleton,
                        is_instance: branch_case.is_instance,
                        source_origins,
                    });
                }
            }
        }
        Some(Self { token, cases })
    }

    fn case_refs(&self) -> Vec<CaseRef> {
        self.cases
            .iter()
            .map(|producer_case| producer_case.case.clone())
            .collect()
    }
}

fn observe_frozen_outer_write(
    target: &SExpr,
    scope: &ProducerScope,
    span: crate::reader::source_loc::Span,
    direct_property_write: bool,
) {
    if direct_property_write && let Some(head) = target.as_list().and_then(|values| values.first())
    {
        let owner = head
            .as_atom()
            .and_then(|name| {
                if scope.shadowed.contains(name) {
                    return None;
                }
                scope.frozen_flat_cases.get(name).map(|(owner, _)| owner)
            })
            .or_else(|| {
                let (root, case) = crate::codegen::names::direct_member_call_parts(head)?;
                let owner = scope.namespace_aliases.get(root).or_else(|| {
                    (!scope.shadowed.contains(root))
                        .then(|| scope.frozen_owners.get(root))
                        .flatten()
                })?;
                scope
                    .frozen_constructors
                    .contains(&(owner.clone(), case.to_owned()))
                    .then_some(owner)
            });
        if let Some(owner) = owner {
            let name = scope
                .frozen_owners
                .iter()
                .find_map(|(name, candidate)| (candidate == owner).then_some(name.as_str()))
                .unwrap_or("selected owner");
            let diagnostic = crate::diagnostics::Diagnostic {
                severity: crate::diagnostics::Severity::Error,
                message: format!("frozen-outer-v2 forbids writes to a `{name}` constructor value"),
                span,
                suggestion: Some(
                    "construct a new value instead of mutating the frozen producer".into(),
                ),
            };
            let mut diagnostics = scope.frozen_profile_diagnostics.borrow_mut();
            if !diagnostics.contains(&diagnostic) {
                diagnostics.push(diagnostic);
            }
        }
        return;
    }
    let Some(target_name) = target.as_atom() else {
        return;
    };
    let parts = target_name.split(':').collect::<Vec<_>>();
    let namespace = |root: &str| {
        scope.namespace_aliases.get(root).or_else(|| {
            (!scope.shadowed.contains(root))
                .then(|| scope.frozen_owners.get(root))
                .flatten()
        })
    };
    let singleton_receiver = if (direct_property_write && parts.len() == 2)
        || (!direct_property_write && parts.len() == 3)
    {
        namespace(parts[0]).filter(|owner| {
            scope
                .frozen_singletons
                .contains(&((*owner).clone(), parts[1].to_owned()))
        })
    } else {
        None
    };
    if !((direct_property_write && parts.len() == 1)
        || (!direct_property_write && parts.len() == 2)
        || singleton_receiver.is_some())
    {
        return;
    }
    let root = parts[0];
    let namespace_receiver = if singleton_receiver.is_none() {
        namespace(root)
    } else {
        None
    };
    let instance_receiver = scope
        .frozen_instance_bindings
        .get(root)
        .cloned()
        .or_else(|| {
            (!scope.shadowed.contains(root))
                .then(|| scope.frozen_flat_cases.get(root))
                .flatten()
                .filter(|(_, singleton)| *singleton)
                .map(|(owner, _)| owner.clone())
        })
        .or_else(|| {
            scope.producer_fact(root).and_then(|fact| {
                fact.cases
                    .iter()
                    .find(|case| {
                        case.is_instance
                            && scope
                                .frozen_owners
                                .values()
                                .any(|owner| *owner == case.case.owner)
                    })
                    .map(|case| case.case.owner.clone())
            })
        });
    if let Some(owner) = namespace_receiver
        .or(singleton_receiver)
        .or(instance_receiver.as_ref())
    {
        let owner_name = scope
            .frozen_owners
            .iter()
            .find_map(|(name, candidate)| (candidate == owner).then_some(name.as_str()))
            .unwrap_or("selected owner");
        let message = if namespace_receiver.is_some() {
            format!("frozen-outer-v2 forbids writes to the selected `{owner_name}` owner namespace")
        } else {
            format!("frozen-outer-v2 forbids writes to a `{owner_name}` constructor value")
        };
        let diagnostic = crate::diagnostics::Diagnostic {
            severity: crate::diagnostics::Severity::Error,
            message,
            span,
            suggestion: Some(
                "construct a new value instead of mutating the frozen producer".into(),
            ),
        };
        let mut diagnostics = scope.frozen_profile_diagnostics.borrow_mut();
        if !diagnostics.contains(&diagnostic) {
            diagnostics.push(diagnostic);
        }
    }
}

impl ProducerScope {
    pub(super) fn shadow(&mut self, name: impl Into<String>) {
        let name = name.into();
        self.explicit_any_formals.remove(&name);
        self.capture_origins.remove(&name);
        self.pending_captures.remove(&name);
        self.namespace_aliases.remove(&name);
        self.frozen_instance_bindings.remove(&name);
        if let Some(binding) = self.producer_bindings.remove(&name) {
            self.producer_facts.remove(&binding);
        }
        if let Some(binding) = self.origin_bindings.remove(&name) {
            self.binding_origins.remove(&binding);
        }
        self.shadowed.insert(name);
    }

    fn producer_fact(&self, name: &str) -> Option<ProducerFact> {
        let fact = self.tracked_producer_fact(name)?;
        (!self
            .invalidated_value_origins
            .borrow()
            .contains(&fact.token))
        .then_some(fact)
    }

    fn tracked_producer_fact(&self, name: &str) -> Option<ProducerFact> {
        let binding = self.producer_bindings.get(name)?;
        self.producer_facts.get(binding).cloned()
    }

    fn install_producer_fact(
        &mut self,
        name: &str,
        binding: ProducerBindingId,
        fact: ProducerFact,
    ) {
        if !self
            .invalidated_value_origins
            .borrow()
            .contains(&fact.token)
        {
            self.producer_facts.insert(binding.clone(), fact);
            self.producer_bindings.insert(name.to_owned(), binding);
        }
    }

    fn origin_fact(&self, name: &str) -> Option<ValueOrigins> {
        let binding = self.origin_bindings.get(name)?;
        self.binding_origins.get(binding).cloned()
    }

    fn install_origin_fact(
        &mut self,
        name: &str,
        binding: ProducerBindingId,
        origins: ValueOrigins,
    ) {
        if origins.is_empty() {
            return;
        }
        self.binding_origins.insert(binding.clone(), origins);
        self.origin_bindings.insert(name.to_owned(), binding);
    }

    fn is_completed_producer_binding(&self, name: &str, root: usize, path: &[usize]) -> bool {
        self.producer_bindings
            .get(name)
            .is_some_and(|binding| binding.root == root && binding.path.as_slice() == path)
            || self
                .origin_bindings
                .get(name)
                .is_some_and(|binding| binding.root == root && binding.path.as_slice() == path)
    }

    fn escape_producer(&self, name: &str) {
        if let Some(origins) = self.origin_fact(name) {
            self.expire_origins(&origins);
        } else if let Some(fact) = self.tracked_producer_fact(name) {
            self.expire_fact(&fact);
        }
    }

    fn expire_fact(&self, fact: &ProducerFact) {
        self.expire_origins(&ValueOrigins::from_producer_fact(fact));
    }

    fn expire_origins(&self, origins: &ValueOrigins) {
        let mut invalidated = self.invalidated_value_origins.borrow_mut();
        let mut pending = origins.values.iter().cloned().collect::<Vec<_>>();
        let representatives = self.singleton_representatives.borrow();
        for case in &origins.singleton_cases {
            if let Some(case_origins) = representatives.get(case) {
                pending.extend(case_origins.iter().cloned());
            }
        }
        let derived = self.derived_origins.borrow();
        let mut visited = HashSet::new();
        while let Some(origin) = pending.pop() {
            if !visited.insert(origin.clone()) {
                continue;
            }
            invalidated.insert(origin.clone());
            if let Some(values) = derived.get(&origin) {
                pending.extend(values.iter().cloned());
            }
        }
    }

    fn singleton_origin(&self, occurrence: QualifiedCallId, case: &CaseRef) -> ValueOriginId {
        let invalidated = self.invalidated_value_origins.borrow();
        let mut representatives = self.singleton_representatives.borrow_mut();
        if let Some(origin) = representatives.get(case).and_then(|origins| {
            origins
                .iter()
                .filter(|origin| !invalidated.contains(*origin))
                .min_by_key(|origin| match origin {
                    ValueOriginId::Qualified(id) => id.value(),
                    ValueOriginId::Join { .. } => u64::MAX,
                })
        }) {
            return origin.clone();
        }
        let origin = ValueOriginId::Qualified(occurrence);
        representatives.insert(case.clone(), HashSet::from([origin.clone()]));
        origin
    }

    fn fork_branch(&self) -> Self {
        let mut branch = self.clone();
        branch.invalidated_value_origins = Rc::new(RefCell::new(
            self.invalidated_value_origins.borrow().clone(),
        ));
        branch.singleton_representatives = Rc::new(RefCell::new(
            self.singleton_representatives.borrow().clone(),
        ));
        branch.derived_origins = Rc::new(RefCell::new(self.derived_origins.borrow().clone()));
        branch.pending_captures = self
            .pending_captures
            .iter()
            .map(|(name, captured)| (name.clone(), Rc::new(Cell::new(captured.get()))))
            .collect();
        branch
    }

    fn merge_normal_branches(&mut self, branches: &[&ProducerScope]) {
        let branch_effects: Vec<_> = branches
            .iter()
            .map(|branch| {
                (
                    branch.invalidated_value_origins.borrow().clone(),
                    branch.derived_origins.borrow().clone(),
                    branch.singleton_representatives.borrow().clone(),
                    branch
                        .pending_captures
                        .iter()
                        .map(|(name, captured)| (name.clone(), captured.get()))
                        .collect::<std::collections::HashMap<_, _>>(),
                )
            })
            .collect();
        let mut invalidated = self.invalidated_value_origins.borrow_mut();
        let mut derived = self.derived_origins.borrow_mut();
        let mut representatives = self.singleton_representatives.borrow_mut();
        for (branch_invalidated, branch_derived, branch_representatives, branch_captures) in
            branch_effects
        {
            invalidated.extend(branch_invalidated);
            for (source, descendants) in branch_derived {
                derived.entry(source).or_default().extend(descendants);
            }
            for (case, origins) in branch_representatives {
                representatives.entry(case).or_default().extend(origins);
            }
            for (name, captured) in &self.pending_captures {
                if branch_captures.get(name).copied().unwrap_or(false) {
                    captured.set(true);
                }
            }
        }
    }

    fn record_expression_fact(&self, root: usize, path: &[usize], fact: ProducerFact) {
        self.record_expression_origins(root, path, ValueOrigins::from_producer_fact(&fact));
        let mut expressions = self.expression_facts.borrow_mut();
        expressions.insert((root, path.to_vec()), fact.clone());
        for producer_case in &fact.cases {
            for source in &producer_case.source_origins {
                if source != &fact.token {
                    self.derived_origins
                        .borrow_mut()
                        .entry(source.clone())
                        .or_default()
                        .insert(fact.token.clone());
                }
            }
        }
    }

    fn expression_fact(&self, root: usize, path: &[usize]) -> Option<ProducerFact> {
        self.expression_facts
            .borrow()
            .get(&(root, path.to_vec()))
            .cloned()
    }

    fn record_expression_origins(&self, root: usize, path: &[usize], origins: ValueOrigins) {
        if !origins.is_empty() {
            self.expression_origins
                .borrow_mut()
                .insert((root, path.to_vec()), origins);
        }
    }

    fn expression_origins(&self, root: usize, path: &[usize]) -> Option<ValueOrigins> {
        self.expression_origins
            .borrow()
            .get(&(root, path.to_vec()))
            .cloned()
    }

    fn invalidate_producer(&self, name: impl Into<String>) {
        self.invalidated_producers.borrow_mut().insert(name.into());
    }

    fn callable_scope(&self) -> Self {
        let mut callable = self.clone();
        callable.in_deferred_callable = true;
        callable.capture_origins.extend(
            self.origin_bindings
                .keys()
                .filter_map(|name| self.origin_fact(name).map(|fact| (name.clone(), fact)))
                .collect::<std::collections::HashMap<_, _>>(),
        );
        callable.producer_bindings.clear();
        callable.producer_facts.clear();
        callable.origin_bindings.clear();
        callable.binding_origins.clear();
        if let Some(declarations) = self.deferred_callables.last() {
            for name in declarations {
                callable
                    .pending_captures
                    .entry(name.clone())
                    .or_insert_with(|| Rc::new(Cell::new(false)));
            }
        }
        for declarations in &self.deferred_callables {
            callable.shadowed.extend(declarations.iter().cloned());
            for name in declarations {
                if self.pending_captures.contains_key(name) {
                    callable.capture_origins.remove(name);
                    if let Some(captured) = self.pending_captures.get(name) {
                        callable
                            .pending_captures
                            .insert(name.clone(), captured.clone());
                    }
                }
                callable.explicit_any_formals.remove(name);
            }
        }
        callable.deferred_callables.clear();
        callable
    }
}

/// Observe one classified match with the same private facts future checking
/// will consume. The caller supplies its actual lexical producer barriers.
pub(super) fn observe_match(
    root_ordinal: usize,
    path: Vec<usize>,
    form: &SurfaceForm,
    scope: &ProducerScope,
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
) -> Option<MatchObservation> {
    let SurfaceForm::Match {
        target,
        clauses,
        span,
    } = form
    else {
        return None;
    };

    let explicit_any_subject = target.name_res() == NameRes::BindingRef
        && target
            .as_atom()
            .is_some_and(|name| scope.explicit_any_formals.contains(name));
    let explicit_any_diagnostic = explicit_any_subject
        .then(|| super::match_check::check_explicit_any_fallback(form))
        .flatten();

    let mut target_path = path.clone();
    target_path.push(0);
    let target_fact = scope.expression_fact(root_ordinal, &target_path);
    let mut proof = prove_subject(
        target,
        clauses,
        target_fact.as_ref(),
        scope,
        forms,
        collected,
    );
    if let SubjectProof::Proven {
        owner,
        producer_cases,
    } = &proof
    {
        if clauses.iter().any(|clause| {
            !pattern_observation_safe(&clause.pattern, owner, producer_cases, forms, collected)
        }) {
            proof = SubjectProof::Unproved(UnprovedReason::ObservablePattern);
        } else if clauses
            .iter()
            .filter_map(|clause| clause.guard.as_ref())
            .any(|guard| !literal_boolean(guard))
        {
            proof = SubjectProof::Unproved(UnprovedReason::EffectfulGuard);
        }
    }
    let facts = match &proof {
        SubjectProof::Proven { owner, .. } => coverage_facts(owner, clauses, forms, collected),
        SubjectProof::Unproved(_) => None,
    };
    let (missing, wrong_owner) = match facts {
        Some((_, Some(wrong_owner))) => (Vec::new(), Some(wrong_owner)),
        Some((missing, None)) => (missing, None),
        None if matches!(proof, SubjectProof::Proven { .. }) => {
            proof = SubjectProof::Unproved(UnprovedReason::IncompleteOwnerProjection);
            (Vec::new(), None)
        }
        None => (Vec::new(), None),
    };
    let mut observation = MatchObservation {
        root_ordinal,
        path,
        span: *span,
        pattern_occurrences: clauses
            .iter()
            .map(|clause| match &clause.pattern {
                Pattern::QualifiedConstructor { occurrence, .. } => *occurrence,
                _ => None,
            })
            .collect(),
        proof,
        missing,
        wrong_owner,
        pending_diagnostics: Vec::new(),
        explicit_any_diagnostic,
    };
    if matches!(observation.proof, SubjectProof::Proven { .. }) {
        observation.pending_diagnostics = super::match_check::check_proved_match(
            form,
            &collected.registry,
            &collected.local_types,
            &collected.lexical_owners,
            forms,
            &observation,
        );
    }
    Some(observation)
}

/// Walk the same classified roots and raw executable regions used by the
/// native compiler. Paths are structural occurrence identities; spans are
/// retained only as source locations and may be shared by macro expansions.
#[cfg(test)]
pub(super) fn observe_forms(
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
) -> Vec<MatchObservation> {
    observe_forms_inner(forms, collected, None).0
}

pub(super) fn observe_forms_with_frozen_locals(
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
) -> (Vec<MatchObservation>, Vec<crate::diagnostics::Diagnostic>) {
    observe_forms_inner(forms, collected, None)
}

pub(super) fn observe_forms_with_frozen_owner(
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
    owner: &OwnerRef,
    owner_name: &str,
) -> (Vec<MatchObservation>, Vec<crate::diagnostics::Diagnostic>) {
    observe_forms_inner(forms, collected, Some((owner, owner_name)))
}

/// Establish a callable-formal match domain only after the construction
/// checker has confirmed a checked direct local caller for that formal.
/// Coverage still comes from authenticated arm cases and the owner's full
/// declaration; the formal annotation alone never reaches this function.
pub(super) fn observe_checked_formal_match(
    form: &SurfaceForm,
    owner: &OwnerRef,
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
) -> Option<MatchObservation> {
    let SurfaceForm::Match {
        target: _,
        clauses,
        span,
    } = form
    else {
        return None;
    };
    let owner_ordinal = collected.local_types.owner_source_ordinal(owner)?;
    let producer_cases = collected.local_types.cases_at(owner_ordinal)?.to_vec();
    if producer_cases.is_empty()
        || clauses.iter().any(|clause| {
            !pattern_observation_safe(&clause.pattern, owner, &producer_cases, forms, collected)
        })
        || clauses
            .iter()
            .filter_map(|clause| clause.guard.as_ref())
            .any(|guard| !literal_boolean(guard))
    {
        return None;
    }
    let (missing, wrong_owner) = coverage_facts(owner, clauses, forms, collected)?;
    let pattern_occurrences = clauses
        .iter()
        .map(|clause| match &clause.pattern {
            Pattern::QualifiedConstructor { occurrence, .. } => *occurrence,
            _ => None,
        })
        .collect();
    let mut observation = MatchObservation {
        root_ordinal: 0,
        path: Vec::new(),
        span: *span,
        pattern_occurrences,
        proof: SubjectProof::Proven {
            owner: owner.clone(),
            producer_cases,
        },
        missing,
        wrong_owner,
        pending_diagnostics: Vec::new(),
        explicit_any_diagnostic: None,
    };
    observation.pending_diagnostics = super::match_check::check_proved_match(
        form,
        &collected.registry,
        &collected.local_types,
        &collected.lexical_owners,
        forms,
        &observation,
    );
    Some(observation)
}

/// Reuse a construction proof already held for a lexical binding when normal
/// producer traversal was conservatively downgraded (for example by a
/// nonliteral guard). The caller must supply the applied fact from its own
/// environment; annotations and formal declarations are not consulted here.
pub(super) fn observe_checked_applied_match(
    form: &SurfaceForm,
    owner: &OwnerRef,
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
) -> Option<MatchObservation> {
    let SurfaceForm::Match { clauses, span, .. } = form else {
        return None;
    };
    let owner_ordinal = collected.local_types.owner_source_ordinal(owner)?;
    let producer_cases = collected.local_types.cases_at(owner_ordinal)?.to_vec();
    if producer_cases.is_empty()
        || clauses.iter().any(|clause| {
            !pattern_observation_safe(&clause.pattern, owner, &producer_cases, forms, collected)
        })
    {
        return None;
    }
    let (missing, wrong_owner) = coverage_facts(owner, clauses, forms, collected)?;
    let pattern_occurrences = clauses
        .iter()
        .map(|clause| match &clause.pattern {
            Pattern::QualifiedConstructor { occurrence, .. } => *occurrence,
            _ => None,
        })
        .collect();
    let mut observation = MatchObservation {
        root_ordinal: 0,
        path: Vec::new(),
        span: *span,
        pattern_occurrences,
        proof: SubjectProof::Proven {
            owner: owner.clone(),
            producer_cases,
        },
        missing,
        wrong_owner,
        pending_diagnostics: Vec::new(),
        explicit_any_diagnostic: None,
    };
    observation.pending_diagnostics = super::match_check::check_proved_match(
        form,
        &collected.registry,
        &collected.local_types,
        &collected.lexical_owners,
        forms,
        &observation,
    );
    Some(observation)
}

fn observe_forms_inner(
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
    frozen_owner: Option<(&OwnerRef, &str)>,
) -> (Vec<MatchObservation>, Vec<crate::diagnostics::Diagnostic>) {
    let mut observations = Vec::new();
    let mut module_scope = ProducerScope::default();
    for ordinal in 0..forms.len() {
        if collected.local_types.is_frozen_outer_at(ordinal)
            && let (Some(owner), Some(declaration)) = (
                collected.local_types.owner_at(ordinal),
                collected.local_types.declaration_at_forms(forms, ordinal),
            )
        {
            module_scope
                .frozen_owners
                .insert(declaration.name.to_owned(), owner);
        }
    }
    for ordinal in 0..forms.len() {
        if !collected.local_types.is_frozen_outer_at(ordinal) {
            continue;
        }
        if let Some(declaration) = collected.local_types.declaration_at_forms(forms, ordinal) {
            for constructor in declaration.constructors {
                if let Some(owner) = collected.local_types.owner_at(ordinal) {
                    module_scope
                        .frozen_constructors
                        .insert((owner, constructor.name.clone()));
                }
                if constructor.fields.is_empty()
                    && let Some(owner) = collected.local_types.owner_at(ordinal)
                {
                    module_scope
                        .frozen_singletons
                        .insert((owner, constructor.name.clone()));
                }
                if let Some(case) = collected.registry.local_case(&constructor.name)
                    && collected.local_types.owner_source_ordinal(&case.owner) == Some(ordinal)
                {
                    module_scope.frozen_flat_cases.insert(
                        constructor.name.clone(),
                        (case.owner.clone(), constructor.fields.is_empty()),
                    );
                }
            }
        }
    }
    if let Some((owner, owner_name)) = frozen_owner {
        module_scope
            .frozen_owners
            .insert(owner_name.to_owned(), owner.clone());
    }
    for form in forms {
        shadow_surface_declaration(form, &mut module_scope);
    }
    for form in forms {
        for name in surface_declared_names(form) {
            module_scope
                .pending_captures
                .insert(name, Rc::new(Cell::new(false)));
        }
    }
    for (root_ordinal, form) in forms.iter().enumerate() {
        let visitor = VisitContext {
            root: root_ordinal,
            forms,
            collected,
        };
        visit_surface(
            form,
            &mut Vec::new(),
            &mut module_scope,
            &visitor,
            &mut observations,
        );
        if !surface_binding_is_visited(form) {
            shadow_surface_declaration(form, &mut module_scope);
        }
    }
    if module_scope.opaque_eval.get() {
        for observation in &mut observations {
            observation.proof = SubjectProof::Unproved(UnprovedReason::OpaqueEvaluation);
            observation.missing.clear();
            observation.wrong_owner = None;
            observation.pending_diagnostics.clear();
        }
    }
    let invalidated = module_scope.invalidated_producers.borrow();
    if !invalidated.is_empty() {
        for observation in &mut observations {
            let SubjectProof::Proven {
                owner,
                producer_cases,
            } = &observation.proof
            else {
                continue;
            };
            let Some(owner_name) = collected.local_types.owner_name(owner, forms) else {
                continue;
            };
            let producer_was_written = collected
                .registry
                .all_constructors_of(owner_name)
                .into_iter()
                .any(|constructor| {
                    invalidated.contains(&constructor.name)
                        && collected
                            .registry
                            .local_case(&constructor.name)
                            .is_some_and(|case| producer_cases.contains(case))
                });
            if producer_was_written {
                observation.proof = SubjectProof::Unproved(UnprovedReason::MutatedProducer);
                observation.missing.clear();
                observation.wrong_owner = None;
                observation.pending_diagnostics.clear();
            }
        }
    }
    let diagnostics = module_scope.frozen_profile_diagnostics.borrow().clone();
    (observations, diagnostics)
}

fn surface_binding_is_visited(form: &SurfaceForm) -> bool {
    match form {
        SurfaceForm::Bind { .. } | SurfaceForm::BindGroup { .. } => true,
        SurfaceForm::Export { inner, .. } => surface_binding_is_visited(inner),
        _ => false,
    }
}

struct VisitContext<'a> {
    root: usize,
    forms: &'a [SurfaceForm],
    collected: &'a CollectedAnalysisInputs,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Retention {
    Executable,
    RawPatternExpression,
}

fn visit_surface(
    form: &SurfaceForm,
    path: &mut Vec<usize>,
    scope: &mut ProducerScope,
    visitor: &VisitContext<'_>,
    out: &mut Vec<MatchObservation>,
) {
    let root = visitor.root;
    let forms = visitor.forms;
    let collected = visitor.collected;
    match form {
        SurfaceForm::Match {
            target, clauses, ..
        } => {
            path.push(0);
            visit_expr(
                target,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.pop();
            if let Some(observation) =
                observe_match(root, path.clone(), form, scope, forms, collected)
            {
                out.push(observation);
            }
            for (index, clause) in clauses.iter().enumerate() {
                let mark = path.len();
                path.extend([1, index]);
                let mut clause_scope = scope.clone();
                introduce_surface_pattern(&clause.pattern, &mut clause_scope);
                if let Some(guard) = &clause.guard {
                    path.push(0);
                    visit_expr(
                        guard,
                        root,
                        path,
                        &mut clause_scope,
                        forms,
                        collected,
                        out,
                        Retention::Executable,
                    );
                    path.pop();
                }
                path.push(4);
                visit_sequence(
                    clause.body.iter(),
                    root,
                    path,
                    &mut clause_scope,
                    forms,
                    collected,
                    out,
                    Retention::Executable,
                );
                path.pop();
                path.truncate(mark);
            }
        }
        SurfaceForm::Bind { name, value, .. } => {
            let binding_path = path.clone();
            path.push(2);
            visit_expr(
                value,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.pop();
            path.push(1);
            visit_pattern_expressions(name, root, path, scope, forms, collected, out);
            path.pop();
            introduce_value_binding(
                name,
                value,
                root,
                &binding_path,
                &[2],
                0,
                scope,
                collected,
                forms,
            );
        }
        SurfaceForm::BindGroup { bindings, .. } => {
            for (index, binding) in bindings.iter().enumerate() {
                let binding_path = path.clone();
                path.extend([1, index, 2]);
                visit_expr(
                    &binding.value,
                    root,
                    path,
                    scope,
                    forms,
                    collected,
                    out,
                    Retention::Executable,
                );
                path.truncate(path.len().saturating_sub(3));
                path.extend([1, index, 1]);
                visit_pattern_expressions(&binding.name, root, path, scope, forms, collected, out);
                path.truncate(path.len().saturating_sub(3));
                introduce_value_binding(
                    &binding.name,
                    &binding.value,
                    root,
                    &binding_path,
                    &[1, index, 2],
                    index,
                    scope,
                    collected,
                    forms,
                );
            }
        }
        SurfaceForm::Let { bindings, body, .. } => {
            let let_path = path.clone();
            let mut let_scope = scope.clone();
            for (index, binding) in bindings.iter().enumerate() {
                let mark = path.len();
                path.extend([0, index]);
                visit_expr(
                    &binding.value,
                    root,
                    path,
                    &mut let_scope,
                    forms,
                    collected,
                    out,
                    Retention::Executable,
                );
                path.truncate(mark);
                path.extend([1, index]);
                visit_pattern_expressions(
                    &binding.name,
                    root,
                    path,
                    &mut let_scope,
                    forms,
                    collected,
                    out,
                );
                path.truncate(path.len().saturating_sub(2));
                introduce_value_binding(
                    &binding.name,
                    &binding.value,
                    root,
                    path,
                    &[0, index],
                    index,
                    &mut let_scope,
                    collected,
                    forms,
                );
            }
            path.push(2);
            visit_sequence(
                body.iter(),
                root,
                path,
                &mut let_scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            if body.iter().all(expression_has_normal_outcome)
                && let Some(index) = body.len().checked_sub(1)
            {
                let mut tail_path = path.clone();
                tail_path.push(index);
                if let Some(fact) = let_scope.expression_fact(root, &tail_path) {
                    scope.record_expression_fact(root, &let_path, fact);
                }
                if let Some(origins) = let_scope.expression_origins(root, &tail_path) {
                    scope.record_expression_origins(root, &let_path, origins);
                }
            }
            path.pop();
        }
        SurfaceForm::Func { name, clauses, .. }
        | SurfaceForm::GenericFunc { name, clauses, .. } => {
            let mut function_scope = scope.callable_scope();
            function_scope.shadow(name.clone());
            for (index, clause) in clauses.iter().enumerate() {
                visit_surface_clause(
                    &clause.args,
                    clause.pre.as_ref(),
                    &clause.body,
                    clause.post.as_ref(),
                    index,
                    path,
                    &function_scope,
                    visitor,
                    out,
                );
            }
        }
        SurfaceForm::Genfunc { name, clauses, .. } => {
            let mut function_scope = scope.callable_scope();
            function_scope.shadow(name.clone());
            for (index, clause) in clauses.iter().enumerate() {
                visit_surface_clause(
                    &clause.args,
                    clause.pre.as_ref(),
                    &clause.body,
                    clause.post.as_ref(),
                    index,
                    path,
                    &function_scope,
                    visitor,
                    out,
                );
            }
        }
        SurfaceForm::Fn { params, body, .. }
        | SurfaceForm::Genfn { params, body, .. }
        | SurfaceForm::Lambda { params, body, .. } => {
            let function_scope = scope.callable_scope();
            visit_surface_clause(
                params,
                None,
                body,
                None,
                0,
                path,
                &function_scope,
                visitor,
                out,
            );
        }
        SurfaceForm::Cond { clauses, .. } => {
            visit_surface_conditional_join(clauses, root, path, scope, forms, collected, out);
        }
        SurfaceForm::Obj { pairs, .. } | SurfaceForm::Assoc { pairs, .. } => {
            for (index, (_, value)) in pairs.iter().enumerate() {
                path.extend([index, 1]);
                visit_expr(
                    value,
                    root,
                    path,
                    scope,
                    forms,
                    collected,
                    out,
                    Retention::Executable,
                );
                expire_escaped_argument(value, root, path, scope, collected, forms);
                path.truncate(path.len().saturating_sub(2));
            }
        }
        SurfaceForm::Cell { value, .. } => {
            path.push(1);
            visit_expr(
                value,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            expire_escaped_argument(value, root, path, scope, collected, forms);
            path.pop();
        }
        SurfaceForm::Express { target: value, .. } | SurfaceForm::Not { operand: value, .. } => {
            path.push(1);
            visit_expr(
                value,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.pop();
        }
        SurfaceForm::Swap {
            target,
            func,
            extra_args,
            span,
        } => {
            // swap! writes the target's :value slot, including for a bare
            // binding. A property target instead writes its nested :value.
            observe_frozen_outer_write(target, scope, *span, true);
            path.push(1);
            visit_expr(
                target,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.pop();
            path.push(2);
            visit_expr(
                func,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.pop();
            for (index, value) in extra_args.iter().enumerate() {
                path.extend([3, index]);
                visit_expr(
                    value,
                    root,
                    path,
                    scope,
                    forms,
                    collected,
                    out,
                    Retention::Executable,
                );
                path.truncate(path.len().saturating_sub(2));
            }
            for (index, value) in extra_args.iter().enumerate() {
                path.extend([3, index]);
                expire_escaped_argument(value, root, path, scope, collected, forms);
                path.truncate(path.len().saturating_sub(2));
            }
        }
        SurfaceForm::MultiSet { clauses, span } => {
            for (index, (target, value)) in clauses.iter().enumerate() {
                observe_frozen_outer_write(target, scope, *span, false);
                for (offset, expr) in [target, value].into_iter().enumerate() {
                    path.extend([index, offset]);
                    visit_expr(
                        expr,
                        root,
                        path,
                        scope,
                        forms,
                        collected,
                        out,
                        Retention::Executable,
                    );
                    if offset == 1 {
                        expire_escaped_argument(expr, root, path, scope, collected, forms);
                    }
                    path.truncate(path.len().saturating_sub(2));
                }
            }
        }
        SurfaceForm::MultiSwap { clauses, span } => {
            for (index, (target, func, extra)) in clauses.iter().enumerate() {
                observe_frozen_outer_write(target, scope, *span, true);
                for (offset, expr) in [target, func].into_iter().enumerate() {
                    path.extend([index, offset]);
                    visit_expr(
                        expr,
                        root,
                        path,
                        scope,
                        forms,
                        collected,
                        out,
                        Retention::Executable,
                    );
                    path.truncate(path.len().saturating_sub(2));
                }
                for (arg, expr) in extra.iter().enumerate() {
                    path.extend([index, arg + 2]);
                    visit_expr(
                        expr,
                        root,
                        path,
                        scope,
                        forms,
                        collected,
                        out,
                        Retention::Executable,
                    );
                    path.truncate(path.len().saturating_sub(2));
                }
                for (arg, expr) in extra.iter().enumerate() {
                    path.extend([index, arg + 2]);
                    expire_escaped_argument(expr, root, path, scope, collected, forms);
                    path.truncate(path.len().saturating_sub(2));
                }
            }
        }
        SurfaceForm::Reset { target, value, .. }
        | SurfaceForm::Set { target, value, .. }
        | SurfaceForm::NotEq {
            left: target,
            right: value,
            ..
        }
        | SurfaceForm::Conj {
            arr: target, value, ..
        } => {
            if let SurfaceForm::Set { span, .. } = form {
                observe_frozen_outer_write(target, scope, *span, false);
            }
            if let SurfaceForm::Reset { span, .. } = form {
                observe_frozen_outer_write(target, scope, *span, true);
            }
            path.push(1);
            visit_expr(
                target,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.pop();
            path.push(2);
            visit_expr(
                value,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.pop();
            if matches!(form, SurfaceForm::Set { .. } | SurfaceForm::Reset { .. }) {
                path.push(2);
                expire_escaped_argument(value, root, path, scope, collected, forms);
                path.pop();
            }
        }
        SurfaceForm::SetSymbol {
            obj,
            key,
            value,
            span,
        } => {
            observe_frozen_outer_write(obj, scope, *span, true);
            path.push(1);
            visit_expr(
                obj,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.pop();
            path.push(2);
            visit_expr(
                key,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.pop();
            path.push(3);
            visit_expr(
                value,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            expire_escaped_argument(value, root, path, scope, collected, forms);
            path.pop();
        }
        SurfaceForm::ThreadFirst { initial, steps, .. }
        | SurfaceForm::ThreadLast { initial, steps, .. }
        | SurfaceForm::SomeThreadFirst { initial, steps, .. }
        | SurfaceForm::SomeThreadLast { initial, steps, .. } => {
            path.push(1);
            visit_expr(
                initial,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.pop();
            for (index, step) in steps.iter().enumerate() {
                path.extend([2, index]);
                match step {
                    crate::ast::surface::ThreadingStep::Bare(value) => visit_expr(
                        value,
                        root,
                        path,
                        scope,
                        forms,
                        collected,
                        out,
                        Retention::Executable,
                    ),
                    crate::ast::surface::ThreadingStep::Call(values) => {
                        for (argument_index, value) in values.iter().enumerate() {
                            path.push(argument_index);
                            visit_expr(
                                value,
                                root,
                                path,
                                scope,
                                forms,
                                collected,
                                out,
                                Retention::Executable,
                            );
                            path.pop();
                        }
                    }
                }
                path.truncate(path.len().saturating_sub(2));
            }
        }
        SurfaceForm::IfLet {
            pattern,
            expr,
            then_body,
            else_body,
            ..
        } => {
            path.extend([1, 1]);
            visit_expr(
                expr,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.truncate(path.len().saturating_sub(2));
            let mut then_scope = scope.clone();
            introduce_surface_pattern(pattern, &mut then_scope);
            path.push(2);
            visit_expr(
                then_body,
                root,
                path,
                &mut then_scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.pop();
            if let Some(else_body) = else_body {
                path.push(3);
                visit_expr(
                    else_body,
                    root,
                    path,
                    &mut scope.clone(),
                    forms,
                    collected,
                    out,
                    Retention::Executable,
                );
                path.pop();
            }
        }
        SurfaceForm::WhenLet {
            pattern,
            expr,
            body,
            ..
        } => {
            path.extend([1, 1]);
            visit_expr(
                expr,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.truncate(path.len().saturating_sub(2));
            let mut body_scope = scope.clone();
            introduce_surface_pattern(pattern, &mut body_scope);
            path.push(2);
            visit_sequence(
                body.iter(),
                root,
                path,
                &mut body_scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.pop();
        }
        SurfaceForm::Async { inner, .. } => {
            path.push(1);
            visit_surface(inner, path, scope, visitor, out);
            path.pop();
        }
        SurfaceForm::Export {
            inner, extra_args, ..
        } => {
            path.push(1);
            visit_surface(inner, path, scope, visitor, out);
            path.pop();
            for (index, value) in extra_args.iter().enumerate() {
                path.extend([2, index]);
                visit_expr(
                    value,
                    root,
                    path,
                    scope,
                    forms,
                    collected,
                    out,
                    Retention::Executable,
                );
                path.truncate(path.len().saturating_sub(2));
            }
        }
        SurfaceForm::Class {
            name,
            superclass,
            members,
            ..
        } => {
            let mut class_scope = scope.callable_scope();
            if let Some(name) = name.as_atom() {
                class_scope.shadow(name.to_string());
            }
            path.push(2);
            visit_expr(
                superclass,
                root,
                path,
                &mut class_scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.pop();
            for (index, member) in members.iter().enumerate() {
                path.extend([3, index]);
                match member {
                    crate::ast::surface::ClassMemberForm::Field {
                        init: Some(init), ..
                    } => {
                        visit_expr(
                            init,
                            root,
                            path,
                            &mut class_scope,
                            forms,
                            collected,
                            out,
                            Retention::Executable,
                        );
                    }
                    crate::ast::surface::ClassMemberForm::Method { prefix, body, .. } => {
                        let mut method_scope = class_scope.clone();
                        if let Some(params) = prefix.last() {
                            for occurrence in crate::binding::kernel_param_names(params) {
                                if occurrence.kind.shadows_values() {
                                    method_scope.shadow(occurrence.project().name);
                                }
                            }
                        }
                        visit_sequence(
                            body.iter(),
                            root,
                            path,
                            &mut method_scope,
                            forms,
                            collected,
                            out,
                            Retention::Executable,
                        );
                    }
                    _ => {}
                }
                path.truncate(path.len().saturating_sub(2));
            }
        }
        SurfaceForm::ClassExpr {
            superclass,
            members,
            ..
        } => {
            let mut class_scope = scope.callable_scope();
            path.push(2);
            visit_expr(
                superclass,
                root,
                path,
                &mut class_scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.pop();
            for (index, member) in members.iter().enumerate() {
                path.extend([3, index]);
                match member {
                    crate::ast::surface::ClassMemberForm::Field {
                        init: Some(init), ..
                    } => {
                        visit_expr(
                            init,
                            root,
                            path,
                            &mut class_scope,
                            forms,
                            collected,
                            out,
                            Retention::Executable,
                        );
                    }
                    crate::ast::surface::ClassMemberForm::Method { prefix, body, .. } => {
                        let mut method_scope = class_scope.clone();
                        if let Some(params) = prefix.last() {
                            for occurrence in crate::binding::kernel_param_names(params) {
                                if occurrence.kind.shadows_values() {
                                    method_scope.shadow(occurrence.project().name);
                                }
                            }
                        }
                        visit_sequence(
                            body.iter(),
                            root,
                            path,
                            &mut method_scope,
                            forms,
                            collected,
                            out,
                            Retention::Executable,
                        );
                    }
                    _ => {}
                }
                path.truncate(path.len().saturating_sub(2));
            }
        }
        SurfaceForm::KernelPassthrough { raw, .. } => {
            visit_expr(
                raw,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
        }
        SurfaceForm::FunctionCall { head, args, .. } => {
            if let Some(target) = args.first() {
                observe_write_operator(head, target, scope, head.span());
            }
            if matches!(
                head.as_form_head(),
                Some(
                    "++" | "--"
                        | "+="
                        | "-="
                        | "*="
                        | "/="
                        | "%="
                        | "**="
                        | "<<="
                        | ">>="
                        | ">>>="
                        | "&="
                        | "|="
                        | "^="
                        | "&&="
                        | "||="
                        | "??="
                )
            ) && let Some(target) = args.first()
            {
                invalidate_assignment_target(target, scope);
            }
            path.push(0);
            visit_expr(
                head,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.pop();
            if let Some((receiver, _)) = crate::codegen::names::direct_member_call_parts(head) {
                scope.escape_producer(receiver);
            }
            for (index, arg) in args.iter().enumerate() {
                path.push(index + 1);
                visit_expr(
                    arg,
                    root,
                    path,
                    scope,
                    forms,
                    collected,
                    out,
                    Retention::Executable,
                );
                path.pop();
            }
            for (index, arg) in args.iter().enumerate() {
                let mut argument_path = path.clone();
                argument_path.push(index + 1);
                expire_escaped_argument(arg, root, &argument_path, scope, collected, forms);
            }
            if head.as_form_head() == Some("eval") && !scope.shadowed.contains("eval") {
                scope.opaque_eval.set(true);
            }
        }
        SurfaceForm::Do { body, .. } => {
            let do_path = path.clone();
            let mut local = scope.clone();
            path.push(1);
            visit_sequence(
                body.iter(),
                root,
                path,
                &mut local,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            if body.iter().all(expression_has_normal_outcome)
                && let Some(index) = body.len().checked_sub(1)
            {
                let mut tail_path = path.clone();
                tail_path.push(index);
                if let Some(fact) = local.expression_fact(root, &tail_path) {
                    scope.record_expression_fact(root, &do_path, fact);
                }
                if let Some(origins) = local.expression_origins(root, &tail_path) {
                    scope.record_expression_origins(root, &do_path, origins);
                }
            }
            path.pop();
        }
        SurfaceForm::And { args, .. }
        | SurfaceForm::Or { args, .. }
        | SurfaceForm::Eq { args, .. } => {
            for (index, arg) in args.iter().enumerate() {
                path.push(index + 1);
                visit_expr(
                    arg,
                    root,
                    path,
                    scope,
                    forms,
                    collected,
                    out,
                    Retention::Executable,
                );
                path.pop();
            }
        }
        SurfaceForm::Dissoc { obj, .. } => {
            path.push(1);
            visit_expr(
                obj,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.pop();
        }
        SurfaceForm::Type { .. }
        | SurfaceForm::MacroDef { .. }
        | SurfaceForm::ImportMacros { .. }
        | SurfaceForm::Exports { .. } => {}
    }
}

// Keep the current path, lexical scope, and output channels explicit in this
// bounded recursive walker. Surface entry uses `VisitContext` to group the
// stable root/form inputs; the remaining explicit state makes scope changes
// and emitted observations easy to audit at each recursive edge.
#[allow(clippy::too_many_arguments)]
fn visit_surface_clause(
    params: &[crate::ast::surface::ParamShape],
    pre: Option<&SExpr>,
    body: &[SExpr],
    post: Option<&SExpr>,
    clause_index: usize,
    path: &mut Vec<usize>,
    incoming: &ProducerScope,
    visitor: &VisitContext<'_>,
    out: &mut Vec<MatchObservation>,
) {
    let root = visitor.root;
    let forms = visitor.forms;
    let collected = visitor.collected;
    let mark = path.len();
    path.extend([0, clause_index]);
    let mut clause_scope = incoming.clone();
    for param in params {
        for name in param.bound_names() {
            clause_scope.shadow(name);
        }
    }
    for param in params {
        if let crate::ast::surface::ParamShape::Simple(param) = param
            && param.type_ann.name == "any"
            && param.default_value.is_none()
            && !param.is_rest
        {
            clause_scope.explicit_any_formals.insert(param.name.clone());
        }
    }
    for (index, param) in params.iter().enumerate() {
        path.extend([1, index]);
        visit_param_defaults(param, path, &mut clause_scope, visitor, out);
        path.truncate(mark + 2);
    }
    if let Some(pre) = pre {
        path.push(2);
        visit_expr(
            pre,
            root,
            path,
            &mut clause_scope,
            forms,
            collected,
            out,
            Retention::Executable,
        );
        path.pop();
    }
    path.push(4);
    visit_sequence(
        body.iter(),
        root,
        path,
        &mut clause_scope,
        forms,
        collected,
        out,
        Retention::Executable,
    );
    path.pop();
    if let Some(post) = post {
        path.push(3);
        visit_expr(
            post,
            root,
            path,
            &mut clause_scope,
            forms,
            collected,
            out,
            Retention::Executable,
        );
    }
    path.truncate(mark);
}

fn visit_param_defaults(
    shape: &crate::ast::surface::ParamShape,
    path: &mut Vec<usize>,
    scope: &mut ProducerScope,
    visitor: &VisitContext<'_>,
    out: &mut Vec<MatchObservation>,
) {
    let root = visitor.root;
    let forms = visitor.forms;
    let collected = visitor.collected;
    use crate::ast::surface::{ArrayParamElement, DestructuredField, ParamShape};
    match shape {
        ParamShape::Simple(param) => {
            if let Some(default) = &param.default_value {
                path.push(0);
                visit_expr(
                    default,
                    root,
                    path,
                    scope,
                    forms,
                    collected,
                    out,
                    Retention::RawPatternExpression,
                );
                path.pop();
            }
        }
        ParamShape::DestructuredObject { fields, .. } => {
            for (index, field) in fields.iter().enumerate() {
                path.push(index);
                match field {
                    DestructuredField::Simple(param) => {
                        if let Some(default) = &param.default_value {
                            path.push(0);
                            visit_expr(
                                default,
                                root,
                                path,
                                scope,
                                forms,
                                collected,
                                out,
                                Retention::RawPatternExpression,
                            );
                            path.pop();
                        }
                    }
                    DestructuredField::Nested { pattern, .. } => {
                        visit_param_defaults(pattern, path, scope, visitor, out)
                    }
                }
                path.pop();
            }
        }
        ParamShape::DestructuredArray { elements, .. } => {
            for (index, element) in elements.iter().enumerate() {
                path.push(index);
                match element {
                    ArrayParamElement::Typed(param) | ArrayParamElement::Rest(param) => {
                        if let Some(default) = &param.default_value {
                            path.push(0);
                            visit_expr(
                                default,
                                root,
                                path,
                                scope,
                                forms,
                                collected,
                                out,
                                Retention::RawPatternExpression,
                            );
                            path.pop();
                        }
                    }
                    ArrayParamElement::Nested { pattern, .. }
                    | ArrayParamElement::NestedWithAlias { pattern, .. } => {
                        visit_param_defaults(pattern, path, scope, visitor, out)
                    }
                    ArrayParamElement::Skip(_) => {}
                }
                path.pop();
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn visit_sequence<'a>(
    expressions: impl Iterator<Item = &'a SExpr> + Clone,
    root: usize,
    path: &mut Vec<usize>,
    scope: &mut ProducerScope,
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
    out: &mut Vec<MatchObservation>,
    retention: Retention,
) {
    let mut deferred = HashSet::new();
    for expression in expressions.clone() {
        if let Some(name) = raw_function_name(expression) {
            deferred.insert(name.to_string());
        }
        for binding in crate::resolver::enclosing_declaration_sites_if(expression, &|name| {
            scope.shadowed.contains(name)
        }) {
            if binding.kind.shadows_values() {
                deferred.insert(binding.name);
            }
        }
    }
    scope.deferred_callables.push(deferred);
    if let Some(declarations) = scope.deferred_callables.last() {
        for name in declarations {
            scope
                .pending_captures
                .insert(name.clone(), Rc::new(Cell::new(false)));
        }
    }
    for (index, expression) in expressions.enumerate() {
        path.push(index);
        visit_expr(
            expression, root, path, scope, forms, collected, out, retention,
        );
        if is_direct_eval(expression, scope) {
            scope.opaque_eval.set(true);
        }
        if let Some(name) = raw_function_name(expression) {
            scope.shadow(name.to_string());
        }
        for binding in crate::resolver::enclosing_declaration_sites_if(expression, &|name| {
            scope.shadowed.contains(name)
        }) {
            if !scope.is_completed_producer_binding(&binding.name, root, path) {
                scope.shadow(binding.name);
            }
        }
        path.pop();
    }
    scope.deferred_callables.pop();
}

#[allow(clippy::too_many_arguments)]
fn visit_expr(
    expression: &SExpr,
    root: usize,
    path: &mut Vec<usize>,
    scope: &mut ProducerScope,
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
    out: &mut Vec<MatchObservation>,
    retention: Retention,
) {
    let expression_key = (root, path.clone());
    scope.expression_facts.borrow_mut().remove(&expression_key);
    scope
        .expression_origins
        .borrow_mut()
        .remove(&expression_key);
    visit_expr_inner(
        expression, root, path, scope, forms, collected, out, retention,
    );
    if retention == Retention::Executable
        && let Some(fact) = producer_fact_for_value(expression, scope, collected)
    {
        scope.record_expression_fact(root, path, fact);
    } else if retention == Retention::Executable
        && let Some(origins) = origin_fact_for_value(expression, scope, collected, forms)
    {
        scope.record_expression_origins(root, path, origins);
    }
    if retention == Retention::Executable && is_storage_expression(expression) {
        observe_storage_escape(expression, root, path, scope, collected, forms);
    }
}

#[allow(clippy::too_many_arguments)]
fn visit_expr_inner(
    expression: &SExpr,
    root: usize,
    path: &mut Vec<usize>,
    scope: &mut ProducerScope,
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
    out: &mut Vec<MatchObservation>,
    retention: Retention,
) {
    if scope.in_deferred_callable
        && let Some(atom) = expression.as_atom()
    {
        observe_callable_capture(atom, scope);
    }
    if retention == Retention::RawPatternExpression {
        observe_raw_default_assignment(expression, scope);
        let first_observation = out.len();
        if let Some(regions) = crate::lexical_regions::function_regions(expression) {
            visit_raw_function(
                expression, &regions, root, path, scope, forms, collected, out,
            );
        } else {
            // Defaults are retained executable code, but the surface spelling
            // of a bare `match` there lowers as an ordinary raw call. Traverse
            // it for opaque effects without reporting its nested spellings as
            // retained native match sites.
            visit_expr(
                expression,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
        }
        out.truncate(first_observation);
        return;
    }

    observe_assignment(expression, scope);

    if let Some(classified) = crate::classifier::classify_nested_statement(expression)
        && !matches!(classified, SurfaceForm::KernelPassthrough { .. })
    {
        let visitor = VisitContext {
            root,
            forms,
            collected,
        };
        visit_surface(&classified, path, scope, &visitor, out);
        return;
    }
    let Some(values) = expression.as_list() else {
        return;
    };
    let head = values.first().and_then(SExpr::as_form_head);
    if matches!(
        head,
        Some("quote" | "quasiquote" | "macro" | "import-macros" | "import" | "type" | "exports")
    ) {
        return;
    }
    if head == Some("match") {
        // Invalid or shadowed matches are left to the normal compiler errors;
        // only a fully classified native match opens this route.
        return;
    }
    if is_direct_eval(expression, scope) {
        scope.opaque_eval.set(true);
        return;
    }

    if head == Some("?") {
        visit_conditional_join(
            expression.as_list().unwrap_or_default(),
            root,
            path,
            scope,
            forms,
            collected,
            out,
        );
        return;
    }

    match crate::resolver::scope_plan_with_shadowed(expression, &|name| {
        scope.shadowed.contains(name)
    }) {
        crate::resolver::ScopePlan::SourceFunction(Some(regions)) => {
            let callable_scope = scope.callable_scope();
            visit_raw_function(
                expression,
                &regions,
                root,
                path,
                &callable_scope,
                forms,
                collected,
                out,
            );
        }
        crate::resolver::ScopePlan::Class(Some(_))
            if matches!(head, Some("class" | "class-expr")) =>
        {
            if let Some(regions) = crate::lexical_regions::class_regions(expression) {
                let callable_scope = scope.callable_scope();
                visit_raw_class(
                    expression,
                    &regions,
                    root,
                    path,
                    &callable_scope,
                    forms,
                    collected,
                    out,
                );
            }
        }
        crate::resolver::ScopePlan::Conditional => {
            if head == Some("if") {
                visit_conditional_join(values, root, path, scope, forms, collected, out);
            } else {
                for (index, child) in values.iter().enumerate().skip(1) {
                    path.push(index);
                    visit_expr(
                        child,
                        root,
                        path,
                        &mut scope.clone(),
                        forms,
                        collected,
                        out,
                        Retention::Executable,
                    );
                    path.pop();
                }
            }
        }
        crate::resolver::ScopePlan::Body { names, body_start } => {
            for (index, child) in values
                .iter()
                .enumerate()
                .skip(1)
                .take(body_start.saturating_sub(1))
            {
                path.push(index);
                if index == 1 && crate::resolver::has_body_pattern(values) {
                    visit_pattern_expressions(child, root, path, scope, forms, collected, out);
                } else {
                    visit_expr(
                        child,
                        root,
                        path,
                        scope,
                        forms,
                        collected,
                        out,
                        Retention::Executable,
                    );
                }
                path.pop();
            }
            let mut body_scope = scope.clone();
            for name in names {
                body_scope.shadow(name);
            }
            visit_sequence(
                values.iter().skip(body_start),
                root,
                path,
                &mut body_scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
        }
        crate::resolver::ScopePlan::GroupedBind { slots } => {
            let mut binding_scope = scope.clone();
            for (pair, slot) in slots.into_iter().enumerate() {
                let value = values.get(slot.value_index);
                if let Some(value) = value {
                    path.push(slot.value_index);
                    visit_expr(
                        value,
                        root,
                        path,
                        &mut binding_scope,
                        forms,
                        collected,
                        out,
                        Retention::Executable,
                    );
                    path.pop();
                }
                if let (Some(pattern), Some(value)) = (values.get(slot.name_index), value) {
                    path.push(slot.name_index);
                    visit_pattern_expressions(
                        pattern,
                        root,
                        path,
                        &mut binding_scope,
                        forms,
                        collected,
                        out,
                    );
                    path.pop();
                    introduce_value_binding(
                        pattern,
                        value,
                        root,
                        path,
                        &[slot.value_index],
                        pair,
                        &mut binding_scope,
                        collected,
                        forms,
                    );
                }
            }
        }
        crate::resolver::ScopePlan::ScopedLet { slots } => {
            if let Some(items) = values.get(1).and_then(SExpr::as_list) {
                let mut let_scope = scope.clone();
                for (pair, slot) in slots.into_iter().enumerate() {
                    let value = items.get(slot.value_index);
                    if let Some(value) = value {
                        path.extend([1, slot.value_index]);
                        visit_expr(
                            value,
                            root,
                            path,
                            &mut let_scope,
                            forms,
                            collected,
                            out,
                            Retention::Executable,
                        );
                        path.truncate(path.len().saturating_sub(2));
                    }
                    if let (Some(pattern), Some(value)) = (items.get(slot.name_index), value) {
                        path.extend([1, slot.name_index]);
                        visit_pattern_expressions(
                            pattern,
                            root,
                            path,
                            &mut let_scope,
                            forms,
                            collected,
                            out,
                        );
                        path.truncate(path.len().saturating_sub(2));
                        introduce_value_binding(
                            pattern,
                            value,
                            root,
                            path,
                            &[1, slot.value_index],
                            pair,
                            &mut let_scope,
                            collected,
                            forms,
                        );
                    }
                }
                visit_sequence(
                    values.iter().skip(2),
                    root,
                    path,
                    &mut let_scope,
                    forms,
                    collected,
                    out,
                    Retention::Executable,
                );
            }
        }
        crate::resolver::ScopePlan::Match { .. } => {}
        crate::resolver::ScopePlan::Sequence if head == Some("block") => {
            let mut block_scope = scope.clone();
            visit_sequence(
                values.iter().skip(1),
                root,
                path,
                &mut block_scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
        }
        crate::resolver::ScopePlan::Sequence => {
            if let Some(form_head) = values.first() {
                for (argument_index, child) in values.iter().enumerate().skip(1) {
                    match crate::semantic_roles::normalized_child_role(
                        form_head,
                        argument_index - 1,
                    ) {
                        crate::semantic_roles::ChildRole::Value
                        | crate::semantic_roles::ChildRole::Inherit => {
                            path.push(argument_index);
                            visit_expr(
                                child,
                                root,
                                path,
                                scope,
                                forms,
                                collected,
                                out,
                                Retention::Executable,
                            );
                            path.pop();
                        }
                        crate::semantic_roles::ChildRole::Statement => {}
                        crate::semantic_roles::ChildRole::StatementSequence
                        | crate::semantic_roles::ChildRole::InheritedSequence => {
                            visit_sequence(
                                values.iter().skip(argument_index),
                                root,
                                path,
                                &mut scope.clone(),
                                forms,
                                collected,
                                out,
                                Retention::Executable,
                            );
                            break;
                        }
                    }
                }
            }
        }
        crate::resolver::ScopePlan::Call => {
            if values
                .first()
                .is_some_and(|head| matches!(head, SExpr::List { .. }))
            {
                path.push(0);
                visit_expr(
                    &values[0],
                    root,
                    path,
                    scope,
                    forms,
                    collected,
                    out,
                    Retention::Executable,
                );
                path.pop();
            }
            if let Some((receiver, _)) = values
                .first()
                .and_then(|head| crate::codegen::names::direct_member_call_parts(head))
            {
                observe_callable_capture(receiver, scope);
                scope.escape_producer(receiver);
            }
            for (index, child) in values.iter().enumerate().skip(1) {
                path.push(index);
                visit_expr(
                    child,
                    root,
                    path,
                    scope,
                    forms,
                    collected,
                    out,
                    Retention::Executable,
                );
                path.pop();
            }
            for (index, child) in values.iter().enumerate().skip(1) {
                let mut argument_path = path.clone();
                argument_path.push(index);
                expire_escaped_argument(child, root, &argument_path, scope, collected, forms);
            }
        }
        crate::resolver::ScopePlan::SourceFunction(None)
        | crate::resolver::ScopePlan::Class(None)
        | crate::resolver::ScopePlan::Class(Some(_)) => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn visit_conditional_join(
    values: &[SExpr],
    root: usize,
    path: &mut Vec<usize>,
    scope: &mut ProducerScope,
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
    out: &mut Vec<MatchObservation>,
) {
    let head = values.first().and_then(SExpr::as_form_head);
    let is_ternary = head == Some("?");
    if !matches!(head, Some("if" | "?"))
        || (is_ternary && values.len() != 4)
        || (!is_ternary && !(3..=4).contains(&values.len()))
    {
        for (index, child) in values.iter().enumerate().skip(1) {
            path.push(index);
            visit_expr(
                child,
                root,
                path,
                &mut scope.fork_branch(),
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.pop();
        }
        return;
    }

    let mut test_scope = scope.fork_branch();
    path.push(1);
    visit_expr(
        &values[1],
        root,
        path,
        &mut test_scope,
        forms,
        collected,
        out,
        Retention::Executable,
    );
    path.pop();
    let test_completes = expression_has_normal_outcome(&values[1]);

    let mut normal_scopes = Vec::new();
    let mut result_facts = Vec::new();
    let mut result_origins = Vec::new();
    let mut every_result_has_fact = true;
    for (index, expression) in values.iter().enumerate().skip(2) {
        let mut branch = test_scope.fork_branch();
        path.push(index);
        visit_expr(
            expression,
            root,
            path,
            &mut branch,
            forms,
            collected,
            out,
            Retention::Executable,
        );
        let result_fact = branch.expression_fact(root, path);
        let branch_origins = branch.expression_origins(root, path);
        path.pop();
        if test_completes && expression_has_normal_outcome(expression) {
            if let Some(fact) = result_fact {
                result_facts.push(fact);
            } else {
                every_result_has_fact = false;
            }
            if let Some(origins) = branch_origins {
                result_origins.push(origins);
            }
            normal_scopes.push(branch);
        }
    }

    if !is_ternary && values.len() == 3 && test_completes {
        normal_scopes.push(test_scope.fork_branch());
        every_result_has_fact = false;
    }

    let references: Vec<_> = normal_scopes.iter().collect();
    scope.merge_normal_branches(&references);
    record_joined_expression_fact(
        root,
        path,
        scope,
        JoinedResultEvidence {
            producer_facts: &result_facts,
            value_origins: &result_origins,
            complete: every_result_has_fact && result_facts.len() == normal_scopes.len(),
        },
        forms,
        collected,
    );
}

#[allow(clippy::too_many_arguments)]
fn visit_surface_conditional_join(
    clauses: &[crate::ast::surface::CondClause],
    root: usize,
    path: &mut Vec<usize>,
    scope: &mut ProducerScope,
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
    out: &mut Vec<MatchObservation>,
) {
    let mut test_scope = scope.fork_branch();
    let mut tests_complete = true;
    let mut normal_scopes = Vec::new();
    let mut result_facts = Vec::new();
    let mut result_origins = Vec::new();
    let mut every_result_has_fact = true;
    let has_else = clauses.iter().any(|clause| clause.test.is_none());

    for (index, clause) in clauses.iter().enumerate() {
        if let Some(test) = &clause.test {
            path.extend([index, 0]);
            visit_expr(
                test,
                root,
                path,
                &mut test_scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.truncate(path.len().saturating_sub(2));
            tests_complete &= expression_has_normal_outcome(test);
        }

        let mut branch = test_scope.fork_branch();
        path.extend([index, 1]);
        visit_expr(
            &clause.result,
            root,
            path,
            &mut branch,
            forms,
            collected,
            out,
            Retention::Executable,
        );
        let result_fact = branch.expression_fact(root, path);
        let branch_origins = branch.expression_origins(root, path);
        path.truncate(path.len().saturating_sub(2));
        if tests_complete && expression_has_normal_outcome(&clause.result) {
            if let Some(fact) = result_fact {
                result_facts.push(fact);
            } else {
                every_result_has_fact = false;
            }
            if let Some(origins) = branch_origins {
                result_origins.push(origins);
            }
            normal_scopes.push(branch);
        }
    }

    if !has_else && tests_complete {
        normal_scopes.push(test_scope);
        every_result_has_fact = false;
    }

    let references: Vec<_> = normal_scopes.iter().collect();
    scope.merge_normal_branches(&references);
    record_joined_expression_fact(
        root,
        path,
        scope,
        JoinedResultEvidence {
            producer_facts: &result_facts,
            value_origins: &result_origins,
            complete: every_result_has_fact && result_facts.len() == normal_scopes.len(),
        },
        forms,
        collected,
    );
}

struct JoinedResultEvidence<'a> {
    producer_facts: &'a [ProducerFact],
    value_origins: &'a [ValueOrigins],
    complete: bool,
}

fn record_joined_expression_fact(
    root: usize,
    path: &[usize],
    scope: &ProducerScope,
    evidence: JoinedResultEvidence<'_>,
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
) {
    if let Some(origins) = ValueOrigins::join(evidence.value_origins) {
        scope.record_expression_origins(root, path, origins);
    }
    if evidence.complete && !evidence.producer_facts.is_empty() {
        let token = ValueOriginId::Join {
            root,
            path: path.to_vec(),
        };
        let Some(joined) = ProducerFact::join(token, evidence.producer_facts) else {
            return;
        };
        if joined
            .cases
            .iter()
            .any(|producer_case| !safe_producer_case(&producer_case.case, forms, collected))
        {
            return;
        }
        scope.record_expression_fact(root, path, joined);
    }
}

fn expression_has_normal_outcome(expression: &SExpr) -> bool {
    let Some(values) = expression.as_list() else {
        return true;
    };
    match values.first().and_then(SExpr::as_form_head) {
        Some("throw" | "return") => false,
        Some("do") => values.iter().skip(1).all(expression_has_normal_outcome),
        Some("let") => values
            .get(2..)
            .is_none_or(|body| body.iter().all(expression_has_normal_outcome)),
        Some("if") => {
            values.len() < 4
                || values
                    .get(2..4)
                    .is_some_and(|branches| branches.iter().any(expression_has_normal_outcome))
        }
        Some("?") => values
            .get(2..4)
            .is_some_and(|branches| branches.iter().any(expression_has_normal_outcome)),
        Some("cond") => {
            let mut has_else = false;
            let mut has_normal_result = false;
            for clause in values.iter().skip(1).filter_map(SExpr::as_list) {
                if clause.first().and_then(SExpr::as_atom) == Some(":else") {
                    has_else = true;
                }
                if clause.last().is_some_and(expression_has_normal_outcome) {
                    has_normal_result = true;
                }
            }
            has_normal_result || !has_else
        }
        _ => true,
    }
}

#[allow(clippy::too_many_arguments)]
fn visit_raw_function(
    raw: &SExpr,
    regions: &crate::lexical_regions::FunctionRegions,
    root: usize,
    path: &mut Vec<usize>,
    incoming: &ProducerScope,
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
    out: &mut Vec<MatchObservation>,
) {
    let mut function_scope = incoming.clone();
    if let Some(name) = regions
        .name_path
        .as_ref()
        .and_then(|name_path| crate::lexical_regions::at_path(raw, name_path))
        .and_then(SExpr::as_atom)
    {
        function_scope.shadow(name.to_string());
    }
    for (clause_index, clause) in regions.clauses.iter().enumerate() {
        let mark = path.len();
        path.push(clause_index);
        let mut clause_scope = function_scope.clone();
        if let Some(params_path) = &clause.params_path
            && let Some(params) = crate::lexical_regions::at_path(raw, params_path)
        {
            for occurrence in crate::binding::kernel_param_names(params) {
                if occurrence.kind.shadows_values() {
                    clause_scope.shadow(occurrence.project().name);
                }
            }
        }
        for default in &clause.pattern_paths {
            if let Some(expression) = crate::lexical_regions::at_path(raw, default) {
                path.push(0);
                path.extend(default.0.iter().copied());
                visit_expr(
                    expression,
                    root,
                    path,
                    &mut clause_scope,
                    forms,
                    collected,
                    out,
                    Retention::RawPatternExpression,
                );
                path.truncate(mark + 1);
            }
        }
        for pre in &clause.pre_paths {
            if let Some(expression) = crate::lexical_regions::at_path(raw, pre) {
                path.push(1);
                path.extend(pre.0.iter().copied());
                visit_expr(
                    expression,
                    root,
                    path,
                    &mut clause_scope,
                    forms,
                    collected,
                    out,
                    Retention::Executable,
                );
                path.truncate(mark + 1);
            }
        }
        let body: Vec<&SExpr> = clause
            .body_paths
            .iter()
            .filter_map(|body_path| crate::lexical_regions::at_path(raw, body_path))
            .collect();
        path.push(3);
        visit_sequence(
            body.iter().copied(),
            root,
            path,
            &mut clause_scope,
            forms,
            collected,
            out,
            Retention::Executable,
        );
        path.pop();
        for post in &clause.post_paths {
            if let Some(expression) = crate::lexical_regions::at_path(raw, post) {
                path.push(2);
                path.extend(post.0.iter().copied());
                visit_expr(
                    expression,
                    root,
                    path,
                    &mut clause_scope,
                    forms,
                    collected,
                    out,
                    Retention::Executable,
                );
                path.truncate(mark + 1);
            }
        }
        path.truncate(mark);
    }
}

#[allow(clippy::too_many_arguments)]
fn visit_raw_class(
    raw: &SExpr,
    regions: &crate::lexical_regions::ClassRegions,
    root: usize,
    path: &mut Vec<usize>,
    incoming: &ProducerScope,
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
    out: &mut Vec<MatchObservation>,
) {
    let mut class_scope = incoming.clone();
    if let Some(name) = regions
        .name_path
        .as_ref()
        .and_then(|name_path| crate::lexical_regions::at_path(raw, name_path))
        .and_then(SExpr::as_atom)
    {
        class_scope.shadow(name.to_string());
    }
    for base in &regions.base_paths {
        if let Some(expression) = crate::lexical_regions::at_path(raw, base) {
            let mark = path.len();
            path.push(0);
            path.extend(base.0.iter().copied());
            visit_expr(
                expression,
                root,
                path,
                &mut class_scope,
                forms,
                collected,
                out,
                Retention::Executable,
            );
            path.truncate(mark);
        }
    }
    for (member_index, member) in regions.members.iter().enumerate() {
        let mut member_scope = class_scope.clone();
        for initializer in &member.init_paths {
            if let Some(expression) = crate::lexical_regions::at_path(raw, initializer) {
                let mark = path.len();
                path.extend([1, member_index]);
                path.extend(initializer.0.iter().copied());
                visit_expr(
                    expression,
                    root,
                    path,
                    &mut member_scope,
                    forms,
                    collected,
                    out,
                    Retention::Executable,
                );
                path.truncate(mark);
            }
        }
        if let Some(params_path) = &member.params_path
            && let Some(params) = crate::lexical_regions::at_path(raw, params_path)
        {
            for occurrence in crate::binding::kernel_param_names(params) {
                if occurrence.kind.shadows_values() {
                    member_scope.shadow(occurrence.project().name);
                }
            }
        }
        for default in &member.pattern_paths {
            if let Some(expression) = crate::lexical_regions::at_path(raw, default) {
                let mark = path.len();
                path.extend([2, member_index]);
                path.extend(default.0.iter().copied());
                visit_expr(
                    expression,
                    root,
                    path,
                    &mut member_scope,
                    forms,
                    collected,
                    out,
                    Retention::RawPatternExpression,
                );
                path.truncate(mark);
            }
        }
        let body: Vec<&SExpr> = member
            .body_paths
            .iter()
            .filter_map(|body_path| crate::lexical_regions::at_path(raw, body_path))
            .collect();
        path.extend([3, member_index]);
        visit_sequence(
            body.iter().copied(),
            root,
            path,
            &mut member_scope,
            forms,
            collected,
            out,
            Retention::Executable,
        );
        path.truncate(path.len().saturating_sub(2));
    }
}

fn raw_function_name(expression: &SExpr) -> Option<&str> {
    let regions = crate::lexical_regions::function_regions(expression)?;
    regions
        .name_path
        .as_ref()
        .and_then(|path| crate::lexical_regions::at_path(expression, path))
        .and_then(SExpr::as_atom)
}

fn is_direct_eval(expression: &SExpr, scope: &ProducerScope) -> bool {
    expression
        .as_list()
        .and_then(|values| values.first())
        .and_then(SExpr::as_form_head)
        == Some("eval")
        && !scope.shadowed.contains("eval")
}

fn observe_assignment(expression: &SExpr, scope: &mut ProducerScope) {
    let Some(values) = expression.as_list() else {
        return;
    };
    let (Some(head), Some(target)) = (values.first(), values.get(1)) else {
        return;
    };
    observe_write_operator(head, target, scope, expression.span());
}

fn observe_write_operator(
    head: &SExpr,
    target: &SExpr,
    scope: &mut ProducerScope,
    span: crate::reader::source_loc::Span,
) {
    let Some(raw_operator) = head.as_form_head() else {
        return;
    };
    let operator = raw_operator.strip_prefix("kernel:").unwrap_or(raw_operator);
    if !matches!(
        operator,
        "delete"
            | "++"
            | "--"
            | "+="
            | "-="
            | "*="
            | "/="
            | "%="
            | "**="
            | "<<="
            | ">>="
            | ">>>="
            | "&="
            | "|="
            | "^="
            | "&&="
            | "||="
            | "??="
    ) && !(operator == "=" && (head.is_kernel_escape() || raw_operator == "kernel:="))
    {
        return;
    }
    observe_frozen_outer_write(target, scope, span, false);
    invalidate_assignment_target(target, scope);
}

fn observe_raw_default_assignment(expression: &SExpr, scope: &mut ProducerScope) {
    let Some(values) = expression.as_list() else {
        return;
    };
    if values.first().and_then(SExpr::as_form_head) != Some("=") {
        return;
    }
    let Some(target) = values.get(1) else {
        return;
    };
    let destructuring = target
        .as_list()
        .and_then(|values| values.first())
        .and_then(SExpr::as_form_head)
        .is_some_and(|head| matches!(head, "object" | "array"));
    let names: Vec<String> = if destructuring {
        crate::binding::binding_names_in_pattern(target, crate::binding::BindingKind::Bind)
            .into_iter()
            .filter(|site| site.kind.shadows_values())
            .map(|site| site.name)
            .collect()
    } else {
        target.as_atom().map(str::to_owned).into_iter().collect()
    };
    for name in names {
        if !scope.shadowed.contains(&name) {
            scope.invalidate_producer(name);
        }
    }
}

fn invalidate_assignment_target(target: &SExpr, scope: &mut ProducerScope) {
    let names = target.as_atom().map(str::to_owned).into_iter();
    for name in names {
        if !name.contains(':') {
            scope.frozen_instance_bindings.remove(&name);
            scope.namespace_aliases.remove(&name);
        }
        if !scope.shadowed.contains(&name) {
            scope.invalidate_producer(name);
        }
    }
}

fn shadow_surface_declaration(form: &SurfaceForm, scope: &mut ProducerScope) {
    match form {
        SurfaceForm::Bind { name, .. } => introduce_raw_pattern(name, scope),
        SurfaceForm::BindGroup { bindings, .. } => {
            for binding in bindings {
                introduce_raw_pattern(&binding.name, scope);
            }
        }
        SurfaceForm::Func { name, .. } | SurfaceForm::Genfunc { name, .. } => {
            scope.shadow(name.clone());
        }
        SurfaceForm::Class { name, .. } => {
            if let Some(name) = name.as_atom() {
                scope.shadow(name.to_string());
            }
        }
        SurfaceForm::Async { inner, .. } | SurfaceForm::Export { inner, .. } => {
            shadow_surface_declaration(inner, scope);
        }
        _ => {}
    }
}

fn surface_declared_names(form: &SurfaceForm) -> Vec<String> {
    match form {
        SurfaceForm::Bind { name, .. } => {
            crate::binding::binding_names_in_pattern(name, crate::binding::BindingKind::Bind)
                .into_iter()
                .filter(|site| site.kind.shadows_values())
                .map(|site| site.name)
                .collect()
        }
        SurfaceForm::BindGroup { bindings, .. } => bindings
            .iter()
            .flat_map(|binding| {
                crate::binding::binding_names_in_pattern(
                    &binding.name,
                    crate::binding::BindingKind::Bind,
                )
            })
            .filter(|site| site.kind.shadows_values())
            .map(|site| site.name)
            .collect(),
        SurfaceForm::Func { name, .. } | SurfaceForm::Genfunc { name, .. } => {
            vec![name.clone()]
        }
        SurfaceForm::Class { name, .. } => name.as_atom().map(str::to_owned).into_iter().collect(),
        SurfaceForm::Async { inner, .. } | SurfaceForm::Export { inner, .. } => {
            surface_declared_names(inner)
        }
        _ => Vec::new(),
    }
}

#[allow(clippy::too_many_arguments)]
fn visit_pattern_expressions(
    pattern: &SExpr,
    root: usize,
    path: &mut Vec<usize>,
    scope: &mut ProducerScope,
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
    out: &mut Vec<MatchObservation>,
) {
    let mark = path.len();
    for slot in crate::lexical_regions::raw_pattern_paths(pattern) {
        if let Some(value) = crate::lexical_regions::at_path(pattern, &slot.path) {
            path.extend(&slot.path.0);
            visit_expr(
                value,
                root,
                path,
                scope,
                forms,
                collected,
                out,
                Retention::RawPatternExpression,
            );
            path.truncate(mark);
        }
    }
}

fn introduce_raw_pattern(pattern: &SExpr, scope: &mut ProducerScope) {
    for site in crate::binding::binding_names_in_pattern(pattern, crate::binding::BindingKind::Bind)
    {
        if site.kind.shadows_values() {
            scope.shadow(site.name);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn introduce_value_binding(
    pattern: &SExpr,
    value: &SExpr,
    root: usize,
    path: &[usize],
    value_path: &[usize],
    slot: usize,
    scope: &mut ProducerScope,
    collected: &CollectedAnalysisInputs,
    forms: &[SurfaceForm],
) {
    let mut expression_path = path.to_vec();
    expression_path.extend(value_path);
    let candidate = scope
        .expression_fact(root, &expression_path)
        .or_else(|| producer_fact_for_value(value, scope, collected))
        .filter(|fact| {
            fact.cases
                .iter()
                .all(|producer_case| safe_producer_case(&producer_case.case, forms, collected))
        });
    let origins = scope
        .expression_origins(root, &expression_path)
        .or_else(|| origin_fact_for_value(value, scope, collected, forms));

    let Some(name) = pattern.as_atom().filter(|name| *name != "_") else {
        introduce_raw_pattern(pattern, scope);
        return;
    };
    let namespace_alias = value.as_atom().and_then(|source_name| {
        if let Some(owner) = scope.namespace_aliases.get(source_name) {
            return Some(owner.clone());
        }
        if scope.shadowed.contains(source_name) {
            return None;
        }
        scope.frozen_owners.get(source_name).cloned()
    });
    let frozen_instance_alias = value
        .as_atom()
        .and_then(|source_name| scope.frozen_instance_bindings.get(source_name).cloned())
        .or_else(|| {
            let (name, is_singleton) = if let Some(name) = value.as_atom() {
                (name, true)
            } else {
                (value.as_list()?.first()?.as_atom()?, false)
            };
            if scope.shadowed.contains(name) {
                return None;
            }
            let (owner, singleton) = scope.frozen_flat_cases.get(name)?;
            (*singleton == is_singleton).then(|| owner.clone())
        })
        .or_else(|| {
            candidate.as_ref().and_then(|fact| {
                fact.cases
                    .iter()
                    .find(|case| {
                        (case.is_instance || case.singleton)
                            && scope
                                .frozen_owners
                                .values()
                                .any(|owner| *owner == case.case.owner)
                    })
                    .map(|case| case.case.owner.clone())
            })
        });
    let captured_forward = scope
        .pending_captures
        .get(name)
        .is_some_and(|captured| captured.get());
    if captured_forward
        && candidate.is_none()
        && let Some(origins) = &origins
    {
        scope.expire_origins(origins);
    }
    introduce_raw_pattern(pattern, scope);
    if let Some(owner) = namespace_alias {
        scope.namespace_aliases.insert(name.to_owned(), owner);
    }
    if let Some(owner) = frozen_instance_alias {
        scope
            .frozen_instance_bindings
            .insert(name.to_owned(), owner);
    }
    if let Some(candidate) = candidate {
        if captured_forward {
            scope.expire_fact(&candidate);
        }
        let binding = ProducerBindingId {
            root,
            path: path.to_vec(),
            slot,
        };
        scope.install_producer_fact(name, binding.clone(), candidate);
        if let Some(origins) = origins {
            scope.install_origin_fact(name, binding, origins);
        }
    } else if let Some(origins) = origins {
        scope.install_origin_fact(
            name,
            ProducerBindingId {
                root,
                path: path.to_vec(),
                slot,
            },
            origins,
        );
    }
}

fn producer_fact_for_value(
    value: &SExpr,
    scope: &ProducerScope,
    collected: &CollectedAnalysisInputs,
) -> Option<ProducerFact> {
    if value.name_res() == NameRes::BindingRef
        && let Some(name) = value.as_atom()
    {
        return scope.producer_fact(name);
    }
    if let Some(occurrence) = value
        .as_list()
        .and_then(|values| values.first())
        .and_then(SExpr::qualified_call_id)
        && let Some(case) = collected.lexical_owners.qualified_call_case(occurrence)
    {
        return Some(ProducerFact::single(
            ValueOriginId::Qualified(occurrence),
            case.clone(),
            false,
            true,
        ));
    }
    if let Some(occurrence) = value.qualified_call_id()
        && let Some(case) = collected.lexical_owners.qualified_value_case(occurrence)
    {
        let origin = scope.singleton_origin(occurrence, case);
        return Some(ProducerFact::single(origin, case.clone(), true, false));
    }
    None
}

fn origin_fact_for_value(
    value: &SExpr,
    scope: &ProducerScope,
    collected: &CollectedAnalysisInputs,
    forms: &[SurfaceForm],
) -> Option<ValueOrigins> {
    if value.name_res() == NameRes::BindingRef
        && let Some(name) = value.as_atom()
    {
        return scope.origin_fact(name);
    }
    if let Some(occurrence) = value
        .as_list()
        .and_then(|values| values.first())
        .and_then(SExpr::qualified_call_id)
        && let Some(case) = collected.lexical_owners.qualified_call_case(occurrence)
    {
        return Some(ValueOrigins::from_producer_fact(&ProducerFact::single(
            ValueOriginId::Qualified(occurrence),
            case.clone(),
            false,
            true,
        )));
    }
    if let Some(occurrence) = value.qualified_call_id()
        && let Some(case) = collected.lexical_owners.qualified_value_case(occurrence)
        && safe_singleton_case(case, forms, collected)
    {
        return Some(ValueOrigins::from_producer_fact(&ProducerFact::single(
            scope.singleton_origin(occurrence, case),
            case.clone(),
            true,
            false,
        )));
    }
    None
}

fn is_storage_expression(expression: &SExpr) -> bool {
    expression
        .as_list()
        .and_then(|values| values.first())
        .and_then(SExpr::as_form_head)
        .is_some_and(|head| matches!(head, "object" | "array" | "array-literal"))
}

fn expire_escaped_argument(
    expression: &SExpr,
    root: usize,
    path: &[usize],
    scope: &mut ProducerScope,
    collected: &CollectedAnalysisInputs,
    forms: &[SurfaceForm],
) {
    if let Some(origins) = scope
        .expression_origins(root, path)
        .or_else(|| origin_fact_for_value(expression, scope, collected, forms))
    {
        scope.expire_origins(&origins);
        return;
    }
    if expression.name_res() == NameRes::BindingRef
        && let Some(name) = expression.as_atom()
        && scope.origin_bindings.contains_key(name)
    {
        scope.escape_producer(name);
        return;
    }
    if let Some(occurrence) = expression.qualified_call_id()
        && let Some(case) = collected.lexical_owners.qualified_value_case(occurrence)
        && safe_singleton_case(case, forms, collected)
    {
        let fact = ProducerFact::single(
            scope.singleton_origin(occurrence, case),
            case.clone(),
            true,
            false,
        );
        scope.expire_fact(&fact);
        return;
    }
    if is_storage_expression(expression) {
        observe_storage_escape(expression, root, path, scope, collected, forms);
    }
}

fn observe_storage_escape(
    expression: &SExpr,
    root: usize,
    path: &[usize],
    scope: &mut ProducerScope,
    collected: &CollectedAnalysisInputs,
    forms: &[SurfaceForm],
) {
    if let Some(origins) = scope
        .expression_origins(root, path)
        .or_else(|| origin_fact_for_value(expression, scope, collected, forms))
    {
        scope.expire_origins(&origins);
        return;
    }
    let Some(values) = expression.as_list() else {
        return;
    };
    let Some(head) = values.first().and_then(SExpr::as_form_head) else {
        return;
    };
    if !matches!(head, "object" | "array" | "array-literal") {
        return;
    }
    for (index, child) in values.iter().enumerate().skip(1) {
        let mut child_path = path.to_vec();
        child_path.push(index);
        observe_storage_escape(child, root, &child_path, scope, collected, forms);
    }
}

fn producer_reference_name(atom: &str, scope: &ProducerScope) -> Option<String> {
    scope
        .producer_bindings
        .keys()
        .map(String::as_str)
        .chain(scope.origin_bindings.keys().map(String::as_str))
        .chain(scope.capture_origins.keys().map(String::as_str))
        .chain(scope.pending_captures.keys().map(String::as_str))
        .find(|name| {
            atom == *name
                || atom
                    .strip_prefix(*name)
                    .is_some_and(|suffix| suffix.starts_with(':'))
        })
        .map(str::to_owned)
}

fn observe_callable_capture(atom: &str, scope: &mut ProducerScope) {
    let Some(name) = producer_reference_name(atom, scope) else {
        return;
    };
    if let Some(fact) = scope.capture_origins.get(&name) {
        scope.expire_origins(fact);
    } else if let Some(captured) = scope.pending_captures.get(&name) {
        captured.set(true);
    }
}

fn safe_fielded_case(
    case: &CaseRef,
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
) -> bool {
    collected
        .local_types
        .case_field_count(case, forms)
        .is_some_and(|field_count| field_count > 0)
        && safe_case_owner(case, forms, collected)
}

fn safe_singleton_case(
    case: &CaseRef,
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
) -> bool {
    collected.local_types.case_field_count(case, forms) == Some(0)
        && safe_case_owner(case, forms, collected)
}

fn safe_case_owner(
    case: &CaseRef,
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
) -> bool {
    collected
        .local_types
        .owner_source_ordinal(&case.owner)
        .and_then(|ordinal| collected.local_types.declaration_at_forms(forms, ordinal))
        .is_some_and(|declaration| {
            !declaration.constructors.iter().any(|constructor| {
                constructor
                    .fields
                    .iter()
                    .any(|field| to_js_identifier(&field.name) == "tag")
            })
        })
}

fn safe_producer_case(
    case: &CaseRef,
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
) -> bool {
    safe_fielded_case(case, forms, collected) || safe_singleton_case(case, forms, collected)
}

fn introduce_surface_pattern(pattern: &Pattern, scope: &mut ProducerScope) {
    match pattern {
        Pattern::Binding { name, .. } if name != "_" => scope.shadow(name.clone()),
        Pattern::Constructor { bindings, .. } | Pattern::QualifiedConstructor { bindings, .. } => {
            for binding in bindings {
                introduce_surface_pattern(binding, scope);
            }
        }
        Pattern::Obj { pairs, .. } => {
            for (_, binding) in pairs {
                introduce_surface_pattern(binding, scope);
            }
        }
        Pattern::Wildcard(_) | Pattern::Literal(_) | Pattern::Binding { .. } => {}
    }
}

fn prove_subject(
    target: &SExpr,
    clauses: &[MatchClause],
    target_fact: Option<&ProducerFact>,
    scope: &ProducerScope,
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
) -> SubjectProof {
    if scope.opaque_eval.get() {
        return SubjectProof::Unproved(UnprovedReason::OpaqueEvaluation);
    }
    if let Some(fact) = target_fact
        && fact
            .cases
            .iter()
            .all(|producer_case| safe_producer_case(&producer_case.case, forms, collected))
        && let Some(owner) = fact.owner()
    {
        return SubjectProof::Proven {
            owner: owner.clone(),
            producer_cases: fact.case_refs(),
        };
    }
    if let Some((_producer_alias, _)) = target
        .as_list()
        .and_then(|values| values.first())
        .and_then(crate::codegen::names::direct_member_call_parts)
        && let Some(pattern_id) = clauses.iter().find_map(|clause| match &clause.pattern {
            Pattern::QualifiedConstructor {
                occurrence: Some(id),
                ..
            } => Some(*id),
            _ => None,
        })
        && let Some(producer_case) = collected
            .lexical_owners
            .qualified_pattern_producer(pattern_id)
        && let Some(owner_name) = collected
            .local_types
            .owner_name(&producer_case.owner, forms)
        && let Some(owner_ordinal) = collected
            .local_types
            .owner_source_ordinal(&producer_case.owner)
        && let Some(declaration) = collected
            .local_types
            .declaration_at_forms(forms, owner_ordinal)
        && !declaration.constructors.iter().any(|constructor| {
            constructor
                .fields
                .iter()
                .any(|field| to_js_identifier(&field.name) == "tag")
        })
        && collected
            .local_types
            .case_field_count(producer_case, forms)
            .is_some_and(|field_count| field_count > 0)
    {
        let _ = owner_name;
        return SubjectProof::Proven {
            owner: producer_case.owner.clone(),
            producer_cases: vec![producer_case.clone()],
        };
    }
    if target.name_res() == NameRes::BindingRef
        && let Some(name) = target.as_atom()
        && let Some(fact) = scope.producer_fact(name)
        && fact
            .cases
            .iter()
            .all(|producer_case| safe_producer_case(&producer_case.case, forms, collected))
    {
        let Some(owner) = fact.owner() else {
            return SubjectProof::Unproved(UnprovedReason::NotFreshConstructorCall);
        };
        return SubjectProof::Proven {
            owner: owner.clone(),
            producer_cases: fact.case_refs(),
        };
    }
    if let Some(occurrence) = target.qualified_call_id()
        && let Some(case) = collected.lexical_owners.qualified_value_case(occurrence)
        && safe_singleton_case(case, forms, collected)
    {
        return SubjectProof::Proven {
            owner: case.owner.clone(),
            producer_cases: vec![case.clone()],
        };
    }
    let Some(values) = target.as_list() else {
        return SubjectProof::Unproved(UnprovedReason::NotFreshConstructorCall);
    };
    let Some(name) = values.first().and_then(SExpr::as_atom) else {
        return SubjectProof::Unproved(UnprovedReason::NotFreshConstructorCall);
    };
    if scope.invalidated_producers.borrow().contains(name) {
        return SubjectProof::Unproved(UnprovedReason::MutatedProducer);
    }
    if scope.shadowed.contains(name) {
        return SubjectProof::Unproved(UnprovedReason::ShadowedProducer);
    }
    let Some(case) = collected.registry.local_case(name).cloned() else {
        return SubjectProof::Unproved(UnprovedReason::NonLocalProducer);
    };
    if collected
        .local_types
        .case_owner_name(&case, forms)
        .is_none()
    {
        return SubjectProof::Unproved(UnprovedReason::NonLocalProducer);
    }
    let Some(type_def) = collected.registry.owning_type_of(name) else {
        return SubjectProof::Unproved(UnprovedReason::NonLocalProducer);
    };
    let Some(constructor) = collected.registry.lookup_constructor(name) else {
        return SubjectProof::Unproved(UnprovedReason::NonLocalProducer);
    };
    if constructor.fields.is_empty() {
        return SubjectProof::Unproved(UnprovedReason::ZeroFieldProducer);
    }
    if type_def.constructors.iter().any(|constructor| {
        constructor
            .fields
            .iter()
            .any(|field| to_js_identifier(&field.name) == "tag")
    }) {
        return SubjectProof::Unproved(UnprovedReason::UnsafeRepresentation);
    }
    SubjectProof::Proven {
        owner: case.owner.clone(),
        producer_cases: vec![case],
    }
}

fn coverage_facts(
    owner: &OwnerRef,
    clauses: &[MatchClause],
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
) -> Option<(Vec<MissingCase>, Option<WrongOwnerArm>)> {
    let owner_name = collected.local_types.owner_name(owner, forms)?;
    let owner_ordinal = collected.local_types.owner_source_ordinal(owner)?;
    let declared_cases = collected.local_types.cases_at(owner_ordinal)?;
    let match_registry = collected.local_types.is_external(owner_ordinal).then(|| {
        collected
            .local_types
            .match_registry(&collected.registry, forms)
    });
    let registry = match_registry.as_ref().unwrap_or(&collected.registry);
    let registry_name = if match_registry.is_some() {
        collected.local_types.match_owner_key(owner)?
    } else {
        owner_name.to_owned()
    };
    let constructors = registry.all_constructors_of(&registry_name);
    if declared_cases.len() != constructors.len() || declared_cases.is_empty() {
        return None;
    }
    let mut family = Vec::with_capacity(constructors.len());
    for case in declared_cases {
        let name = collected.local_types.case_name(case, forms)?;
        let normalized_name = to_js_identifier(name);
        if case.owner != *owner || collected.local_types.case_owner_name(case, forms).is_none() {
            return None;
        }
        let arity = collected.local_types.case_field_count(case, forms)?;
        family.push((normalized_name, arity, case.clone()));
    }

    let mut matrix = Vec::new();
    for clause in clauses.iter().filter(|clause| clause.guard.is_none()) {
        if let Some(row) = admitted_coverage_row(&clause.pattern, owner, forms, collected) {
            matrix.push(vec![row]);
        }
    }

    let mut missing = Vec::new();
    for (name, arity, case) in &family {
        let candidate = DeconPattern::Constructor {
            type_name: registry_name.clone(),
            ctor_name: name.clone(),
            fields: vec![DeconPattern::Wildcard; *arity],
        };
        if crate::analysis::maranget::is_useful(&matrix, &[candidate], registry) {
            missing.push(MissingCase {
                name: name.clone(),
                case: case.clone(),
            });
        }
    }

    let wrong_owner =
        clauses
            .iter()
            .enumerate()
            .find_map(|(index, clause)| match &clause.pattern {
                Pattern::Constructor { name, .. } => {
                    let constructor = collected.registry.lookup_constructor(name)?;
                    let case_is_owned = collected
                        .registry
                        .local_case(name)
                        .is_some_and(|case| case.owner == *owner);
                    (constructor.owning_type != owner_name || !case_is_owned).then(|| {
                        WrongOwnerArm {
                            index,
                            name: name.clone(),
                        }
                    })
                }
                Pattern::QualifiedConstructor {
                    occurrence: Some(id),
                    case_name,
                    ..
                } => {
                    let case = collected.lexical_owners.qualified_pattern_case(*id)?;
                    (case.owner != *owner).then(|| WrongOwnerArm {
                        index,
                        name: to_js_identifier(case_name),
                    })
                }
                _ => None,
            });

    Some((missing, wrong_owner))
}

fn admitted_coverage_row(
    pattern: &Pattern,
    owner: &OwnerRef,
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
) -> Option<DeconPattern> {
    match pattern {
        Pattern::Wildcard(_) | Pattern::Binding { .. } => Some(DeconPattern::Wildcard),
        Pattern::Constructor { name, bindings, .. } => {
            let case = collected.registry.local_case(name)?;
            if case.owner != *owner || collected.local_types.case_owner_name(case, forms).is_none()
            {
                return None;
            }
            let constructor = collected.registry.lookup_constructor(name)?;
            let children = if bindings.len() >= constructor.fields.len() {
                &bindings[..constructor.fields.len()]
            } else {
                bindings.as_slice()
            };
            if children
                .iter()
                .any(|child| !matches!(child, Pattern::Wildcard(_) | Pattern::Binding { .. }))
            {
                return None;
            }
            let mut lowered = deconstruct_pattern(pattern, &collected.registry).ok()?;
            if let DeconPattern::Constructor { fields, .. } = &mut lowered {
                fields.resize(constructor.fields.len(), DeconPattern::Wildcard);
                fields.truncate(constructor.fields.len());
            }
            Some(lowered)
        }
        Pattern::QualifiedConstructor {
            occurrence: Some(id),
            bindings,
            ..
        } => {
            let case = collected.lexical_owners.qualified_pattern_case(*id)?;
            if case.owner != *owner {
                return None;
            }
            let name = collected.local_types.case_name(case, forms)?;
            let arity = collected.local_types.case_field_count(case, forms)?;
            let mut fields = Vec::with_capacity(arity);
            for binding in bindings.iter().take(arity) {
                match binding {
                    Pattern::Wildcard(_) | Pattern::Binding { .. } => {
                        fields.push(DeconPattern::Wildcard)
                    }
                    Pattern::Literal(_) => {
                        fields.push(deconstruct_pattern(binding, &collected.registry).ok()?)
                    }
                    Pattern::QualifiedConstructor {
                        occurrence: Some(nested),
                        ..
                    } if collected
                        .lexical_owners
                        .qualified_pattern_case(*nested)
                        .is_some() =>
                    {
                        fields.push(DeconPattern::Wildcard)
                    }
                    _ => return None,
                }
            }
            fields.resize(arity, DeconPattern::Wildcard);
            Some(DeconPattern::Constructor {
                type_name: if collected
                    .local_types
                    .is_external(collected.local_types.owner_source_ordinal(owner)?)
                {
                    collected.local_types.match_owner_key(owner)?
                } else {
                    collected.local_types.owner_name(owner, forms)?.to_owned()
                },
                ctor_name: to_js_identifier(name),
                fields,
            })
        }
        Pattern::Literal(_) | Pattern::QualifiedConstructor { .. } | Pattern::Obj { .. } => None,
    }
}

fn pattern_observation_safe(
    pattern: &Pattern,
    owner: &OwnerRef,
    producer_cases: &[CaseRef],
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
) -> bool {
    match pattern {
        Pattern::Wildcard(_) | Pattern::Binding { .. } | Pattern::Literal(_) => true,
        Pattern::Constructor { name, bindings, .. } => {
            let Some(constructor) = collected.registry.lookup_constructor(name) else {
                return false;
            };
            bindings
                .iter()
                .enumerate()
                .all(|(index, child)| match child {
                    Pattern::Wildcard(_) => true,
                    Pattern::Binding { .. } | Pattern::Literal(_) => {
                        constructor.fields.get(index).is_some_and(|field| {
                            field.name != "__proto__"
                                && to_js_identifier(&field.name) != "__proto__"
                        })
                    }
                    Pattern::Constructor { .. }
                    | Pattern::QualifiedConstructor { .. }
                    | Pattern::Obj { .. } => false,
                })
        }
        Pattern::QualifiedConstructor {
            occurrence: Some(id),
            bindings,
            ..
        } => {
            collected
                .lexical_owners
                .qualified_pattern_case(*id)
                .is_some()
                && bindings
                    .iter()
                    .all(|binding| nested_qualified_pattern_safe(binding, collected))
        }
        Pattern::QualifiedConstructor { .. } => false,
        Pattern::Obj { pairs, .. } => {
            if collected.local_types.owner_name(owner, forms).is_none() {
                return false;
            }
            if producer_cases.is_empty() {
                return false;
            }
            pairs.iter().all(|(key, child)| {
                let verified_tag = key == "tag"
                    && matches!(
                        child,
                        Pattern::Wildcard(_) | Pattern::Binding { .. } | Pattern::Literal(_)
                    );
                let verified_field = key != "__proto__"
                    && producer_cases.iter().all(|case| {
                        collected
                            .local_types
                            .case_field_names(case, forms)
                            .is_some_and(|fields| {
                                fields
                                    .iter()
                                    .any(|field| to_js_identifier(field) == *key && *key != "tag")
                            })
                    })
                    && matches!(
                        child,
                        Pattern::Wildcard(_) | Pattern::Binding { .. } | Pattern::Literal(_)
                    );
                verified_tag || verified_field
            })
        }
    }
}

fn nested_qualified_pattern_safe(pattern: &Pattern, collected: &CollectedAnalysisInputs) -> bool {
    match pattern {
        Pattern::Wildcard(_) | Pattern::Binding { .. } | Pattern::Literal(_) => true,
        Pattern::QualifiedConstructor {
            occurrence: Some(id),
            bindings,
            ..
        } => {
            collected
                .lexical_owners
                .qualified_pattern_case(*id)
                .is_some()
                && bindings
                    .iter()
                    .all(|binding| nested_qualified_pattern_safe(binding, collected))
        }
        Pattern::Constructor { .. }
        | Pattern::QualifiedConstructor { .. }
        | Pattern::Obj { .. } => false,
    }
}

fn literal_boolean(expression: &SExpr) -> bool {
    matches!(expression, SExpr::Bool { .. })
        || matches!(expression.as_atom(), Some("true" | "false"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{classifier, reader, resolver};

    const S25_REGION_SUITE_SOURCE: &str = r#"
(type Shape :constructors ((Filled :number amount) Empty))
(bind root-value (match (Filled 1) ((Filled amount) amount) (Empty 0)))
(bind let-value (let (value (match (Filled 2) ((Filled amount) amount) (Empty 0))) value))
(bind call-value (+ 3 (match (Filled 4) ((Filled amount) amount) (Empty 0))))
(bind conditional-value (if true (match (Filled 5) ((Filled amount) amount) (Empty 0)) (match (Filled 6) ((Filled amount) amount) (Empty 0))))
(bind logical-value (and (match (Filled 7) ((Filled amount) true) (Empty false)) (match (Filled 8) ((Filled amount) true) (Empty false))))
(bind nested-value (match (Filled 9) ((Filled amount) (match (Filled amount) ((Filled inner) inner) (Empty 0))) (Empty 0)))
(func contracted :args (:number seed) :returns :number
  :pre (match (Filled seed) ((Filled amount) (> amount 0)) (Empty false))
  :post (match (Filled seed) ((Filled amount) (> amount 0)) (Empty false))
  :body (match (Filled seed) ((Filled amount) amount) (Empty 0)))
(bind lambda-value ((fn (:number seed) (match (Filled seed) ((Filled amount) amount) (Empty 0))) 13))
(while false (match (Filled 14) ((Filled amount) amount) (Empty 0)))
(for-of item #a(15) (match (Filled item) ((Filled amount) amount) (Empty 0)))
             (bind Worker (class-expr ()
               (field value (match (Filled 16) ((Filled amount) amount) (Empty 0)))
               (read () (return (match (Filled 17) ((Filled amount) amount) (Empty 0))))))
(bind worker (new Worker))
             (console:log (+ root-value let-value call-value (if conditional-value 1 0) (if logical-value 1 0) nested-value (contracted 18) lambda-value worker:value (worker:read)))
"#;

    fn analyze_source(
        source: &str,
    ) -> Result<super::super::AnalyzedUnit, super::super::AnalysisFailure> {
        let parsed = reader::read(source).expect("source parses");
        let resolved = resolver::resolve(&parsed);
        let forms = classifier::classify(&resolved).expect("source classifies");
        super::super::analyze(forms)
    }

    #[test]
    fn strict_fielded_binding_carries_qualified_owner_to_its_match() {
        let source = "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
                     (func partial :args () :returns :any :body\n\
                       (do (bind selected (Choice:Beta 29))\n\
                           (match selected ((Choice:Alpha value) value))))";
        let parsed = reader::read(source).expect("source parses");
        let resolved = resolver::resolve(&parsed);
        let forms = classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("source classifies");
        let collected = super::super::collect_analysis_inputs(&forms, true, None, false);
        let observations = observe_forms(&forms, &collected);
        let proof = observations
            .iter()
            .find(|observation| matches!(observation.proof, SubjectProof::Proven { .. }))
            .map(|observation| &observation.proof);
        assert!(
            proof.is_some(),
            "qualified fielded binding did not carry an owner fact: {observations:?}"
        );
    }

    #[test]
    fn explicit_any_match_with_constructor_rows_requires_source_fallback() {
        let failure = analyze_source(
            "(type Shape :constructors ((Filled :number amount) Empty))\n\
             (func inspect :args (:any response) :returns :any\n\
               :body (match response ((Filled amount) amount) (Empty 0)))",
        )
        .expect_err("constructor rows do not close an explicit :any subject");
        let errors: Vec<_> = failure
            .diagnostics()
            .iter()
            .filter(|diagnostic| diagnostic.severity == crate::diagnostics::Severity::Error)
            .collect();
        assert_eq!(
            errors.len(),
            1,
            "expected one primary diagnostic: {errors:?}"
        );
        assert_eq!(
            errors[0].message,
            "non-exhaustive match: an explicit :any subject requires an unguarded fallback"
        );
        assert_eq!(
            errors[0].suggestion.as_deref(),
            Some("add an unguarded wildcard `_` or binding clause")
        );
        assert_eq!(errors[0].span.start.line, 3);
        assert_eq!(errors[0].span.start.column, 7);
    }

    #[test]
    fn explicit_any_guarded_catchall_is_partial_but_binding_is_a_fallback() {
        let guarded = analyze_source(
            "(func inspect :args (:any response) :returns :any\n\
               :body (match response (_ :when true null)))",
        )
        .expect_err("guarded rows are conservatively partial, even for literal true");
        let guarded_errors: Vec<_> = guarded
            .diagnostics()
            .iter()
            .filter(|diagnostic| diagnostic.severity == crate::diagnostics::Severity::Error)
            .collect();
        assert_eq!(guarded_errors.len(), 1);
        assert_eq!(
            guarded_errors[0].message,
            "non-exhaustive match: an explicit :any subject requires an unguarded fallback"
        );

        analyze_source(
            "(func inspect :args (:any response) :returns :any\n\
               :body (match response ((Unknown value) value)\n\
                 (selected-value selected-value)))",
        )
        .expect("an unguarded binding catches every input without validating constructor rows");
    }

    #[test]
    fn explicit_any_formal_survives_lexical_capture_but_not_local_shadowing() {
        let captured = analyze_source(
            "(func inspect :args (:any response) :returns :any\n\
               :body (fn () (match response ((Filled value) value))))",
        )
        .expect_err("a closure captures the same :any formal");
        let captured_errors: Vec<_> = captured
            .diagnostics()
            .iter()
            .filter(|diagnostic| diagnostic.severity == crate::diagnostics::Severity::Error)
            .collect();
        assert_eq!(captured_errors.len(), 1);

        analyze_source(
            "(func inspect :args (:any response) :returns :any\n\
               :body (let (response response)\n\
                 (match response ((Filled value) value))))",
        )
        .expect("the same spelling is open only while its formal binding is current");

        analyze_source(
            "(func inspect :args (:any response) :returns :any\n\
               :body (let (alias response)\n\
                 (match alias ((Filled value) value) (Empty 0))))",
        )
        .expect("an alias is not the direct binding identity of the formal");
    }

    #[test]
    fn explicit_any_requirement_survives_closed_proof_invalidation() {
        let failure = analyze_source(
            "(type Shape :constructors ((Filled :number amount) Empty))\n\
             (func inspect :args (:any response) :returns :any\n\
               :body (match response ((Filled amount) amount) (Empty 0)))\n\
             (eval \"runtime mutation\")",
        )
        .expect_err("unit-wide opaque evaluation cannot clear the open requirement");
        let errors: Vec<_> = failure
            .diagnostics()
            .iter()
            .filter(|diagnostic| diagnostic.severity == crate::diagnostics::Severity::Error)
            .collect();
        assert_eq!(errors.len(), 1);
        assert_eq!(
            errors[0].message,
            "non-exhaustive match: an explicit :any subject requires an unguarded fallback"
        );
    }

    #[test]
    fn s25_native_observation_request_report() {
        let Ok(request_path) = std::env::var("LYKN_S25_NATIVE_REQUEST") else {
            return;
        };
        let request_source = std::fs::read_to_string(&request_path)
            .unwrap_or_else(|error| panic!("read S25 native request {request_path}: {error}"));
        let request: serde_json::Value = serde_json::from_str(&request_source)
            .unwrap_or_else(|error| panic!("parse S25 native request {request_path}: {error}"));
        let units = request
            .get("units")
            .and_then(serde_json::Value::as_array)
            .expect("S25 native request must contain a units array");
        let reports: Vec<_> = units.iter().map(observe_request_unit).collect();
        let report_path = request
            .get("report_path")
            .and_then(serde_json::Value::as_str)
            .expect("S25 native request must contain a string report_path");
        let report = serde_json::json!({ "units": reports });
        let report = serde_json::to_vec_pretty(&report).expect("serialize native report");
        std::fs::write(report_path, report)
            .unwrap_or_else(|error| panic!("write S25 native report {report_path}: {error}"));
    }

    fn observe_request_unit(unit: &serde_json::Value) -> serde_json::Value {
        let id = unit
            .get("id")
            .and_then(serde_json::Value::as_str)
            .expect("each S25 native unit must have a string id");
        let builtin = unit.get("builtin").and_then(serde_json::Value::as_str);
        let source = if builtin == Some("region-suite") {
            S25_REGION_SUITE_SOURCE
        } else {
            unit.get("source")
                .and_then(serde_json::Value::as_str)
                .expect("each S25 native unit must have a string source")
        };
        let source_path = match unit.get("source_path") {
            None | Some(serde_json::Value::Null) => None,
            Some(value) => Some(std::path::Path::new(
                value
                    .as_str()
                    .expect("S25 source_path must be a string or null"),
            )),
        };
        let imports = match unit.get("imports") {
            None | Some(serde_json::Value::Null) => None,
            Some(value) => Some(
                value
                    .as_object()
                    .expect("S25 imports must be an object or null")
                    .iter()
                    .map(|(key, value)| {
                        (
                            key.clone(),
                            value
                                .as_str()
                                .expect("S25 import values must be strings")
                                .to_owned(),
                        )
                    })
                    .collect::<std::collections::HashMap<_, _>>(),
            ),
        };

        let parsed = match reader::read(source) {
            Ok(parsed) => parsed,
            Err(error) => {
                return serde_json::json!({
                    "id": id,
                    "stage": "read",
                    "failure": error.to_string(),
                });
            }
        };
        let expanded = match crate::expander::expand(parsed, source_path, imports.as_ref()) {
            Ok(expanded) => expanded,
            Err(error) => {
                return serde_json::json!({
                    "id": id,
                    "stage": "expand",
                    "failure": error.to_string(),
                });
            }
        };
        let parsed_count = expanded.len();
        let resolved = resolver::resolve(&expanded);
        let is_lyk = source_path
            .and_then(std::path::Path::extension)
            .is_some_and(|extension| extension == "lyk");
        let forms = match classifier::classify_with_options(
            &resolved,
            classifier::ClassifierOptions {
                strict: !is_lyk,
                kernel_only: false,
            },
        ) {
            Ok(forms) => forms,
            Err(diagnostics) => {
                return serde_json::json!({
                    "id": id,
                    "stage": "classify",
                    "failure": diagnostics.iter().map(ToString::to_string).collect::<Vec<_>>(),
                    "expanded_forms": parsed_count,
                });
            }
        };
        let collected = super::super::collect_analysis_inputs(&forms, false, None, false);
        let observations = observe_forms(&forms, &collected);
        // This is the current analysis result; the Gate A census is a frozen
        // historical artifact and must not be inferred from this live seam.
        let analysis = match super::super::analyze(forms.clone()) {
            Ok(analyzed) => serde_json::json!({
                "status": "accepted",
                "diagnostics": analyzed
                    .diagnostics
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>(),
            }),
            Err(failure) => serde_json::json!({
                "status": "rejected",
                "diagnostics": failure.to_string(),
            }),
        };
        let observations: Vec<_> = observations
            .iter()
            .map(|observation| {
                let (proof, owner, producer_case) = match &observation.proof {
                    SubjectProof::Proven {
                        owner,
                        producer_cases,
                    } => {
                        let owner_name = collected
                            .local_types
                            .owner_name(owner, &forms)
                            .unwrap_or("<missing-owner>");
                        let producer_name = collected
                            .registry
                            .all_constructors_of(owner_name)
                            .into_iter()
                            .find(|constructor| {
                                collected
                                    .registry
                                    .local_case(&constructor.name)
                                    .is_some_and(|case| producer_cases.contains(case))
                            })
                            .map(|constructor| constructor.name.as_str())
                            .unwrap_or("<missing-case>");
                        (
                            "proven".to_owned(),
                            owner_name.to_owned(),
                            producer_name.to_owned(),
                        )
                    }
                    SubjectProof::Unproved(reason) => {
                        (format!("unproved:{reason:?}"), String::new(), String::new())
                    }
                };
                serde_json::json!({
                    "root": observation.root_ordinal,
                    "path": observation.path,
                    "span": {
                        "start_line": observation.span.start.line,
                        "start_column": observation.span.start.column,
                        "end_line": observation.span.end.line,
                        "end_column": observation.span.end.column,
                    },
                    "proof": proof,
                    "owner": owner,
                    "producer_case": producer_case,
                    "missing": observation.missing.iter().map(|case| case.name.as_str()).collect::<Vec<_>>(),
                    "wrong_owner": observation.wrong_owner.as_ref().map(|arm| {
                        serde_json::json!({ "index": arm.index, "name": arm.name })
                    }),
                })
            })
            .collect();
        let mut report = serde_json::json!({
            "id": id,
            "stage": "complete",
            "expanded_forms": parsed_count,
            "classified_forms": forms.len(),
            "analysis": analysis,
            "observations": observations,
        });
        if builtin == Some("region-suite") {
            report["source"] = serde_json::Value::String(source.to_owned());
        }
        report
    }

    fn collected(source: &str) -> (Vec<SurfaceForm>, CollectedAnalysisInputs) {
        let parsed = reader::read(source).expect("source parses");
        let resolved = resolver::resolve(&parsed);
        let forms = classifier::classify(&resolved).expect("source classifies");
        let collected = super::super::collect_analysis_inputs(&forms, false, None, false);
        (forms, collected)
    }

    fn observe(source: &str) -> MatchObservation {
        let (forms, collected) = collected(source);
        let (ordinal, form) = forms
            .iter()
            .enumerate()
            .find(|(_, form)| matches!(form, SurfaceForm::Match { .. }))
            .expect("one match form");
        let scope = ProducerScope::default();
        observe_match(ordinal, Vec::new(), form, &scope, &forms, &collected)
            .expect("surface match observed")
    }

    #[test]
    fn qualified_direct_producer_uses_captured_pattern_linkage() {
        let source = "(type First :constructors (Away (Here :string name)))\n\
                     (bind alias First)\n\
                     (match (First:Here \"hello\")\n\
                       ((alias:Here name) name)\n\
                       (alias:Away \"away\"))";
        let parsed = reader::read(source).expect("source parses");
        let resolved = resolver::resolve(&parsed);
        let forms = classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("source classifies");
        let collected = super::super::collect_analysis_inputs(&forms, true, None, false);
        let (ordinal, form) = forms
            .iter()
            .enumerate()
            .find(|(_, form)| matches!(form, SurfaceForm::Match { .. }))
            .expect("match form");
        let observation = observe_match(
            ordinal,
            Vec::new(),
            form,
            &ProducerScope::default(),
            &forms,
            &collected,
        )
        .expect("match observed");
        assert!(
            matches!(observation.proof, SubjectProof::Proven { .. }),
            "{:?}",
            observation.proof
        );
    }

    #[test]
    fn fresh_local_fielded_constructor_uses_full_declared_owner_family() {
        let observation = observe(
            "(type Shape :constructors ((Filled :number value) Empty))\n\
             (match (Filled 7) ((Filled value) value))",
        );
        let SubjectProof::Proven { .. } = observation.proof else {
            panic!(
                "fresh local fielded constructor must be proved: {:?}",
                observation.proof
            );
        };
        assert_eq!(
            observation
                .missing
                .iter()
                .map(|missing| missing.name.as_str())
                .collect::<Vec<_>>(),
            ["Empty"]
        );
    }

    #[test]
    fn aliases_shadowed_producers_and_tag_collisions_are_unproved() {
        let (forms, inputs) = collected(
            "(type Shape :constructors ((Filled :string tag) Empty))\n\
             (match (Filled \"x\") ((Filled value) value))",
        );
        let form = forms.get(1).expect("match form");
        let scope = ProducerScope::default();
        let observation =
            observe_match(1, vec![1], form, &scope, &forms, &inputs).expect("match observed");
        assert_eq!(
            observation.proof,
            SubjectProof::Unproved(UnprovedReason::UnsafeRepresentation)
        );

        let source = "(type Shape :constructors ((Filled :number value) Empty))\n\
                      (match (Filled 7) ((Filled value) value))";
        let (forms, inputs) = collected(source);
        let mut scope = ProducerScope::default();
        scope.shadow("Filled");
        let observation =
            observe_match(1, vec![1], forms.get(1).unwrap(), &scope, &forms, &inputs).unwrap();
        assert_eq!(
            observation.proof,
            SubjectProof::Unproved(UnprovedReason::ShadowedProducer)
        );

        let (forms, inputs) = collected(
            "(type Shape :constructors ((Filled :number value) Empty))\n\
             (bind before (match (Filled 1) ((Filled value) value) (Empty 0)))\n\
             (bind Filled (fn (amount) (obj :tag \"Foreign\" :amount amount)))",
        );
        let observations = observe_forms(&forms, &inputs);
        assert_eq!(observations.len(), 1, "{observations:#?}");
        assert_eq!(
            observations[0].proof,
            SubjectProof::Unproved(UnprovedReason::ShadowedProducer)
        );

        let (forms, inputs) = collected(
            "(type Shape :constructors ((Filled :number value) Empty))\n\
             (bind Other 1)\n\
             (bind result (match (Filled 1) ((Filled value) value)))",
        );
        let observations = observe_forms(&forms, &inputs);
        assert_eq!(observations.len(), 1, "{observations:#?}");
        assert!(matches!(observations[0].proof, SubjectProof::Proven { .. }));
    }

    #[test]
    fn pattern_rows_do_not_change_the_proved_full_owner_domain() {
        let observation = observe(
            "(type Shape :constructors ((Filled :number value) Empty))\n\
             (type Stoplight :constructors (Red Green))\n\
             (match (Filled 7) (Red 1) (Green 2))",
        );
        assert!(matches!(observation.proof, SubjectProof::Proven { .. }));
        assert!(observation.missing.is_empty());
        assert_eq!(
            observation.wrong_owner,
            Some(WrongOwnerArm {
                index: 0,
                name: "Red".to_string(),
            })
        );
    }

    #[test]
    fn live_proved_match_emits_one_authoritative_wrong_owner_error() {
        let (forms, _) = collected(
            "(type Shape :constructors ((Filled :number value) Empty))\n\
             (type Stoplight :constructors (Red Green))\n\
             (match (Filled 7) (Red 1) (Empty 0))",
        );
        let expected_span = match &forms[2] {
            SurfaceForm::Match { clauses, .. } => clauses[0].span,
            form => panic!("expected top-level match, got {form:?}"),
        };
        let failure = super::super::analyze(forms).expect_err("wrong owner must be rejected");
        let diagnostics = failure.to_string();
        assert_eq!(
            failure
                .diagnostics()
                .iter()
                .filter(|diagnostic| diagnostic.severity == crate::diagnostics::Severity::Error)
                .count(),
            1,
            "{diagnostics}"
        );
        assert_eq!(
            failure.diagnostics()[0].severity,
            crate::diagnostics::Severity::Error
        );
        assert_eq!(failure.diagnostics()[0].span, expected_span);
        assert_eq!(
            diagnostics.matches("belongs to a different type").count(),
            1
        );
        assert!(
            !diagnostics.contains("non-exhaustive match"),
            "{diagnostics}"
        );
    }

    #[test]
    fn live_proved_match_requires_an_unguarded_full_owner_family() {
        let (forms, _) = collected(
            "(type Shape :constructors ((Filled :number value) Empty))\n\
             (bind result (match (Filled 7)\n\
               ((Filled value) :when true value)\n\
               (Empty :when true 0)))",
        );
        let failure = super::super::analyze(forms).expect_err("guarded rows are partial");
        let diagnostics = failure.to_string();
        assert_eq!(diagnostics.matches("non-exhaustive match").count(), 2);
        assert!(
            diagnostics.contains("missing '(Filled _)'"),
            "{diagnostics}"
        );
        assert!(diagnostics.contains("missing 'Empty'"), "{diagnostics}");
    }

    #[test]
    fn later_opaque_effect_discards_provisional_nested_diagnostics() {
        let (forms, inputs) = collected(
            "(type Shape :constructors ((Filled :number value) Empty))\n\
             (bind result (match (Filled 7) ((Filled value) value)))\n\
             (func inspect :args () :returns :any\n\
               :body (eval \"Filled = (value) => ({ tag: 'Foreign', value });\"))",
        );
        let observations = observe_forms(&forms, &inputs);
        assert_eq!(observations.len(), 1, "{observations:#?}");
        assert!(matches!(
            observations[0].proof,
            SubjectProof::Unproved(UnprovedReason::OpaqueEvaluation)
        ));
        assert!(observations[0].pending_diagnostics.is_empty());
        super::super::analyze(forms).expect("invalidated nested proof must emit no new error");
    }

    #[test]
    fn full_owner_query_pads_omitted_payload_and_rejects_zero_field_producers() {
        let tag_only = observe(
            "(type Shape :constructors ((Filled :number value) Empty))\n\
             (match (Filled 7) (Filled 1) (Empty 0))",
        );
        assert!(matches!(tag_only.proof, SubjectProof::Proven { .. }));
        assert!(tag_only.missing.is_empty());

        let singleton = observe(
            "(type Shape :constructors ((Filled :number value) Empty))\n\
             (match (Empty) (Filled 1) (Empty 0))",
        );
        assert_eq!(
            singleton.proof,
            SubjectProof::Unproved(UnprovedReason::ZeroFieldProducer)
        );
    }

    #[test]
    fn verified_own_tag_and_payload_observations_preserve_proof_without_coverage_credit() {
        let observed = observe(
            "(type Shape :constructors ((Filled :number value) Empty))\n\
             (match (Filled 7) ((obj :tag \"Filled\" :value value) value))",
        );
        assert!(matches!(observed.proof, SubjectProof::Proven { .. }));
        assert_eq!(
            observed
                .missing
                .iter()
                .map(|case| case.name.as_str())
                .collect::<Vec<_>>(),
            ["Filled", "Empty"]
        );

        let tag_binding = observe(
            "(type Shape :constructors ((Filled :number value) Empty))\n\
             (match (Filled 7) ((obj :tag tag) tag))",
        );
        assert!(matches!(tag_binding.proof, SubjectProof::Proven { .. }));
        assert_eq!(tag_binding.missing.len(), 2);

        let inherited_or_unknown = observe(
            "(type Shape :constructors ((Filled :number value) Empty))\n\
             (match (Filled 7) ((obj :toString method) method))",
        );
        assert_eq!(
            inherited_or_unknown.proof,
            SubjectProof::Unproved(UnprovedReason::ObservablePattern)
        );

        let setter_like = observe(
            "(type Shape :constructors ((Filled :number __proto__) Empty))\n\
             (match (Filled 7) ((obj :__proto__ value) value))",
        );
        assert_eq!(
            setter_like.proof,
            SubjectProof::Unproved(UnprovedReason::ObservablePattern)
        );

        let constructor_payload = observe(
            "(type Shape :constructors ((Filled :number __proto__) Empty))\n\
             (match (Filled 7) ((Filled value) value))",
        );
        assert_eq!(
            constructor_payload.proof,
            SubjectProof::Unproved(UnprovedReason::ObservablePattern)
        );
    }

    #[test]
    fn visitor_paths_separate_form_call_and_conditional_children() {
        let (forms, inputs) = collected(
            "(type Shape :constructors ((Filled :number value) Empty))\n\
             (bind result (+\n\
               (match (Filled 1) ((Filled value) value))\n\
               (match (Filled 2) ((Filled value) value))))\n\
             (bind called ((match (Filled 3) ((Filled value) (fn (x) x)) (Empty (fn (x) x)))\n\
               (match (Filled 17) ((Filled value) value))))\n\
             (bind nested (match\n\
               (match (Filled 18) ((Filled value) value))\n\
               (_ 0)))\n\
             (bind conditional (if (match (Filled 5) ((Filled value) true) (Empty false))\n\
               (match (Filled 6) ((Filled value) value))\n\
               (match (Filled 7) ((Filled value) value))))\n\
             (bind selected (cond\n\
               ((match (Filled 8) ((Filled value) true) (Empty false))\n\
                (match (Filled 9) ((Filled value) value)))\n\
               (:else (match (Filled 10) ((Filled value) value)))))\n\
             (bind swapped (swap!\n\
               (match (Filled 11) ((Filled value) value))\n\
               (match (Filled 12) ((Filled value) value))\n\
               (match (Filled 13) ((Filled value) value))))\n\
             (bind logical (and\n\
               (match (Filled 14) ((Filled value) true) (Empty false))\n\
               (match (Filled 15) ((Filled value) true) (Empty false))))\n\
             (bind equal (=\n\
               (match (Filled 19) ((Filled value) value))\n\
               (match (Filled 20) ((Filled value) value))))",
        );
        let observations = observe_forms(&forms, &inputs);
        assert_eq!(observations.len(), 19, "{observations:#?}");
        let identities: HashSet<_> = observations
            .iter()
            .map(|observation| (observation.root_ordinal, observation.path.clone()))
            .collect();
        assert_eq!(identities.len(), observations.len(), "{observations:#?}");
    }

    #[test]
    fn visitor_reaches_let_loop_function_and_class_regions() {
        let (forms, inputs) = collected(
            "(type Shape :constructors ((Filled :number value) Empty))\n\
             (bind from-let (let (value (match (Filled 1) ((Filled n) n))) value))\n\
             (while false (match (Filled 2) ((Filled n) n)))\n\
             (for-of item #a(1 2) (match (Filled 3) ((Filled n) n)))\n\
             (func returned :args () :returns :number :body\n\
               (match (Filled 4) ((Filled n) n) (Empty 0)))\n\
             (class Worker ()\n\
               (field value (match (Filled 5) ((Filled n) n)))\n\
               (read () (match (Filled 6) ((Filled n) n))))",
        );
        let observations = observe_forms(&forms, &inputs);
        assert_eq!(observations.len(), 6, "{observations:#?}");
        let identities: HashSet<_> = observations
            .iter()
            .map(|observation| (observation.root_ordinal, observation.path.clone()))
            .collect();
        assert_eq!(identities.len(), observations.len(), "{observations:#?}");
        assert!(
            observations
                .iter()
                .all(|observation| { matches!(observation.proof, SubjectProof::Proven { .. }) })
        );
    }

    #[test]
    fn statement_class_field_match_is_observed_but_has_a_writer_runtime_boundary() {
        let (forms, inputs) = collected(
            "(type Shape :constructors ((Filled :number amount) Empty))\n\
             (class Worker ()\n\
               (field value (match (Filled 16) ((Filled amount) amount) (Empty 0)))\n\
               (read () (match (Filled 17) ((Filled amount) amount) (Empty 0))))",
        );
        let observations = observe_forms(&forms, &inputs);
        assert_eq!(observations.len(), 2, "{observations:#?}");
        assert!(
            observations
                .iter()
                .all(|observation| matches!(observation.proof, SubjectProof::Proven { .. }))
        );
        assert!(
            observations
                .iter()
                .any(|observation| observation.span.start.line == 3)
        );
        assert!(
            observations
                .iter()
                .any(|observation| observation.span.start.line == 4)
        );
    }

    #[test]
    fn class_expression_field_match_remains_a_retained_region() {
        let (forms, inputs) = collected(
            "(type Shape :constructors ((Filled :number amount) Empty))\n\
             (bind Worker (class-expr ()\n\
               (field value (match (Filled 16) ((Filled amount) amount) (Empty 0)))))",
        );
        let observations = observe_forms(&forms, &inputs);
        assert_eq!(observations.len(), 1, "{observations:#?}");
        assert!(matches!(observations[0].proof, SubjectProof::Proven { .. }));
        assert!(observations[0].missing.is_empty());
    }

    #[test]
    fn native_visitor_keeps_sibling_and_nested_occurrences_unique() {
        let (forms, inputs) = collected(
            "(type Shape :constructors ((Filled :number value) Empty))\n\
             (bind result (+\n\
               (match (Filled 1) ((Filled value) value))\n\
               (match (Filled 2) ((Filled value) value))))\n\
             (func inspect :returns :number :body\n\
               (+\n\
                 (match (Filled 3) ((Filled value) value))\n\
                 (match (Filled 4) ((Filled value) value))))",
        );
        let observations = observe_forms(&forms, &inputs);
        assert_eq!(observations.len(), 4, "{observations:#?}");
        let identities: HashSet<_> = observations
            .iter()
            .map(|observation| (observation.root_ordinal, observation.path.clone()))
            .collect();
        assert_eq!(identities.len(), observations.len(), "{observations:#?}");
        assert!(
            observations
                .iter()
                .all(|observation| matches!(observation.proof, SubjectProof::Proven { .. }))
        );
    }

    #[test]
    fn canonical_retained_region_suite_has_only_proven_complete_occurrences() {
        let (forms, inputs) = collected(S25_REGION_SUITE_SOURCE);
        let observations = observe_forms(&forms, &inputs);
        assert_eq!(observations.len(), 17, "{observations:#?}");
        let identities: HashSet<_> = observations
            .iter()
            .map(|observation| (observation.root_ordinal, observation.path.clone()))
            .collect();
        assert_eq!(identities.len(), observations.len(), "{observations:#?}");
        let incomplete: Vec<_> = observations
            .iter()
            .filter(|observation| {
                !matches!(observation.proof, SubjectProof::Proven { .. })
                    || !observation.missing.is_empty()
                    || observation.wrong_owner.is_some()
            })
            .collect();
        assert!(incomplete.is_empty(), "{incomplete:#?}");
    }

    #[test]
    fn visitor_ignores_raw_default_but_visits_contracts_and_opaque_guard_children() {
        let (forms, inputs) = collected(
            "(type Shape :constructors ((Filled :number amount) Empty))\n\
             (func inspect :args ((default :number result\n\
               (match (Filled 7) ((Filled amount) amount) (Empty 0))))\n\
               :returns :number :body result)",
        );
        assert!(observe_forms(&forms, &inputs).is_empty());

        let (forms, inputs) = collected(
            "(type Shape :constructors ((Filled :number value) Empty))\n\
             (func inspect :args () :returns :number\n\
               :pre (match (Filled 1) ((Filled value) true) (Empty false))\n\
               :post (match (Filled 2) ((Filled value) true) (Empty false))\n\
               :body 1)",
        );
        let contracts = observe_forms(&forms, &inputs);
        assert_eq!(contracts.len(), 2, "{contracts:#?}");

        let (forms, inputs) = collected(
            "(type Shape :constructors ((Filled :number value) Empty))\n\
             (match (Filled 7)\n\
               (whole :when (match (Filled 8) ((Filled value) value)) 0)\n\
               ((Filled value) value)\n\
               (Empty 0))",
        );
        let guarded = observe_forms(&forms, &inputs);
        assert_eq!(guarded.len(), 2, "{guarded:#?}");
        assert_eq!(
            guarded
                .iter()
                .filter(|observation| {
                    observation.proof == SubjectProof::Unproved(UnprovedReason::EffectfulGuard)
                })
                .count(),
            1,
            "{guarded:#?}"
        );
        let inner = guarded
            .iter()
            .find(|observation| matches!(observation.proof, SubjectProof::Proven { .. }))
            .expect("nested match in opaque guard remains independently proved");
        assert_eq!(
            inner
                .missing
                .iter()
                .map(|case| case.name.as_str())
                .collect::<Vec<_>>(),
            ["Empty"],
            "{guarded:#?}"
        );
        assert_eq!(
            guarded[0].proof,
            SubjectProof::Unproved(UnprovedReason::EffectfulGuard)
        );
        assert_eq!(
            guarded[1]
                .missing
                .iter()
                .map(|case| case.name.as_str())
                .collect::<Vec<_>>(),
            ["Empty"]
        );
    }

    #[test]
    fn genuine_eval_in_nested_executable_regions_is_a_unit_wide_barrier() {
        let (forms, inputs) = collected(
            "(type Shape :constructors ((Filled :number amount) Empty))\n\
             (bind before (match (Filled 1) ((Filled value) value) (Empty 0)))\n\
             (func inspect :args () :returns :number\n\
               :body (if true (eval \"Filled = (amount) => ({ tag: 'Foreign', amount });\")))\n\
             (bind after (match (Filled 2) ((Filled value) value) (Empty 0)))",
        );
        let observations = observe_forms(&forms, &inputs);
        assert_eq!(observations.len(), 2, "{observations:#?}");
        assert!(observations.iter().all(|observation| {
            observation.proof == SubjectProof::Unproved(UnprovedReason::OpaqueEvaluation)
        }));

        let (forms, inputs) = collected(
            "(type Shape :constructors ((Filled :number amount) Empty))\n\
             (func inspect :args ((default :any ignored\n\
               (eval \"Filled = (amount) => ({ tag: 'Foreign', amount });\")))\n\
               :returns :number :body\n\
               (match (Filled 3) ((Filled value) value) (Empty 0)))",
        );
        let observations = observe_forms(&forms, &inputs);
        assert_eq!(observations.len(), 1, "{observations:#?}");
        assert_eq!(
            observations[0].proof,
            SubjectProof::Unproved(UnprovedReason::OpaqueEvaluation)
        );

        let (forms, inputs) = collected(
            "(type Shape :constructors ((Filled :number amount) Empty))\n\
             (func inspect :args (:any eval) :returns :number\n\
               :body (eval \"Filled = (amount) => ({ tag: 'Foreign', amount });\"))\n\
             (bind safe (match (Filled 4) ((Filled value) value) (Empty 0)))",
        );
        let observations = observe_forms(&forms, &inputs);
        assert!(
            observations
                .iter()
                .any(|observation| { matches!(observation.proof, SubjectProof::Proven { .. }) })
        );
    }

    #[test]
    fn emitted_raw_compound_assignment_invalidates_constructor_proofs() {
        let source = "(type Shape :constructors ((Filled :number amount) Empty))\n\
             (bind result (match (Filled 7) ((Filled amount) amount) (Empty 0)))\n\
             (kernel:function replaceProducer ()\n\
               (&&= Filled (fn (:number amount) (obj :tag \"Foreign\" :amount amount))))\n\
             (replaceProducer)";
        let (forms, inputs) = collected(source);
        let observations = observe_forms(&forms, &inputs);
        assert_eq!(observations.len(), 1, "{observations:#?}");
        assert_eq!(
            observations[0].proof,
            SubjectProof::Unproved(UnprovedReason::MutatedProducer),
            "{source}"
        );

        let default_write = "(type Shape :constructors ((Filled :number amount) Empty))\n\
             (func foreign :args (:number amount) :returns :any\n\
               :body (obj :tag \"Foreign\" :amount amount))\n\
             (func replaceProducer\n\
               :args ((default :any changed\n\
                 (= (object Filled) (object (:Filled foreign)))))\n\
               :returns :number :body 0)\n\
             (replaceProducer)\n\
             (bind result (match (Filled 7) ((Filled amount) amount) (Empty 0)))";
        let (forms, inputs) = collected(default_write);
        let observations = observe_forms(&forms, &inputs);
        assert_eq!(observations.len(), 1, "{observations:#?}");
        assert_eq!(
            observations[0].proof,
            SubjectProof::Unproved(UnprovedReason::MutatedProducer),
            "{default_write}"
        );
    }

    #[test]
    fn later_same_region_bindings_shadow_captured_closures_but_not_defaults_or_escaped_names() {
        let (forms, inputs) = collected(
            "(type Shape :constructors ((Filled :number amount) Empty))\n\
             (func inspect :args () :returns :number :body\n\
               (func deferred :args () :returns :number\n\
                 :body (match (Filled 7) ((Filled amount) amount) (Empty 0)))\n\
               (bind Filled (fn (:number amount) (obj :tag \"Foreign\" :amount amount)))\n\
               (deferred))",
        );
        let observations = observe_forms(&forms, &inputs);
        assert_eq!(observations.len(), 1, "{observations:#?}");
        assert_eq!(
            observations[0].proof,
            SubjectProof::Unproved(UnprovedReason::ShadowedProducer)
        );

        let (forms, inputs) = collected(
            "(type Shape :constructors ((Filled :number amount) Empty))\n\
             (func inspect :args () :returns :number :body\n\
               (func deferred :args () :returns :number\n\
                 :body (match (Filled 7) ((Filled amount) amount) (Empty 0)))\n\
               (func Filled! :args (:number amount) :returns :any\n\
                 :body (obj :tag \"Foreign\" :amount amount))\n\
               (deferred))",
        );
        let observations = observe_forms(&forms, &inputs);
        assert_eq!(observations.len(), 1, "{observations:#?}");
        assert!(matches!(observations[0].proof, SubjectProof::Proven { .. }));

        let (forms, inputs) = collected(
            "(type Shape :constructors ((Filled :number amount) Empty))\n\
             (func inspect :args ((default :any deferred\n\
               (fn () (match (Filled 7) ((Filled amount) amount) (Empty 0)))))\n\
               :returns :number :body\n\
               (bind Filled (fn (:number amount) (obj :tag \"Foreign\" :amount amount)))\n\
               deferred)",
        );
        let observations = observe_forms(&forms, &inputs);
        assert!(observations.is_empty(), "{observations:#?}");
    }

    #[test]
    fn actual_macro_expansion_keeps_zero_span_occurrences_distinct() {
        let source = "(type Shape :constructors ((Filled :number value) Empty))\n\
                      (macro only-filled (target)\n\
                        `(match ,target ((Filled value) value)))\n\
                      (bind first (only-filled (Filled 1)))\n\
                      (bind second (only-filled (Filled 2)))";
        let parsed = reader::read(source).expect("source parses");
        let expanded = crate::expander::expand(parsed, None, None).expect("real macro expansion");
        let resolved = resolver::resolve(&expanded);
        let forms = classifier::classify(&resolved).expect("expanded source classifies");
        let collected = super::super::collect_analysis_inputs(&forms, false, None, false);
        let observations = observe_forms(&forms, &collected);
        assert_eq!(observations.len(), 2, "{observations:#?}");
        assert!(
            observations
                .iter()
                .all(|observation| observation.span.start.line == 0)
        );
        let identities: HashSet<_> = observations
            .iter()
            .map(|observation| (observation.root_ordinal, observation.path.clone()))
            .collect();
        assert_eq!(identities.len(), observations.len());
    }
}
