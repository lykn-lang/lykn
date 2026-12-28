//! Bounded checking for direct local generic ADT construction.
//!
//! This slice intentionally proves only primitive constructor payloads and
//! explicit top-level typed-bind contexts. Runtime owner identity remains in
//! `LocalTypes`; instantiated arguments exist only in this analysis module.

use crate::{
    ast::{
        sexpr::{IntrinsicId, NameRes, SExpr},
        surface::{MatchClause, Pattern, SurfaceForm, TypeAnnotation, TypeReference},
    },
    diagnostics::{Diagnostic, Severity},
    reader::source_loc::Span,
};

use super::{
    CollectedAnalysisInputs, LexicalOwners,
    local_types::{DeclarationId, GenericTypeOwner, LocalTypes, OwnerRef, ResolvedType},
    match_subject::{MatchObservation, SubjectProof, UnprovedReason},
    type_names::BuiltinDtsType,
};

const UNPROVED_GENERIC_FALLBACK: &str =
    "non-exhaustive match: an unproved generic subject requires an unguarded fallback";

mod return_evidence;
pub(super) use return_evidence::return_annotations;

#[derive(Debug, Clone, PartialEq, Eq)]
enum TypeTerm {
    Builtin(BuiltinDtsType),
    Nominal(DeclarationId),
    Parameter {
        owner: DeclarationId,
        slot: usize,
    },
    CallableParameter {
        owner: String,
        slot: usize,
    },
    Function {
        arguments: Vec<TypeTerm>,
        result: Box<TypeTerm>,
    },
    Application {
        owner: DeclarationId,
        arguments: Vec<TypeTerm>,
    },
    /// Inference-only result used until normal branch evidence can be joined.
    PartialApplication {
        owner: DeclarationId,
        arguments: Vec<Option<TypeTerm>>,
    },
}

/// Check generic constructor calls in the native L2 C1 envelope.
pub(super) fn check(
    forms: &[SurfaceForm],
    collected: &CollectedAnalysisInputs,
    observations: &[MatchObservation],
    graph: Option<&crate::type_interfaces::versioned::InterfaceGraph>,
    imported_refs: Option<&std::collections::HashSet<(u32, u32)>>,
    operations: Option<
        &std::collections::BTreeMap<
            crate::type_interfaces::OwnerRef,
            crate::type_interfaces::versioned::CallableRef,
        >,
    >,
    verified_helper_exports: bool,
) -> (Vec<Diagnostic>, FpCalls) {
    let mut checker = Checker {
        verified_helper_exports,
        forms,
        local_types: &collected.local_types,
        lexical_owners: &collected.lexical_owners,
        collected,
        observations,
        diagnostics: Vec::new(),
        facts: std::collections::HashMap::new(),
        unproved_formals: std::collections::HashSet::new(),
        trusted_formals: std::collections::HashSet::new(),
        trusted_formal_names: std::collections::HashSet::new(),
        selected_arm_bindings: std::collections::HashSet::new(),
        stale_selected_arm_bindings: std::collections::HashSet::new(),
        nested_binding_sources: std::collections::HashMap::new(),
        invalidated_nested_paths: std::collections::HashSet::new(),
        runtime_assertion_matches: Vec::new(),
        checking_callable: false,
        checking_stored_host_operands: false,
        checking_stored_uses_only: false,
        signatures: std::collections::HashMap::new(),
        generic_functions: std::collections::HashMap::new(),
        function_slots: std::collections::HashMap::new(),
        current_generic: None,
        inferring_callable_argument: false,
        proving_returned_closure: false,
        expected_origin: None,
        callback_result_origin: None,
        primitive_signatures: std::collections::HashMap::new(),
        unvalidated_call_targets: std::collections::HashSet::new(),
        unvalidated_call_slots: std::collections::HashSet::new(),
        contradictory_call_slots: std::collections::HashSet::new(),
        contradictory_formals: std::collections::HashSet::new(),
        captured_payload_names: captured_payload_names(forms),
        guarded_number_payload: None,
        imported_refs,
        imported_names: std::collections::HashSet::new(),
        helper_results: std::collections::HashSet::new(),
        finite_number_bindings: std::collections::HashSet::new(),
        fp_owners: std::collections::HashMap::new(),
        fp_calls: FpCalls::new(),
    };
    if let Some(graph) = graph {
        checker.install_imported_callables(graph);
    }
    checker.collect_callable_signatures();
    checker.collect_fp_owners();
    if let (Some(graph), Some(operations)) = (graph, operations) {
        checker.install_imported_operations(graph, operations);
    }
    checker.collect_unvalidated_ordinary_call_targets();
    let mut callable_environments = std::collections::HashMap::new();
    for form in forms {
        if let SurfaceForm::Func {
            name,
            clauses,
            span,
            ..
        } = form
            && clauses
                .iter()
                .any(|clause| clause.body.iter().any(contains_intrinsic))
        {
            if clauses.len() != 1 || !clauses[0].args.iter().all(|shape| matches!(shape,
                crate::ast::surface::ParamShape::Simple(p) if !p.is_rest && p.default_value.is_none()))
                || forms.iter().filter(|form| matches!(form,
                SurfaceForm::Func { name: other, .. } | SurfaceForm::GenericFunc { name: other, .. }
                if other == name)).count() != 1
            {
                checker.diagnostics.push(diagnostic(
                    "composition in a named body requires one unique fixed clause".into(), *span, None));
                continue;
            }
            // A body can use only callable contracts established before its
            // definition. Later bindings cannot supply its evidence.
            let stable = checker
                .facts
                .iter()
                .filter(|(name, term)| {
                    matches!(term, TypeTerm::Function { .. })
                        && !checker.unproved_formals.contains(*name)
                })
                .map(|(name, term)| (name.clone(), term.clone()))
                .collect();
            callable_environments.insert(name.clone(), stable);
        }
        match form {
            SurfaceForm::Bind {
                name,
                type_ann,
                value,
                ..
            } => {
                checker.check_initializer(name, value, type_ann.as_ref());
            }
            SurfaceForm::BindGroup { bindings, .. } => {
                for binding in bindings {
                    if is_intrinsic(binding.value.name_res()) {
                        checker.diagnostics.push(diagnostic(
                            "intrinsic aliases require a single direct bind".into(),
                            binding.value.span(),
                            None,
                        ));
                    }
                    checker.check_initializer(
                        &binding.name,
                        &binding.value,
                        binding.type_ann.as_ref(),
                    );
                }
            }
            SurfaceForm::Let { bindings, body, .. } => {
                let _ = checker.infer_let(bindings, body, None);
            }
            SurfaceForm::Express { target, .. } => {
                checker.check_expr(target, None);
                checker.facts.clear();
            }
            SurfaceForm::Cell { value, .. } => {
                checker.check_expr(value, None);
                checker.facts.clear();
            }
            SurfaceForm::Obj { pairs, .. } => {
                for (_, value) in pairs {
                    checker.check_expr(value, None);
                }
                checker.facts.clear();
            }
            SurfaceForm::FunctionCall { head, args, span } => {
                let mut values = Vec::with_capacity(args.len() + 1);
                values.push(head.clone());
                values.extend(args.iter().cloned());
                let expression = SExpr::List {
                    origin: None,
                    values,
                    span: *span,
                };
                checker.check_fp_uses(&expression);
                checker.checking_stored_host_operands = true;
                checker.check_direct_call(head, args, *span);
                checker.checking_stored_host_operands = false;
                checker.clear_invalidated_facts_after(&expression);
            }
            SurfaceForm::KernelPassthrough { raw, .. } => {
                let is_import = raw
                    .as_list()
                    .and_then(|p| p.first())
                    .and_then(SExpr::as_form_head)
                    == Some("import");
                // Import labels and aliases are module syntax.
                if !is_import {
                    checker.check_fp_uses(raw);
                }
                checker.check_stored_function_uses(Some(raw));
                if checker.has_opaque_call(raw) {
                    checker.clear_invalidated_facts_after(raw);
                }
            }
            SurfaceForm::Do { body, span } => {
                let mut values = vec![SExpr::atom("do", *span)];
                values.extend(body.iter().cloned());
                let expression = SExpr::List {
                    origin: None,
                    values,
                    span: *span,
                };
                checker.check_fp_uses(&expression);
                checker.check_stored_function_uses(Some(&expression));
                if checker.has_opaque_call(&expression) {
                    checker.clear_invalidated_facts_after(&expression);
                }
            }
            SurfaceForm::And { args, span } | SurfaceForm::Or { args, span } => {
                let head = if matches!(form, SurfaceForm::And { .. }) {
                    "and"
                } else {
                    "or"
                };
                let mut values = vec![SExpr::atom(head, *span)];
                values.extend(args.iter().cloned());
                let expression = SExpr::List {
                    origin: None,
                    values,
                    span: *span,
                };
                checker.check_stored_function_uses(Some(&expression));
                if checker.has_opaque_call(&expression) {
                    checker.clear_invalidated_facts_after(&expression);
                }
            }
            SurfaceForm::Match {
                target,
                clauses,
                span,
            } => {
                checker.infer_match(target, clauses, *span, None);
                checker.clear_invalidated_facts();
            }
            SurfaceForm::ThreadFirst { initial, steps, .. }
            | SurfaceForm::ThreadLast { initial, steps, .. } => {
                let first = matches!(form, SurfaceForm::ThreadFirst { .. });
                let expression = crate::ast::surface::thread_application(initial, steps, first);
                checker.check_expr(&expression, None);
                if checker.has_opaque_call(&expression) {
                    checker.clear_invalidated_facts_after(&expression);
                }
            }
            SurfaceForm::Type { .. }
            | SurfaceForm::Func { .. }
            | SurfaceForm::GenericFunc { .. } => {
                // Declaring a function does not execute its body.
            }
            _ => {
                // Callable and nested control-flow boundaries are handled by
                // later L2 checkpoints. Keep their own source intact here.
                checker.facts.clear();
            }
        }
    }
    checker.check_callable_bodies(&callable_environments);
    checker.check_stored_function_uses(None);
    (checker.diagnostics, checker.fp_calls)
}

pub(super) type FpCalls = std::collections::HashMap<IntrinsicId, Option<String>>;

fn is_intrinsic(res: NameRes) -> bool {
    matches!(
        res,
        NameRes::IntrinsicBind | NameRes::IntrinsicKleisli | NameRes::IntrinsicForward
    )
}

fn contains_intrinsic(expr: &SExpr) -> bool {
    is_intrinsic(expr.name_res())
        || match expr {
            SExpr::List { values, .. } => values.iter().any(contains_intrinsic),
            SExpr::Cons { car, cdr, .. } => contains_intrinsic(car) || contains_intrinsic(cdr),
            _ => false,
        }
}

fn proved_fp_term(term: &TypeTerm) -> bool {
    match term {
        TypeTerm::Builtin(BuiltinDtsType::Any | BuiltinDtsType::Function)
        | TypeTerm::PartialApplication { .. }
        | TypeTerm::Parameter { .. } => false,
        TypeTerm::Application { arguments, .. } => arguments.iter().all(proved_fp_term),
        TypeTerm::Function { arguments, result } => {
            arguments.iter().all(proved_fp_term) && proved_fp_term(result)
        }
        _ => true,
    }
}

struct Checker<'a> {
    verified_helper_exports: bool,
    fp_owners: std::collections::HashMap<DeclarationId, (String, usize)>,
    fp_calls: FpCalls,
    /// Bindings descended from a helper call, including unproved shadowed
    /// calls and invalidated results. Membership alone never supplies a type.
    helper_results: std::collections::HashSet<String>,
    finite_number_bindings: std::collections::HashSet<String>,
    imported_refs: Option<&'a std::collections::HashSet<(u32, u32)>>,
    imported_names: std::collections::HashSet<String>,
    forms: &'a [SurfaceForm],
    local_types: &'a LocalTypes,
    lexical_owners: &'a LexicalOwners,
    collected: &'a CollectedAnalysisInputs,
    observations: &'a [MatchObservation],
    diagnostics: Vec<Diagnostic>,
    facts: std::collections::HashMap<String, TypeTerm>,
    unproved_formals: std::collections::HashSet<String>,
    trusted_formals: std::collections::HashSet<(String, usize)>,
    trusted_formal_names: std::collections::HashSet<String>,
    selected_arm_bindings: std::collections::HashSet<String>,
    stale_selected_arm_bindings: std::collections::HashSet<String>,
    nested_binding_sources: std::collections::HashMap<String, (String, Vec<usize>)>,
    invalidated_nested_paths: std::collections::HashSet<(String, Vec<usize>)>,
    runtime_assertion_matches: Vec<Span>,
    checking_callable: bool,
    checking_stored_host_operands: bool,
    checking_stored_uses_only: bool,
    signatures: std::collections::HashMap<String, CallableSignature>,
    generic_functions: std::collections::HashMap<String, Vec<String>>,
    function_slots: std::collections::HashMap<String, TypeTerm>,
    current_generic: Option<String>,
    inferring_callable_argument: bool,
    proving_returned_closure: bool,
    expected_origin: Option<Span>,
    callback_result_origin: Option<CallbackResultOrigin>,
    primitive_signatures: std::collections::HashMap<String, Vec<TypeTerm>>,
    unvalidated_call_targets: std::collections::HashSet<String>,
    unvalidated_call_slots: std::collections::HashSet<(String, usize)>,
    contradictory_call_slots: std::collections::HashSet<(String, usize)>,
    contradictory_formals: std::collections::HashSet<String>,
    captured_payload_names: std::collections::HashSet<String>,
    guarded_number_payload: Option<String>,
}

#[derive(Clone)]
struct CallableSignature {
    arguments: Vec<Option<TypeTerm>>,
    returns: Option<TypeTerm>,
}

#[derive(Clone)]
struct CallbackResultOrigin {
    argument: usize,
    spans: Vec<Span>,
    slots: Vec<(String, TypeTerm, String, Span)>,
}

#[derive(Clone)]
struct FlowFacts {
    facts: std::collections::HashMap<String, TypeTerm>,
    function_slots: std::collections::HashMap<String, TypeTerm>,
    helper_results: std::collections::HashSet<String>,
    finite_number_bindings: std::collections::HashSet<String>,
    unproved: std::collections::HashSet<String>,
    trusted: std::collections::HashSet<String>,
    selected: std::collections::HashSet<String>,
    stale: std::collections::HashSet<String>,
    sources: std::collections::HashMap<String, (String, Vec<usize>)>,
    invalidations: std::collections::HashSet<(String, Vec<usize>)>,
}

impl FlowFacts {
    fn intersect(&mut self, other: &Self) {
        self.facts
            .retain(|name, term| other.facts.get(name) == Some(term));
        self.function_slots
            .retain(|name, term| other.function_slots.get(name) == Some(term));
        self.finite_number_bindings
            .retain(|name| other.finite_number_bindings.contains(name));
        self.unproved.extend(other.unproved.iter().cloned());
        self.helper_results
            .extend(other.helper_results.iter().cloned());
        self.trusted.retain(|name| other.trusted.contains(name));
        self.selected.retain(|name| other.selected.contains(name));
        self.stale.extend(other.stale.iter().cloned());
        self.sources
            .retain(|name, source| other.sources.get(name) == Some(source));
        self.invalidations
            .extend(other.invalidations.iter().cloned());
    }
}

fn captured_payload_names(forms: &[SurfaceForm]) -> std::collections::HashSet<String> {
    let mut definitions = std::collections::HashMap::<String, usize>::new();
    let mut captures = std::collections::HashSet::new();
    for form in forms {
        match form {
            SurfaceForm::Bind {
                name,
                type_ann,
                value,
                ..
            } => {
                if let Some(name) = binding_definition_name(name) {
                    *definitions.entry(name.to_owned()).or_default() += 1;
                    if type_ann.is_none() && is_simple_property_read(value) {
                        captures.insert(name.to_owned());
                    }
                }
            }
            SurfaceForm::BindGroup { bindings, .. } | SurfaceForm::Let { bindings, .. } => {
                for binding in bindings {
                    if let Some(name) = binding_definition_name(&binding.name) {
                        *definitions.entry(name.to_owned()).or_default() += 1;
                    }
                }
            }
            SurfaceForm::Func { name, .. } => {
                *definitions.entry(name.clone()).or_default() += 1;
            }
            _ => {}
        }
    }

    captures
        .into_iter()
        .filter_map(|name| (definitions.get(&name) == Some(&1)).then_some(name))
        .collect()
}

fn binding_definition_name(expression: &SExpr) -> Option<&str> {
    expression
        .as_atom()
        .filter(|_| expression.name_res() == NameRes::BindingDef)
}

fn is_simple_property_read(expression: &SExpr) -> bool {
    if let Some(name) = expression.as_atom() {
        let mut parts = name.split(':');
        return parts.next().is_some_and(is_source_identifier)
            && parts.next().is_some_and(is_source_identifier)
            && parts.next().is_none();
    }
    let Some(values) = expression.as_list() else {
        return false;
    };
    values.len() == 3
        && values.first().and_then(SExpr::as_form_head) == Some("get")
        && values[1].as_atom().is_some()
        && values[1].name_res() == NameRes::BindingRef
        && matches!(values[2], SExpr::String { .. } | SExpr::Keyword { .. })
}

fn is_source_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    chars
        .next()
        .is_some_and(|first| first == '_' || first.is_ascii_alphabetic())
        && chars.all(|character| {
            character == '_' || character == '-' || character.is_ascii_alphanumeric()
        })
}

fn collect_deferred_calls(
    expression: &SExpr,
    signatures: &std::collections::HashMap<String, CallableSignature>,
    targets: &mut std::collections::HashSet<String>,
    slots: &mut std::collections::HashSet<(String, usize)>,
    contradictions: &mut std::collections::HashSet<(String, usize)>,
    deferred: bool,
    forwarded: Option<&std::collections::HashMap<String, TypeTerm>>,
) {
    match expression {
        SExpr::List { values, .. } => {
            if values
                .first()
                .and_then(SExpr::as_form_head)
                .is_some_and(|head| head == "quote")
            {
                return;
            }
            let deferred = deferred
                || values
                    .first()
                    .and_then(SExpr::as_form_head)
                    .is_some_and(|head| {
                        matches!(
                            head,
                            "fn" | "genfn"
                                | "lambda"
                                | "function"
                                | "function*"
                                | "=>"
                                | "kernel:function"
                                | "kernel:function*"
                                | "kernel:=>"
                                | "kernel:lambda"
                        )
                    });
            if deferred
                && let Some(name) = values
                    .first()
                    .filter(|head| head.name_res() == NameRes::BindingRef)
                    .and_then(SExpr::as_atom)
                    .filter(|name| signatures.contains_key(*name))
                    .filter(|name| !forwarded.is_some_and(|facts| facts.contains_key(*name)))
            {
                targets.insert(name.to_owned());
                for (index, expected) in signatures[name].arguments.iter().enumerate() {
                    // A literal scalar can establish this slot independently
                    // of opaque arguments in the same deferred call.
                    let literal = match values.get(index + 1) {
                        Some(SExpr::String { .. }) => Some(BuiltinDtsType::String),
                        Some(SExpr::Number { .. }) => Some(BuiltinDtsType::Number),
                        Some(SExpr::Bool { .. }) => Some(BuiltinDtsType::Boolean),
                        _ => None,
                    };
                    let spread_before = values
                        .iter()
                        .skip(1)
                        .take(index + 1)
                        .any(|arg| arg.as_atom().is_some_and(|name| name.starts_with("...")));
                    let written_formal = values.get(index + 1).and_then(|argument| {
                        (argument.name_res() == NameRes::BindingRef)
                            .then(|| argument.as_atom())
                            .flatten()
                            .and_then(|name| forwarded.and_then(|facts| facts.get(name)))
                    });
                    if written_formal.is_some_and(|actual| {
                        expected.as_ref().is_some_and(|expected| {
                            is_stable_scalar(expected) && actual != expected
                        })
                    }) {
                        contradictions.insert((name.to_owned(), index));
                    }
                    if values.len() != signatures[name].arguments.len() + 1
                        || spread_before
                        || !(written_formal.is_some_and(|actual| Some(actual) == expected.as_ref())
                            || literal.is_some_and(|literal| {
                                expected.as_ref() == Some(&TypeTerm::Builtin(literal))
                            }))
                    {
                        slots.insert((name.to_owned(), index));
                    }
                }
            }
            for child in values {
                collect_deferred_calls(
                    child,
                    signatures,
                    targets,
                    slots,
                    contradictions,
                    deferred,
                    None,
                );
            }
        }
        SExpr::Cons { car, cdr, .. } => {
            collect_deferred_calls(
                car,
                signatures,
                targets,
                slots,
                contradictions,
                deferred,
                None,
            );
            collect_deferred_calls(
                cdr,
                signatures,
                targets,
                slots,
                contradictions,
                deferred,
                None,
            );
        }
        _ => {}
    }
}

fn fixed_scalar_forwarding_facts(
    clause: &crate::ast::surface::FuncClause,
    expression: &SExpr,
) -> Option<std::collections::HashMap<String, TypeTerm>> {
    let mut facts = std::collections::HashMap::new();
    let mut names = std::collections::HashSet::new();
    for shape in &clause.args {
        let crate::ast::surface::ParamShape::Simple(parameter) = shape else {
            return None;
        };
        if parameter.is_rest || parameter.default_value.is_some() || !names.insert(&parameter.name)
        {
            return None;
        }
        if parameter.type_ann.application.is_none()
            && let Some(term) =
                BuiltinDtsType::parse(&parameter.type_ann.name).map(TypeTerm::Builtin)
            && is_stable_scalar(&term)
        {
            facts.insert(parameter.name.clone(), term);
        }
    }
    if expression
        .as_list()
        .and_then(|parts| parts.first())
        .and_then(SExpr::as_atom)
        .is_some_and(|head| names.contains(&head.to_owned()))
    {
        return None;
    }
    Some(facts)
}

fn collect_surface_deferred_calls(
    form: &SurfaceForm,
    signatures: &std::collections::HashMap<String, CallableSignature>,
    targets: &mut std::collections::HashSet<String>,
    slots: &mut std::collections::HashSet<(String, usize)>,
    contradictions: &mut std::collections::HashSet<(String, usize)>,
) {
    let mut scan = |expression: &SExpr, deferred| {
        collect_deferred_calls(
            expression,
            signatures,
            targets,
            slots,
            contradictions,
            deferred,
            None,
        );
    };
    match form {
        SurfaceForm::Bind { value, .. } => scan(value, false),
        SurfaceForm::BindGroup { bindings, .. } => {
            for binding in bindings {
                scan(&binding.value, false);
            }
        }
        SurfaceForm::Let { bindings, body, .. } => {
            for binding in bindings {
                scan(&binding.value, false);
            }
            for expression in body {
                scan(expression, false);
            }
        }
        SurfaceForm::Func { name, clauses, .. } => {
            let deferred = !signatures.contains_key(name);
            if let [clause] = clauses.as_slice()
                && let [expression] = clause.body.as_slice()
                && clause.pre.is_none()
                && clause.post.is_none()
                && let Some(facts) = fixed_scalar_forwarding_facts(clause, expression)
            {
                collect_deferred_calls(
                    expression,
                    signatures,
                    targets,
                    slots,
                    contradictions,
                    deferred,
                    Some(&facts),
                );
                return;
            }
            for expression in clauses.iter().flat_map(|clause| &clause.body) {
                scan(expression, deferred);
            }
        }
        SurfaceForm::Genfunc { clauses, .. } => {
            for expression in clauses.iter().flat_map(|clause| &clause.body) {
                scan(expression, true);
            }
        }
        SurfaceForm::Fn { body, .. }
        | SurfaceForm::Genfn { body, .. }
        | SurfaceForm::Lambda { body, .. } => {
            for expression in body {
                scan(expression, true);
            }
        }
        SurfaceForm::Match {
            target, clauses, ..
        } => {
            scan(target, false);
            for clause in clauses {
                if let Some(guard) = &clause.guard {
                    scan(guard, false);
                }
                for expression in &clause.body {
                    scan(expression, false);
                }
            }
        }
        SurfaceForm::Cond { clauses, .. } => {
            for clause in clauses {
                if let Some(test) = &clause.test {
                    scan(test, false);
                }
                scan(&clause.result, false);
            }
        }
        SurfaceForm::Obj { pairs, .. } => {
            for (_, value) in pairs {
                scan(value, false);
            }
        }
        SurfaceForm::Cell { value, .. } | SurfaceForm::Express { target: value, .. } => {
            scan(value, false)
        }
        SurfaceForm::Swap {
            target,
            func,
            extra_args,
            ..
        } => {
            scan(target, false);
            scan(func, false);
            for argument in extra_args {
                scan(argument, false);
            }
        }
        SurfaceForm::MultiSet { clauses, .. } => {
            for (target, value) in clauses {
                scan(target, false);
                scan(value, false);
            }
        }
        SurfaceForm::MultiSwap { clauses, .. } => {
            for (target, func, arguments) in clauses {
                scan(target, false);
                scan(func, false);
                for argument in arguments {
                    scan(argument, false);
                }
            }
        }
        SurfaceForm::Reset { target, value, .. } | SurfaceForm::Set { target, value, .. } => {
            scan(target, false);
            scan(value, false);
        }
        SurfaceForm::SetSymbol {
            obj, key, value, ..
        } => {
            scan(obj, false);
            scan(key, false);
            scan(value, false);
        }
        SurfaceForm::ThreadFirst { initial, steps, .. }
        | SurfaceForm::ThreadLast { initial, steps, .. }
        | SurfaceForm::SomeThreadFirst { initial, steps, .. }
        | SurfaceForm::SomeThreadLast { initial, steps, .. } => {
            scan(initial, false);
            for step in steps {
                match step {
                    crate::ast::surface::ThreadingStep::Bare(expression) => scan(expression, false),
                    crate::ast::surface::ThreadingStep::Call(arguments) => {
                        for argument in arguments {
                            scan(argument, false);
                        }
                    }
                }
            }
        }
        SurfaceForm::IfLet {
            expr,
            then_body,
            else_body,
            ..
        } => {
            scan(expr, false);
            scan(then_body, false);
            if let Some(else_body) = else_body {
                scan(else_body, false);
            }
        }
        SurfaceForm::WhenLet { expr, body, .. } => {
            scan(expr, false);
            for expression in body {
                scan(expression, false);
            }
        }
        SurfaceForm::Class {
            superclass,
            members,
            ..
        }
        | SurfaceForm::ClassExpr {
            superclass,
            members,
            ..
        } => {
            scan(superclass, false);
            for member in members {
                match member {
                    crate::ast::surface::ClassMemberForm::Method { body, .. } => {
                        for expression in body {
                            scan(expression, true);
                        }
                    }
                    crate::ast::surface::ClassMemberForm::Field { init, .. } => {
                        if let Some(expression) = init {
                            scan(expression, false);
                        }
                    }
                    crate::ast::surface::ClassMemberForm::Raw(expression) => {
                        scan(expression, false)
                    }
                }
            }
        }
        SurfaceForm::FunctionCall { head, args, .. } => {
            scan(head, false);
            for argument in args {
                scan(argument, false);
            }
        }
        SurfaceForm::Do { body, .. } => {
            for expression in body {
                scan(expression, false);
            }
        }
        SurfaceForm::KernelPassthrough { raw, .. } => scan(raw, false),
        SurfaceForm::Async { inner, .. } => {
            collect_surface_deferred_calls(inner, signatures, targets, slots, contradictions)
        }
        SurfaceForm::Export {
            inner, extra_args, ..
        } => {
            for argument in extra_args {
                scan(argument, false);
            }
            collect_surface_deferred_calls(inner, signatures, targets, slots, contradictions);
        }
        SurfaceForm::Conj { arr, value, .. } => {
            scan(arr, false);
            scan(value, false);
        }
        SurfaceForm::Assoc { obj, pairs, .. } => {
            scan(obj, false);
            for (_, value) in pairs {
                scan(value, false);
            }
        }
        SurfaceForm::Eq { args, .. }
        | SurfaceForm::And { args, .. }
        | SurfaceForm::Or { args, .. } => {
            for argument in args {
                scan(argument, false);
            }
        }
        SurfaceForm::NotEq { left, right, .. } => {
            scan(left, false);
            scan(right, false);
        }
        SurfaceForm::Not { operand, .. } => scan(operand, false),
        _ => {}
    }
}

impl Checker<'_> {
    /// Only the rebuilt source route supplies operations. A matching public
    /// signature alone cannot establish the owner/implementation relation.
    fn install_imported_operations(
        &mut self,
        graph: &crate::type_interfaces::versioned::InterfaceGraph,
        operations: &std::collections::BTreeMap<
            crate::type_interfaces::OwnerRef,
            crate::type_interfaces::versioned::CallableRef,
        >,
    ) {
        use crate::type_interfaces::versioned::BoundaryExport;
        let forms = self
            .forms
            .iter()
            .filter_map(|form| match form {
                SurfaceForm::KernelPassthrough { raw, .. }
                    if raw
                        .as_list()
                        .and_then(|p| p.first())
                        .and_then(SExpr::as_form_head)
                        == Some("import") =>
                {
                    Some(raw.clone())
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        let Ok(imports) = super::resolved_consumers::imports(&forms) else {
            return;
        };
        let mut owners = Vec::new();
        let mut callables = Vec::new();
        for (specifier, bindings) in imports {
            for (original, local) in bindings {
                match graph.resolve_export(&specifier, &original) {
                    Ok(BoundaryExport::Owner(export)) => owners.push(export.owner_ref.clone()),
                    Ok(BoundaryExport::Callable(export)) => {
                        callables.push((export.callable_ref.clone(), local))
                    }
                    _ => {}
                }
            }
        }
        for owner in owners {
            let Some(reference) = operations.get(&owner) else {
                continue;
            };
            let Some((_, name)) = callables.iter().find(|(r, _)| r == reference) else {
                continue;
            };
            let Some(local_owner) = self.local_types.graph_owner(&owner) else {
                continue;
            };
            let Some(signature) = self.signatures.get(name) else {
                continue;
            };
            let Some(Some(TypeTerm::Application {
                arguments: input, ..
            })) = signature.arguments.first()
            else {
                continue;
            };
            let Some(TypeTerm::Application {
                arguments: output, ..
            }) = &signature.returns
            else {
                continue;
            };
            let changed = input
                .iter()
                .zip(output)
                .enumerate()
                .filter(|(_, (a, b))| a != b)
                .map(|(i, _)| i)
                .collect::<Vec<_>>();
            if let [slot] = changed.as_slice() {
                self.fp_owners
                    .insert(local_owner.declaration, (name.clone(), *slot));
            }
        }
    }
    fn check_fp_uses(&mut self, expression: &SExpr) {
        if matches!(
            expression.name_res(),
            NameRes::IntrinsicBind | NameRes::IntrinsicKleisli | NameRes::IntrinsicForward
        ) {
            self.diagnostics.push(diagnostic(
                "intrinsic operator may only be called or bound as an immutable alias".into(),
                expression.span(),
                None,
            ));
            return;
        }
        let Some(parts) = expression.as_syntax_list() else {
            return;
        };
        if parts.first().and_then(SExpr::as_form_head) == Some("bind")
            && matches!(parts, [_, name, value] if name.as_atom().is_some() && matches!(value.name_res(), NameRes::IntrinsicBind | NameRes::IntrinsicKleisli | NameRes::IntrinsicForward))
        {
            return;
        }
        if let Some(head) = parts.first()
            && matches!(
                head.name_res(),
                NameRes::IntrinsicBind | NameRes::IntrinsicKleisli | NameRes::IntrinsicForward
            )
        {
            if head
                .intrinsic_id()
                .is_none_or(|id| !self.fp_calls.contains_key(&id))
            {
                self.infer_fp_call(head, &parts[1..], None);
            }
            return;
        }
        for part in parts {
            self.check_fp_uses(part);
        }
    }

    fn collect_fp_owners(&mut self) {
        let mut imports = std::collections::HashSet::new();
        for form in self.forms {
            if let SurfaceForm::KernelPassthrough { raw, .. } = form
                && crate::fp::reserved_import(raw)
                && let Some(bindings) = crate::fp::import_bindings(raw)
            {
                for (_, local) in bindings {
                    let key = crate::codegen::names::emitted_identifier_key(&local);
                    if !imports.insert(key) {
                        self.diagnostics.push(diagnostic(
                            "duplicate intrinsic local binding".into(),
                            raw.span(),
                            None,
                        ));
                    }
                }
            }
        }
        for (ordinal, form) in self.forms.iter().enumerate() {
            let SurfaceForm::Type { implements, .. } = form else {
                continue;
            };
            let Some((name, reference)) = implements.first() else {
                continue;
            };
            let valid = self.local_types.owner_at(ordinal).and_then(|owner| {
                let signature = self.signatures.get(name)?;
                let parameters = self.generic_functions.get(name)?;
                if !self.forms.iter().any(|form| {
                    matches!(form,
                    SurfaceForm::GenericFunc { name: target, .. } if target == name)
                }) || parameters.len() < 2
                {
                    return None;
                }
                let key = crate::codegen::names::emitted_identifier_key(name);
                let conflicts = self.forms.iter().any(|form| match form {
                    SurfaceForm::KernelPassthrough { raw, .. } => {
                        crate::binding::bindings_introduced(raw).iter().any(|site| {
                            crate::codegen::names::emitted_identifier_key(&site.name) == key
                        })
                    }
                    SurfaceForm::Func { name: other, .. }
                    | SurfaceForm::GenericFunc { name: other, .. } => {
                        other != name && crate::codegen::names::emitted_identifier_key(other) == key
                    }
                    SurfaceForm::Bind { name: other, .. } => other.as_atom().is_some_and(|other| {
                        crate::codegen::names::emitted_identifier_key(other) == key
                    }),
                    SurfaceForm::BindGroup { bindings, .. } => bindings.iter().any(|binding| {
                        binding.name.as_atom().is_some_and(|other| {
                            crate::codegen::names::emitted_identifier_key(other) == key
                        })
                    }),
                    _ => false,
                });
                if conflicts {
                    return None;
                }
                let [
                    Some(TypeTerm::Application {
                        owner: input_owner,
                        arguments: input,
                    }),
                    Some(TypeTerm::Function {
                        arguments: callback,
                        result: callback_result,
                    }),
                ] = signature.arguments.as_slice()
                else {
                    return None;
                };
                let Some(TypeTerm::Application {
                    owner: output_owner,
                    arguments: output,
                }) = signature.returns.as_ref()
                else {
                    return None;
                };
                if input_owner != &owner.declaration
                    || output_owner != input_owner
                    || input.is_empty()
                    || input.len() != output.len()
                    || parameters.len() != input.len() + 1
                    || callback.len() != 1
                    || signature.returns.as_ref() != Some(callback_result.as_ref())
                {
                    return None;
                }
                let mut seen = Vec::new();
                for term in input {
                    let TypeTerm::CallableParameter {
                        owner: binder,
                        slot,
                    } = term
                    else {
                        return None;
                    };
                    if binder != name || seen.contains(slot) {
                        return None;
                    }
                    seen.push(*slot);
                }
                let changed = input
                    .iter()
                    .zip(output)
                    .enumerate()
                    .filter(|(_, (a, b))| a != b)
                    .collect::<Vec<_>>();
                let [(slot, (old, fresh))] = changed.as_slice() else {
                    return None;
                };
                let TypeTerm::CallableParameter {
                    owner: binder,
                    slot: fresh_slot,
                } = fresh
                else {
                    return None;
                };
                if binder != name || seen.contains(fresh_slot) || callback[0] != **old {
                    return None;
                }
                Some((owner.declaration, *slot))
            });
            if let Some((owner, slot)) = valid {
                self.fp_owners.insert(owner, (name.clone(), slot));
            } else {
                self.diagnostics.push(diagnostic(
                    format!(">>= implementation `{name}` requires a unique checked local generic function with one changing owner slot"),
                    reference.span(), None,
                ));
            }
        }
    }

    /// Install signatures only on the freshly rebuilt resolved route.
    fn install_imported_callables(
        &mut self,
        graph: &crate::type_interfaces::versioned::InterfaceGraph,
    ) {
        use crate::type_interfaces::versioned::{BoundaryExport, CallableRef, Scope, Type};
        fn convert(
            ty: &Type,
            callable: &CallableRef,
            locals: &LocalTypes,
            name: &str,
        ) -> Option<TypeTerm> {
            Some(match ty {
                Type::Builtin(name) => TypeTerm::Builtin(BuiltinDtsType::parse(name)?),
                Type::Param(key) if key.scope == Scope::Callable(callable.clone()) => {
                    TypeTerm::CallableParameter {
                        owner: name.into(),
                        slot: key.id as usize,
                    }
                }
                Type::Owner(owner, args) => {
                    let declaration = locals.graph_owner(owner)?.declaration;
                    if args.is_empty() {
                        TypeTerm::Nominal(declaration)
                    } else {
                        TypeTerm::Application {
                            owner: declaration,
                            arguments: args
                                .iter()
                                .map(|arg| convert(arg, callable, locals, name))
                                .collect::<Option<Vec<_>>>()?,
                        }
                    }
                }
                Type::Function(args, result) => TypeTerm::Function {
                    arguments: args
                        .iter()
                        .map(|arg| convert(arg, callable, locals, name))
                        .collect::<Option<Vec<_>>>()?,
                    result: Box::new(convert(result, callable, locals, name)?),
                },
                _ => return None,
            })
        }
        if self.imported_refs.is_none() {
            return;
        }
        let raw = self
            .forms
            .iter()
            .filter_map(|form| match form {
                SurfaceForm::KernelPassthrough { raw, .. }
                    if raw
                        .as_list()
                        .and_then(|p| p.first())
                        .and_then(SExpr::as_form_head)
                        == Some("import") =>
                {
                    Some(raw.clone())
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        let Ok(imports) = super::resolved_consumers::imports(&raw) else {
            return;
        };
        for (specifier, bindings) in imports {
            for (original, name) in bindings {
                let Ok(BoundaryExport::Callable(export)) =
                    graph.resolve_export(&specifier, &original)
                else {
                    continue;
                };
                let Some(callable) = graph.callable(&export.callable_ref) else {
                    continue;
                };
                let Type::Function(args, result) = &callable.signature else {
                    continue;
                };
                let arguments = args
                    .iter()
                    .map(|arg| convert(arg, &callable.callable_ref, self.local_types, &name))
                    .collect::<Option<Vec<_>>>();
                let returns = convert(result, &callable.callable_ref, self.local_types, &name);
                let (Some(arguments), Some(returns)) = (arguments, returns) else {
                    self.diagnostics.push(diagnostic(
                        format!("unsupported imported callable signature for `{name}`"),
                        Span::default(),
                        None,
                    ));
                    continue;
                };
                self.imported_names.insert(name.clone());
                self.generic_functions.insert(
                    name.clone(),
                    callable.parameters.iter().map(|p| p.name.clone()).collect(),
                );
                self.signatures.insert(
                    name,
                    CallableSignature {
                        arguments: arguments.into_iter().map(Some).collect(),
                        returns: Some(returns),
                    },
                );
            }
        }
    }

    fn checked_callable_reference(&self, head: &SExpr) -> bool {
        let Some(name) = head.as_atom() else {
            return false;
        };
        if !self.imported_names.contains(name) {
            return true;
        }
        let start = head.span().start;
        self.imported_refs
            .is_some_and(|refs| refs.contains(&(start.line, start.column)))
    }

    /// Follow dependencies before using a contextual type as call evidence.
    fn contains_unproved_source(&self, expr: &SExpr) -> bool {
        if let Some(name) = expr.as_atom() {
            return self.unproved_formals.contains(name)
                || self.facts.get(name) == Some(&TypeTerm::Builtin(BuiltinDtsType::Any));
        }
        expr.as_list()
            .is_some_and(|parts| parts.iter().any(|part| self.contains_unproved_source(part)))
    }

    fn contains_contradictory_formal(&self, expr: &SExpr) -> bool {
        expr.as_atom()
            .is_some_and(|name| self.contradictory_formals.contains(name))
            || expr.as_list().is_some_and(|parts| {
                parts
                    .iter()
                    .any(|part| self.contains_contradictory_formal(part))
            })
    }

    fn contains_imported_call(&self, expr: &SExpr) -> bool {
        let Some(parts) = expr.as_list() else {
            return false;
        };
        parts.first().is_some_and(|head| {
            head.as_atom()
                .is_some_and(|name| self.imported_names.contains(name))
                && self.checked_callable_reference(head)
        }) || parts.iter().any(|part| self.contains_imported_call(part))
    }

    fn mentions_imported_call(&self, expr: &SExpr) -> bool {
        let Some(parts) = expr.as_list() else {
            return false;
        };
        parts
            .first()
            .and_then(SExpr::as_atom)
            .is_some_and(|name| self.imported_names.contains(name))
            || parts.iter().any(|part| self.mentions_imported_call(part))
    }
    fn flow_facts(&self) -> FlowFacts {
        FlowFacts {
            facts: self.facts.clone(),
            function_slots: self.function_slots.clone(),
            helper_results: self.helper_results.clone(),
            finite_number_bindings: self.finite_number_bindings.clone(),
            unproved: self.unproved_formals.clone(),
            trusted: self.trusted_formal_names.clone(),
            selected: self.selected_arm_bindings.clone(),
            stale: self.stale_selected_arm_bindings.clone(),
            sources: self.nested_binding_sources.clone(),
            invalidations: self.invalidated_nested_paths.clone(),
        }
    }

    fn restore_flow_facts(&mut self, flow: FlowFacts) {
        self.facts = flow.facts;
        self.function_slots = flow.function_slots;
        self.helper_results = flow.helper_results;
        self.finite_number_bindings = flow.finite_number_bindings;
        self.unproved_formals = flow.unproved;
        self.trusted_formal_names = flow.trusted;
        self.selected_arm_bindings = flow.selected;
        self.stale_selected_arm_bindings = flow.stale;
        self.nested_binding_sources = flow.sources;
        self.invalidated_nested_paths = flow.invalidations;
    }

    /// Restore only lexical names hidden at a do boundary.
    /// Keep invalidations from the executed body and never revive mutable
    /// evidence across an opaque call.
    fn restore_lexical_shadow(&mut self, name: &str, before: &FlowFacts) {
        fn restore_map<T: Clone>(
            current: &mut std::collections::HashMap<String, T>,
            previous: &std::collections::HashMap<String, T>,
            name: &str,
        ) {
            current.remove(name);
            if let Some(value) = previous.get(name) {
                current.insert(name.to_owned(), value.clone());
            }
        }
        fn restore_set(
            current: &mut std::collections::HashSet<String>,
            previous: &std::collections::HashSet<String>,
            name: &str,
        ) {
            current.remove(name);
            if previous.contains(name) {
                current.insert(name.to_owned());
            }
        }
        restore_map(&mut self.facts, &before.facts, name);
        restore_map(&mut self.function_slots, &before.function_slots, name);
        restore_set(
            &mut self.finite_number_bindings,
            &before.finite_number_bindings,
            name,
        );
        restore_set(&mut self.helper_results, &before.helper_results, name);
        restore_set(&mut self.unproved_formals, &before.unproved, name);
        restore_set(&mut self.trusted_formal_names, &before.trusted, name);
        restore_set(&mut self.selected_arm_bindings, &before.selected, name);
        restore_set(&mut self.stale_selected_arm_bindings, &before.stale, name);
        restore_map(&mut self.nested_binding_sources, &before.sources, name);
    }

    fn do_binding_scope(&self, values: &[SExpr]) -> Option<(FlowFacts, Vec<String>, bool)> {
        let mut shadows = Vec::new();
        for child in values.iter().skip(1) {
            let patterns = match crate::classifier::classify_nested_statement(child) {
                Some(SurfaceForm::Bind { name, .. }) => vec![name],
                Some(SurfaceForm::BindGroup { bindings, .. }) => {
                    bindings.into_iter().map(|binding| binding.name).collect()
                }
                _ => continue,
            };
            for pattern in patterns {
                shadows.extend(
                    crate::binding::binding_names_in_pattern(
                        &pattern,
                        crate::binding::BindingKind::Bind,
                    )
                    .into_iter()
                    .map(|site| site.name),
                );
            }
        }
        if shadows.is_empty() {
            return None;
        }
        let effectful = values
            .iter()
            .skip(1)
            .any(|child| self.has_opaque_call(child));
        Some((self.flow_facts(), shadows, effectful))
    }

    fn restore_do_binding_scope(&mut self, scope: Option<(FlowFacts, Vec<String>, bool)>) {
        if let Some((mut before, shadows, effectful)) = scope {
            if effectful {
                // Apply the same invalidation rules to the hidden outer values.
                // Keep paths invalidated in either the outer or executed scope.
                let after = self.flow_facts();
                self.restore_flow_facts(before);
                self.clear_invalidated_facts();
                before = self.flow_facts();
                let invalidations = std::mem::take(&mut before.invalidations);
                self.restore_flow_facts(after);
                self.invalidated_nested_paths.extend(invalidations);
            }
            for name in shadows {
                self.restore_lexical_shadow(&name, &before);
            }
        }
    }

    fn checking_callable_flow(&self) -> bool {
        self.inferring_callable_argument
            || self.current_generic.is_some()
            || self.proving_returned_closure
    }
    fn clear_invalidated_facts(&mut self) {
        let invalidated = self
            .nested_binding_sources
            .values()
            .filter(|(source, path)| {
                !path.is_empty()
                    || !self
                        .facts
                        .get(source)
                        .is_some_and(|term| self.is_frozen_owner_instance(term))
            })
            .cloned()
            .collect::<Vec<_>>();
        self.invalidated_nested_paths.extend(invalidated);
        self.clear_facts_preserving_frozen();
    }

    fn clear_facts_preserving_frozen(&mut self) {
        // Freezing the outer object protects its own slots. A reference in
        // one of those slots can still be changed through another alias.
        let mutable_paths = self
            .facts
            .iter()
            .flat_map(|(name, term)| {
                self.frozen_reference_paths(term)
                    .into_iter()
                    .map(move |path| (name.clone(), path))
            })
            .collect::<Vec<_>>();
        self.invalidated_nested_paths.extend(mutable_paths);
        let frozen = self
            .facts
            .iter()
            .filter(|(_, term)| {
                self.is_frozen_owner_instance(term)
                    || is_stable_scalar(term)
                    || matches!(term, TypeTerm::Function { .. })
            })
            .map(|(name, term)| (name.clone(), term.clone()))
            .collect();
        self.facts = frozen;
        self.selected_arm_bindings.clear();
    }

    fn nested_source_context(&self, target: &SExpr, span: Span) -> (String, Vec<usize>) {
        if let Some(name) = target.as_atom() {
            if let Some(origin) = self.nested_binding_sources.get(name) {
                return origin.clone();
            }
            return (name.to_owned(), Vec::new());
        }
        (
            format!("@match:{}:{}", span.start.line, span.start.column),
            Vec::new(),
        )
    }

    fn nested_path_is_invalidated(&self, source: &str, path: &[usize]) -> bool {
        self.invalidated_nested_paths
            .iter()
            .any(|(known_source, invalidated_path)| {
                known_source == source && path.starts_with(invalidated_path)
            })
    }

    fn binding_has_stale_referents(&self, expression: &SExpr) -> bool {
        let Some(name) = expression.as_atom() else {
            return false;
        };
        if !self
            .facts
            .get(name)
            .is_some_and(|term| matches!(term, TypeTerm::Application { .. }))
        {
            return false;
        }
        let (source, base) = self.nested_source_context(expression, expression.span());
        self.nested_path_is_invalidated(&source, &base)
            || self
                .invalidated_nested_paths
                .iter()
                .any(|(name, path)| *name == source && path.starts_with(&base))
    }

    fn clear_invalidated_facts_after(&mut self, expression: &SExpr) {
        let Some(values) = expression.as_list() else {
            self.clear_invalidated_facts();
            return;
        };
        let writer = values.first();
        let target = writer
            .filter(|head| {
                head.as_atom() == Some("Reflect:set")
                    && head.name_res() != NameRes::BindingRef
                    && head.qualified_call_id().is_some()
            })
            .and_then(|_| values.get(1))
            .and_then(SExpr::as_atom);
        let property_is_static = matches!(values.get(2), Some(SExpr::String { .. }));
        let replacement_is_scalar = matches!(
            values.get(3),
            Some(SExpr::String { .. } | SExpr::Number { .. } | SExpr::Bool { .. })
        );
        let property_preserves_owner = matches!(
            values.get(2),
            Some(SExpr::String { value, .. }) if value != "tag" && value != "__proto__"
        );
        if let Some(target_name) = target
            && property_is_static
            && replacement_is_scalar
        {
            let nested_source = self.nested_binding_sources.get(target_name).cloned();
            let target_is_frozen = self
                .facts
                .get(target_name)
                .is_some_and(|term| self.is_frozen_owner_instance(term));
            let source = if target_is_frozen {
                None
            } else {
                nested_source.clone().or_else(|| {
                    self.facts
                        .contains_key(target_name)
                        .then(|| (target_name.to_owned(), Vec::new()))
                })
            };
            if let Some((source, path)) = &source {
                self.invalidated_nested_paths
                    .insert((source.clone(), path.clone()));
            }
            let frozen_parent = target_is_frozen
                || source.as_ref().is_some_and(|(source, _)| {
                    self.facts
                        .get(source)
                        .is_some_and(|term| self.is_frozen_owner_instance(term))
                });
            let erased_target =
                if !target_is_frozen && nested_source.is_some() && property_preserves_owner {
                    self.facts
                        .get(target_name)
                        .and_then(erased_application_arguments)
                } else {
                    None
                };
            if frozen_parent {
                self.clear_facts_preserving_frozen();
            } else {
                self.clear_invalidated_facts();
            }
            if let Some(erased_target) = erased_target {
                self.facts.insert(target_name.to_owned(), erased_target);
            }
            self.selected_arm_bindings.clear();
            return;
        }
        self.clear_invalidated_facts();
    }

    fn is_stable_frozen_primitive_instance(&self, term: &TypeTerm) -> bool {
        self.is_frozen_owner_instance(term) && self.frozen_reference_paths(term).is_empty()
    }

    /// Return the field positions whose referents may be mutated. Positions
    /// are shared across cases, so a reference in any case invalidates that
    /// position conservatively.
    fn frozen_reference_paths(&self, term: &TypeTerm) -> Vec<Vec<usize>> {
        let TypeTerm::Application { owner, arguments } = term else {
            return Vec::new();
        };
        let Some(generic) = self.generic_owner_by_id(owner) else {
            return Vec::new();
        };
        if !self.is_frozen_owner_instance(term) {
            return Vec::new();
        }
        let arguments = arguments.iter().cloned().map(Some).collect::<Vec<_>>();
        let mut previous_case = None;
        let mut index = 0;
        let mut paths = Vec::new();
        for field in &generic.fields {
            if previous_case != Some(field.constructor.as_str()) {
                previous_case = Some(field.constructor.as_str());
                index = 0;
            }
            let field_type = self.instantiate_field(&field.ty, generic, &arguments);
            if !field_type.as_ref().is_some_and(is_stable_scalar) {
                paths.push(vec![index]);
            }
            index += 1;
        }
        paths
    }

    fn is_frozen_owner_instance(&self, term: &TypeTerm) -> bool {
        let TypeTerm::Application { owner, .. } = term else {
            return false;
        };
        self.generic_owner_by_id(owner)
            .and_then(|generic| self.local_types.owner_source_ordinal(&generic.owner))
            .is_some_and(|ordinal| self.local_types.is_frozen_outer_at(ordinal))
    }

    fn collect_callable_signatures(&mut self) {
        for form in self.forms {
            if let SurfaceForm::Export { inner, span, .. } | SurfaceForm::Async { inner, span, .. } =
                form
                && matches!(inner.as_ref(), SurfaceForm::GenericFunc { .. })
            {
                self.diagnostics.push(diagnostic(
                    "parametric functions must be direct local top-level definitions".into(),
                    *span,
                    None,
                ));
            }
        }
        let generic_forms = self
            .forms
            .iter()
            .filter_map(|form| match form {
                SurfaceForm::GenericFunc {
                    name,
                    parameters,
                    clauses,
                    span,
                    ..
                } => Some((name.clone(), parameters.clone(), clauses.clone(), *span)),
                _ => None,
            })
            .collect::<Vec<_>>();
        for (name, parameters, clauses, span) in generic_forms {
            let mut names = std::collections::HashSet::new();
            let mut valid = true;
            for parameter in &parameters {
                if parameter.name == "_"
                    || parameter.name == name
                    || parameter.name.contains([':', '/', '.'])
                    || BuiltinDtsType::parse(&parameter.name).is_some()
                    || !names.insert(parameter.name.clone())
                {
                    self.diagnostics.push(diagnostic(
                        format!("invalid callable type parameter `{}`", parameter.name),
                        parameter.span,
                        None,
                    ));
                    valid = false;
                }
            }
            if BuiltinDtsType::parse(&name).is_some() || name.contains([':', '/', '.'])
                || clauses.len() != 1 || clauses[0].returns.is_none()
                || !clauses[0].args.iter().all(|shape| matches!(shape,
                    crate::ast::surface::ParamShape::Simple(p) if !p.is_rest && p.default_value.is_none()))
                || self.forms.iter().any(|form| match form {
                    SurfaceForm::Bind { name: binding, .. } => binding_definition_name(binding) == Some(name.as_str()),
                    SurfaceForm::BindGroup { bindings, .. } => bindings.iter().any(|binding| binding_definition_name(&binding.name) == Some(name.as_str())),
                    _ => false,
                })
                || self.forms.iter().filter(|form| matches!(form,
                    SurfaceForm::Func { name: other, .. } | SurfaceForm::GenericFunc { name: other, .. } if other == &name)).count() != 1
            {
                self.diagnostics.push(diagnostic(format!("parametric function `{name}` requires a unique local fixed positional definition with a complete signature"), span, None));
                valid = false;
            }
            if !valid {
                continue;
            }
            let parameter_names = parameters
                .iter()
                .map(|p| p.name.clone())
                .collect::<Vec<_>>();
            let clause = &clauses[0];
            let arguments = clause
                .args
                .iter()
                .map(|shape| match shape {
                    crate::ast::surface::ParamShape::Simple(p) => {
                        self.resolve_callable_annotation(&p.type_ann, &name, &parameter_names)
                    }
                    _ => None,
                })
                .collect::<Vec<_>>();
            let returns = clause
                .returns
                .as_ref()
                .and_then(|ann| self.resolve_callable_annotation(ann, &name, &parameter_names));
            if returns.is_none() || arguments.iter().any(Option::is_none) {
                self.diagnostics.push(diagnostic(format!("parametric function `{name}` needs fully resolved argument and result types"), span, None));
                continue;
            }
            for (slot, parameter) in parameter_names.iter().enumerate() {
                let rigid = TypeTerm::CallableParameter {
                    owner: name.clone(),
                    slot,
                };
                if !arguments
                    .iter()
                    .flatten()
                    .chain(returns.iter())
                    .any(|term| term_contains(term, &rigid))
                {
                    self.diagnostics.push(diagnostic(format!("type parameter `{parameter}` does not occur in the signature of `{name}`"), span, None));
                    valid = false;
                }
            }
            if valid {
                self.generic_functions.insert(name.clone(), parameter_names);
                self.signatures
                    .insert(name, CallableSignature { arguments, returns });
            }
        }
        let mut candidates = Vec::new();
        for form in self.forms {
            if let SurfaceForm::Func {
                name,
                clauses,
                span,
                ..
            } = form
            {
                let has_application = clauses.iter().any(|clause| {
                    clause
                        .returns
                        .as_ref()
                        .is_some_and(|ann| ann.application.is_some())
                        || clause.args.iter().any(|shape| {
                            shape
                                .typed_params()
                                .iter()
                                .any(|parameter| parameter.type_ann.application.is_some())
                        })
                });
                if !has_application {
                    if clauses.len() == 1
                        && clauses[0].args.iter().all(|shape| {
                            matches!(shape, crate::ast::surface::ParamShape::Simple(parameter)
                            if BuiltinDtsType::parse(&parameter.type_ann.name).is_some())
                        })
                        && clauses[0].args.iter().any(|shape| {
                            matches!(shape, crate::ast::surface::ParamShape::Simple(parameter)
                            if matches!(BuiltinDtsType::parse(&parameter.type_ann.name), Some(BuiltinDtsType::Number | BuiltinDtsType::String | BuiltinDtsType::Boolean)))
                        })
                    {
                        let arguments = clauses[0]
                            .args
                            .iter()
                            .filter_map(|shape| match shape {
                                crate::ast::surface::ParamShape::Simple(parameter) => {
                                    BuiltinDtsType::parse(&parameter.type_ann.name)
                                        .map(TypeTerm::Builtin)
                                }
                                _ => None,
                            })
                            .collect::<Vec<_>>();
                        if self
                            .forms
                            .iter()
                            .filter(|form| matches!(form, SurfaceForm::Func { name: other, .. } if other == name))
                            .count()
                            == 1
                        {
                            self.primitive_signatures.insert(name.clone(), arguments);
                        }
                    }
                    continue;
                }
                if clauses.len() != 1
                    || !clauses[0].args.iter().all(|shape| {
                        matches!(shape, crate::ast::surface::ParamShape::Simple(parameter)
                        if !parameter.is_rest && parameter.default_value.is_none())
                    })
                {
                    self.diagnostics.push(diagnostic(
                        format!("applied-signature function `{name}` requires one clause with fixed simple positional parameters"),
                        *span,
                        Some("use a direct local single-clause func with fixed positional parameters".into()),
                    ));
                    continue;
                }
                candidates.push((name.clone(), clauses[0].clone(), *span));
            }
        }
        for (name, clause, span) in candidates {
            if self
                .forms
                .iter()
                .filter(|form| {
                    matches!(form, SurfaceForm::Func { name: other, .. }
                        | SurfaceForm::GenericFunc { name: other, .. } if other == &name)
                })
                .count()
                != 1
                || self.callable_name_is_shadowed(&name)
                || self.callable_name_escapes(&name)
            {
                self.diagnostics.push(diagnostic(
                    format!(
                        "applied-signature function `{name}` is not a checked direct local callable"
                    ),
                    span,
                    Some(
                        "keep it local and use direct calls without aliases, shadowing, or exports"
                            .into(),
                    ),
                ));
                continue;
            }
            let arguments = clause
                .args
                .iter()
                .map(|shape| match shape {
                    crate::ast::surface::ParamShape::Simple(parameter) => parameter
                        .type_ann
                        .application
                        .as_deref()
                        .and_then(|reference| self.resolve_type_reference(reference))
                        .or_else(|| {
                            (parameter.type_ann.application.is_none())
                                .then(|| self.resolve_annotation(&parameter.type_ann))
                                .flatten()
                        }),
                    _ => None,
                })
                .collect::<Vec<_>>();
            let returns = clause
                .returns
                .as_ref()
                .and_then(|ann| self.resolve_annotation(ann));
            let arguments_valid =
                clause
                    .args
                    .iter()
                    .zip(&arguments)
                    .all(|(shape, term)| match shape {
                        crate::ast::surface::ParamShape::Simple(parameter)
                            if parameter.type_ann.application.is_some() =>
                        {
                            term.is_some()
                        }
                        _ => true,
                    });
            let return_valid = clause
                .returns
                .as_ref()
                .is_none_or(|ann| ann.application.is_none() || returns.is_some());
            if arguments_valid && return_valid {
                self.signatures
                    .insert(name, CallableSignature { arguments, returns });
            }
        }
    }

    fn resolve_callable_annotation(
        &mut self,
        ann: &TypeAnnotation,
        owner: &str,
        parameters: &[String],
    ) -> Option<TypeTerm> {
        if let Some(reference) = ann.application.as_deref() {
            return self.resolve_callable_reference(reference, owner, parameters);
        }
        if let Some(slot) = parameters.iter().position(|p| p == &ann.name) {
            return Some(TypeTerm::CallableParameter {
                owner: owner.to_owned(),
                slot,
            });
        }
        self.resolve_annotation(ann)
    }

    fn resolve_callable_reference(
        &mut self,
        reference: &TypeReference,
        owner: &str,
        parameters: &[String],
    ) -> Option<TypeTerm> {
        if !reference.is_application
            && let Some(slot) = parameters.iter().position(|p| p == &reference.name)
        {
            return Some(TypeTerm::CallableParameter {
                owner: owner.to_owned(),
                slot,
            });
        }
        if reference.name == "function"
            && reference.is_application
            && reference.arguments.len() == 2
        {
            let arguments = reference.arguments[0]
                .arguments
                .iter()
                .map(|arg| self.resolve_callable_reference(arg, owner, parameters))
                .collect::<Option<Vec<_>>>()?;
            let result =
                self.resolve_callable_reference(&reference.arguments[1], owner, parameters)?;
            return Some(TypeTerm::Function {
                arguments,
                result: Box::new(result),
            });
        }
        if reference.is_application {
            let generic = self.generic_owner_named(&reference.name)?.clone();
            if generic.parameter_names.len() != reference.arguments.len() {
                return None;
            }
            let arguments = reference
                .arguments
                .iter()
                .map(|arg| self.resolve_callable_reference(arg, owner, parameters))
                .collect::<Option<Vec<_>>>()?;
            return Some(TypeTerm::Application {
                owner: generic.owner.declaration,
                arguments,
            });
        }
        self.resolve_type_reference(reference)
    }

    fn collect_unvalidated_ordinary_call_targets(&mut self) {
        for form in self.forms {
            collect_surface_deferred_calls(
                form,
                &self.signatures,
                &mut self.unvalidated_call_targets,
                &mut self.unvalidated_call_slots,
                &mut self.contradictory_call_slots,
            );
        }
    }

    fn check_callable_bodies(
        &mut self,
        environments: &std::collections::HashMap<
            String,
            std::collections::HashMap<String, TypeTerm>,
        >,
    ) {
        let functions = self
            .forms
            .iter()
            .filter_map(|form| match form {
                SurfaceForm::Func { name, clauses, .. }
                | SurfaceForm::GenericFunc { name, clauses, .. }
                    if (self.signatures.contains_key(name) || environments.contains_key(name))
                        && clauses.len() == 1 =>
                {
                    Some((name.clone(), clauses[0].clone()))
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        let mut reported_cycles = std::collections::HashSet::new();
        for (name, clause) in functions {
            if self.generic_functions.contains_key(&name)
                && self.generic_functions.keys().any(|other| {
                    other != &name
                        && generic_reaches(
                            self.forms,
                            &self.generic_functions,
                            &name,
                            other,
                            &mut std::collections::HashSet::new(),
                        )
                        && generic_reaches(
                            self.forms,
                            &self.generic_functions,
                            other,
                            &name,
                            &mut std::collections::HashSet::new(),
                        )
                })
            {
                if !reported_cycles.contains(&name) {
                    let members = self
                        .generic_functions
                        .keys()
                        .filter(|other| {
                            *other == &name
                                || (generic_reaches(
                                    self.forms,
                                    &self.generic_functions,
                                    &name,
                                    other,
                                    &mut std::collections::HashSet::new(),
                                ) && generic_reaches(
                                    self.forms,
                                    &self.generic_functions,
                                    other,
                                    &name,
                                    &mut std::collections::HashSet::new(),
                                ))
                        })
                        .cloned()
                        .collect::<Vec<_>>();
                    let mut members = members;
                    members.sort();
                    self.diagnostics.push(diagnostic(
                        format!(
                            "mutually recursive parametric functions are unsupported: {}",
                            members.join(", ")
                        ),
                        clause.body.first().map_or(clause.span, SExpr::span),
                        None,
                    ));
                    reported_cycles.extend(members);
                }
                continue;
            }
            self.current_generic = self
                .generic_functions
                .contains_key(&name)
                .then(|| name.clone());
            let signature = self.signatures.get(&name).cloned().unwrap_or_else(|| {
                CallableSignature {
                    arguments: clause
                        .args
                        .iter()
                        .map(|shape| match shape {
                            crate::ast::surface::ParamShape::Simple(p) => {
                                self.resolve_annotation(&p.type_ann)
                            }
                            _ => None,
                        })
                        .collect(),
                    // Check an explicit scalar result, while a broad
                    // annotation supplies no owner evidence.
                    returns: clause
                        .returns
                        .as_ref()
                        .and_then(|ann| self.resolve_annotation(ann))
                        .filter(is_stable_scalar),
                }
            });
            self.facts = environments.get(&name).cloned().unwrap_or_default();
            self.finite_number_bindings.clear();
            self.helper_results.clear();
            self.unproved_formals.clear();
            self.contradictory_formals.clear();
            self.trusted_formal_names.clear();
            // Referent paths are lexical to this callable. Reused formal
            // names in a different function cannot inherit its effects.
            let outer_invalidations = std::mem::take(&mut self.invalidated_nested_paths);
            self.checking_callable = true;
            for parameter in clause.args.iter().flat_map(|shape| shape.typed_params()) {
                self.facts.remove(&parameter.name);
            }
            for (index, (shape, expected)) in
                clause.args.iter().zip(&signature.arguments).enumerate()
            {
                if let (crate::ast::surface::ParamShape::Simple(parameter), Some(expected)) =
                    (shape, expected)
                {
                    self.facts.insert(parameter.name.clone(), expected.clone());
                    self.finite_number_bindings.remove(&parameter.name);
                    // A local generic body is checked for every rigid instance.
                    // Its direct callers and instantiated callback uses are
                    // checked at their respective boundaries.
                    let unchecked_edge = environments.contains_key(&name)
                        && self.unvalidated_call_slots.contains(&(name.clone(), index));
                    let written_body_fact = environments.contains_key(&name)
                        && (is_stable_scalar(expected) || is_parametric_term(expected));
                    if unchecked_edge
                        || (!self.generic_functions.contains_key(&name)
                            && !self.trusted_formals.contains(&(name.clone(), index))
                            && !written_body_fact)
                    {
                        self.unproved_formals.insert(parameter.name.clone());
                        if self
                            .contradictory_call_slots
                            .contains(&(name.clone(), index))
                        {
                            self.contradictory_formals.insert(parameter.name.clone());
                        }
                    } else {
                        self.trusted_formal_names.insert(parameter.name.clone());
                    }
                }
            }
            for (index, expression) in clause.body.iter().enumerate() {
                if let Some(expected) = signature.returns.as_ref() {
                    self.check_explicit_returns_without_effects(expression, expected);
                    if index + 1 == clause.body.len()
                        && !is_return_expression(expression)
                        && normal_outcome(expression)
                    {
                        self.check_expected_return(expression, expected);
                    } else {
                        self.check_expr(expression, None);
                    }
                } else {
                    self.check_expr(expression, None);
                }
                if self.has_opaque_call(expression) {
                    self.clear_invalidated_facts_after(expression);
                }
            }
            self.facts.clear();
            self.finite_number_bindings.clear();
            self.invalidated_nested_paths = outer_invalidations;
            self.checking_callable = false;
            self.current_generic = None;
        }
    }

    fn check_stored_function_uses(&mut self, expression: Option<&SExpr>) {
        fn visit_local_binding(
            checker: &mut Checker<'_>,
            name: &SExpr,
            value: &SExpr,
            annotation: Option<&TypeAnnotation>,
        ) {
            let exact =
                annotation.is_some_and(|ann| ann.name == "function" && ann.application.is_some());
            // A selected generic constructor must prove its declared payloads
            // even in a local binding inside a callable. Its arguments may
            // refer to ordinary lexical values shadowing a type owner.
            let applied_constructor = annotation
                .and_then(|ann| checker.resolve_annotation(ann))
                .is_some_and(|term| matches!(term, TypeTerm::Application { .. }))
                && checker.is_generic_call(value);
            let alias = value
                .as_atom()
                .and_then(|name| checker.facts.get(name))
                .is_some_and(|term| matches!(term, TypeTerm::Function { .. }));
            if exact
                || applied_constructor
                || alias
                || checker.is_returned_function_call(value)
                || matches!(value, SExpr::Number { .. })
                || (!checker.checking_stored_uses_only
                    && (checker.contains_imported_call(value)
                        || annotation.is_some_and(|ann| {
                            ann.application.is_some() && checker.mentions_imported_call(value)
                        })))
            {
                // A local binding must not enter the module-level function catalog.
                let checking = checker.checking_callable;
                checker.checking_callable = true;
                checker.check_initializer(name, value, annotation);
                checker.checking_callable = checking;
            } else {
                visit(checker, value, None, false);
                let known = value
                    .as_atom()
                    .and_then(|source| checker.facts.get(source))
                    .cloned()
                    .or_else(|| checker.literal_type(value).map(TypeTerm::Builtin));
                let unproved = checker.contains_unproved_source(value)
                    || known.is_none()
                    || known == Some(TypeTerm::Builtin(BuiltinDtsType::Any));
                for site in crate::binding::binding_names_in_pattern(
                    name,
                    crate::binding::BindingKind::Bind,
                ) {
                    let single = name.as_atom() == Some(site.name.as_str());
                    let fact = if single && !checker.imported_names.is_empty() {
                        known.clone()
                    } else {
                        None
                    };
                    checker.facts.insert(
                        site.name.clone(),
                        fact.unwrap_or(TypeTerm::Builtin(BuiltinDtsType::Any)),
                    );
                    checker.finite_number_bindings.remove(&site.name);
                    checker.helper_results.remove(&site.name);
                    checker.unproved_formals.remove(&site.name);
                    checker.trusted_formal_names.remove(&site.name);
                    checker.selected_arm_bindings.remove(&site.name);
                    checker.stale_selected_arm_bindings.remove(&site.name);
                    checker.nested_binding_sources.remove(&site.name);
                    if single && checker.mentions_imported_call(value) {
                        checker.helper_results.insert(site.name.clone());
                    }
                    if single && !checker.imported_names.is_empty() && unproved {
                        checker.unproved_formals.insert(site.name);
                    }
                }
            }
        }
        fn visit(checker: &mut Checker<'_>, expr: &SExpr, expected: Option<&TypeTerm>, tail: bool) {
            match crate::classifier::classify_nested_statement(expr) {
                Some(
                    SurfaceForm::Fn { params, body, .. }
                    | SurfaceForm::Lambda { params, body, .. }
                    | SurfaceForm::Genfn { params, body, .. },
                ) => {
                    // A closure captures outer facts, but its parameters shadow them.
                    // Checking the body does not execute its effects in the caller.
                    let incoming = checker.flow_facts();
                    for parameter in params.iter().flat_map(|shape| shape.typed_params()) {
                        let term = checker
                            .resolve_annotation(&parameter.type_ann)
                            .unwrap_or(TypeTerm::Builtin(BuiltinDtsType::Any));
                        let name = &parameter.name;
                        checker.facts.insert(name.clone(), term);
                        checker.finite_number_bindings.remove(name);
                        checker.helper_results.remove(name);
                        checker.unproved_formals.remove(name);
                        checker.trusted_formal_names.remove(name);
                        checker.selected_arm_bindings.remove(name);
                        checker.stale_selected_arm_bindings.remove(name);
                        checker.nested_binding_sources.remove(name);
                    }
                    for child in body {
                        visit(checker, &child, None, false);
                    }
                    checker.restore_flow_facts(incoming);
                    return;
                }
                Some(
                    SurfaceForm::Func { clauses, .. } | SurfaceForm::GenericFunc { clauses, .. },
                ) => {
                    for clause in clauses {
                        let incoming = checker.flow_facts();
                        for parameter in clause.args.iter().flat_map(|shape| shape.typed_params()) {
                            let term = checker
                                .resolve_annotation(&parameter.type_ann)
                                .unwrap_or(TypeTerm::Builtin(BuiltinDtsType::Any));
                            let name = &parameter.name;
                            checker.facts.insert(name.clone(), term);
                            checker.finite_number_bindings.remove(name);
                            checker.helper_results.remove(name);
                            checker.unproved_formals.remove(name);
                            checker.trusted_formal_names.remove(name);
                            checker.selected_arm_bindings.remove(name);
                            checker.stale_selected_arm_bindings.remove(name);
                            checker.nested_binding_sources.remove(name);
                        }
                        let expected = clause
                            .returns
                            .as_ref()
                            .and_then(|annotation| checker.resolve_annotation(annotation))
                            .filter(is_stable_scalar);
                        let mut reachable = true;
                        for (index, child) in clause.body.iter().enumerate() {
                            visit(
                                checker,
                                child,
                                if reachable { expected.as_ref() } else { None },
                                reachable && index + 1 == clause.body.len(),
                            );
                            reachable &= has_normal_tail(child);
                        }
                        checker.restore_flow_facts(incoming);
                    }
                    return;
                }
                Some(SurfaceForm::Bind {
                    name,
                    value,
                    type_ann,
                    ..
                }) => {
                    visit_local_binding(checker, &name, &value, type_ann.as_ref());
                    return;
                }
                Some(SurfaceForm::BindGroup { bindings, .. }) => {
                    for binding in bindings {
                        visit_local_binding(
                            checker,
                            &binding.name,
                            &binding.value,
                            binding.type_ann.as_ref(),
                        );
                    }
                    return;
                }
                Some(SurfaceForm::ThreadFirst { initial, steps, .. }) => {
                    visit(
                        checker,
                        &crate::ast::surface::thread_application(&initial, &steps, true),
                        expected,
                        tail,
                    );
                    return;
                }
                Some(SurfaceForm::ThreadLast { initial, steps, .. }) => {
                    visit(
                        checker,
                        &crate::ast::surface::thread_application(&initial, &steps, false),
                        expected,
                        tail,
                    );
                    return;
                }
                Some(SurfaceForm::Let { bindings, body, .. }) => {
                    let incoming = checker.flow_facts();
                    for binding in bindings {
                        visit_local_binding(
                            checker,
                            &binding.name,
                            &binding.value,
                            binding.type_ann.as_ref(),
                        );
                    }
                    let mut reachable = true;
                    let last = body.len().saturating_sub(1);
                    for (index, child) in body.iter().enumerate() {
                        visit(
                            checker,
                            child,
                            if reachable { expected } else { None },
                            tail && reachable && index == last,
                        );
                        reachable &= has_normal_tail(child);
                    }
                    checker.restore_let_scope(incoming, checker.has_opaque_call(expr));
                    return;
                }
                Some(SurfaceForm::Match {
                    target,
                    clauses,
                    span,
                }) if checker.checking_stored_uses_only => {
                    // Infer only the subject on scratch flow. The use walk
                    // below owns its diagnostics and the live evaluation.
                    let scratch = checker.flow_facts();
                    let slots = checker.function_slots.clone();
                    let trusted_formals = checker.trusted_formals.clone();
                    let assertion_count = checker.runtime_assertion_matches.len();
                    let diagnostic_count = checker.diagnostics.len();
                    let subject = checker.infer_expr(&target, None);
                    let proved = checker.diagnostics.len() == diagnostic_count;
                    checker.diagnostics.truncate(diagnostic_count);
                    checker.restore_flow_facts(scratch);
                    checker.function_slots = slots;
                    checker.trusted_formals = trusted_formals;
                    checker.runtime_assertion_matches.truncate(assertion_count);
                    let subject = subject.filter(|term| proved && checker.is_complete(term));
                    visit(checker, &target, None, false);
                    let incoming = checker.flow_facts();
                    let (source, path) = checker.nested_source_context(&target, span);
                    let mut fallthrough = incoming.clone();
                    for clause in clauses {
                        checker.restore_flow_facts(fallthrough.clone());
                        let stale = checker.nested_path_is_invalidated(&source, &path)
                            || checker.binding_has_stale_referents(&target);
                        let mut names = Vec::new();
                        pattern_bindings(&clause.pattern, &mut names);
                        for name in &names {
                            checker.facts.remove(name);
                            checker.finite_number_bindings.remove(name);
                            checker.helper_results.remove(name);
                            checker.unproved_formals.remove(name);
                            checker.trusted_formal_names.remove(name);
                            checker.selected_arm_bindings.remove(name);
                            checker.stale_selected_arm_bindings.remove(name);
                            checker.nested_binding_sources.remove(name);
                        }
                        if let Some(subject) = subject.as_ref() {
                            if let Pattern::Binding { name, .. } = &clause.pattern {
                                if !stale {
                                    checker.facts.insert(name.clone(), subject.clone());
                                    checker
                                        .nested_binding_sources
                                        .insert(name.clone(), (source.clone(), path.clone()));
                                }
                            } else if matches!(subject, TypeTerm::Application { .. }) {
                                checker.project_pattern_bindings(
                                    &clause.pattern,
                                    subject,
                                    &source,
                                    &path,
                                    stale,
                                );
                            }
                        }
                        if let Some(guard) = &clause.guard {
                            visit(checker, guard, None, false);
                            if checker.has_opaque_call(guard) {
                                checker.clear_invalidated_facts_after(guard);
                                let body_flow = checker.flow_facts();
                                for name in &names {
                                    checker.restore_lexical_shadow(name, &fallthrough);
                                }
                                fallthrough = checker.flow_facts();
                                checker.restore_flow_facts(body_flow);
                            }
                        }
                        for body in &clause.body {
                            visit(checker, body, None, false);
                        }
                    }
                    checker.restore_flow_facts(incoming);
                    return;
                }
                Some(SurfaceForm::Match {
                    target,
                    clauses,
                    span,
                }) if checker.has_generic_pattern(&clauses)
                    || target
                        .as_atom()
                        .is_some_and(|name| checker.helper_results.contains(name)) =>
                {
                    checker.infer_match(&target, &clauses, span, None);
                    return;
                }
                _ => {}
            }
            if let Some(values) = expr.as_list() {
                if matches!(
                    values.first().and_then(SExpr::as_form_head),
                    Some("quote" | "quasiquote" | "syntax-quote")
                ) {
                    return;
                }
                let head = values.first().and_then(SExpr::as_form_head);
                if is_return_expression(expr) {
                    if let Some(value) = values.get(1) {
                        visit(checker, value, expected, true);
                    }
                    return;
                }
                if matches!(head, Some("if" | "?")) {
                    if let Some(test) = values.get(1) {
                        visit(checker, test, expected, false);
                    }
                    let selected = values.get(1).and_then(literal_boolean);
                    let incoming = checker.flow_facts();
                    for (index, child) in values.iter().enumerate().skip(2).take(2) {
                        checker.restore_flow_facts(incoming.clone());
                        let active =
                            selected.is_none_or(|value| index == if value { 2 } else { 3 });
                        visit(
                            checker,
                            child,
                            if active { expected } else { None },
                            tail && active,
                        );
                    }
                    checker.restore_flow_facts(incoming);
                    return;
                }
                if head == Some("do") {
                    let incoming = checker.flow_facts();
                    let mut reachable = true;
                    for (index, child) in values.iter().enumerate().skip(1) {
                        visit(
                            checker,
                            child,
                            if reachable { expected } else { None },
                            tail && reachable && index + 1 == values.len(),
                        );
                        reachable &= has_normal_tail(child);
                    }
                    checker.restore_let_scope(incoming, checker.has_opaque_call(expr));
                    return;
                }
                if values
                    .first()
                    .is_some_and(|head| checker.is_returned_function_call(head))
                {
                    let result = checker.infer_expr(expr, if tail { expected } else { None });
                    if tail && expected.is_some() && result.is_none() {
                        checker.diagnostics.push(diagnostic(
                            "returned function call has no checked result evidence".into(),
                            expr.span(),
                            None,
                        ));
                    }
                    return;
                }
                if values.first().is_some_and(|head| {
                    head.name_res() == NameRes::BindingRef
                        && head.as_atom().is_some_and(|name| {
                            matches!(checker.facts.get(name), Some(TypeTerm::Function { .. }))
                                || (!checker.checking_stored_uses_only
                                    && !checker.facts.contains_key(name)
                                    && checker.generic_functions.contains_key(name))
                        })
                }) {
                    let result = values[0]
                        .as_atom()
                        .and_then(|name| checker.facts.get(name))
                        .and_then(|term| {
                            if let TypeTerm::Function { result, .. } = term {
                                Some((**result).clone())
                            } else {
                                None
                            }
                        });
                    checker.check_direct_call(&values[0], &values[1..], expr.span());
                    if tail
                        && let (Some(result), Some(expected)) = (result, expected)
                        && !matches!(result, TypeTerm::Builtin(BuiltinDtsType::Any))
                        && result != *expected
                    {
                        checker.diagnostics.push(diagnostic(
                            format!(
                                "stored function result {} does not match expected {}",
                                checker.term_name(&result),
                                checker.term_name(expected)
                            ),
                            expr.span(),
                            None,
                        ));
                    }
                    return;
                }
                for child in values {
                    visit(checker, child, expected, false);
                }
            }
        }
        if let Some(expression) = expression {
            let incoming = self.flow_facts();
            let previous = self.checking_stored_uses_only;
            self.checking_stored_uses_only = true;
            visit(self, expression, None, false);
            self.checking_stored_uses_only = previous;
            self.restore_flow_facts(incoming);
            return;
        }
        let functions = self
            .forms
            .iter()
            .filter_map(|form| match form {
                SurfaceForm::Func { clauses, .. } => Some(clauses.clone()),
                _ => None,
            })
            .collect::<Vec<_>>();
        self.facts = self.function_slots.clone();
        self.finite_number_bindings.clear();
        for clauses in functions {
            for clause in clauses {
                self.facts = self.function_slots.clone();
                self.finite_number_bindings.clear();
                self.helper_results.clear();
                self.unproved_formals.clear();
                for parameter in clause.args.iter().flat_map(|shape| shape.typed_params()) {
                    self.facts.remove(&parameter.name);
                    let term = self
                        .resolve_annotation(&parameter.type_ann)
                        .unwrap_or(TypeTerm::Builtin(BuiltinDtsType::Any));
                    self.facts.insert(parameter.name.clone(), term);
                    self.finite_number_bindings.remove(&parameter.name);
                    if !self.imported_names.is_empty() {
                        self.unproved_formals.insert(parameter.name.clone());
                    }
                }
                let expected = clause
                    .returns
                    .as_ref()
                    .and_then(|annotation| self.resolve_annotation(annotation))
                    .filter(is_stable_scalar);
                let mut reachable = true;
                for (index, expression) in clause.body.iter().enumerate() {
                    visit(
                        self,
                        expression,
                        if reachable { expected.as_ref() } else { None },
                        reachable && index + 1 == clause.body.len(),
                    );
                    reachable &= has_normal_tail(expression);
                }
            }
        }
        self.facts.clear();
        self.unproved_formals.clear();
    }

    /// Inspect explicit exits in evaluation order, then restore the incoming
    /// facts for the normal-result pass. The two passes describe one execution.
    fn check_explicit_returns_without_effects(&mut self, expression: &SExpr, expected: &TypeTerm) {
        let incoming = self.flow_facts();
        self.check_explicit_returns_ordered(expression, expected);
        self.restore_flow_facts(incoming);
    }

    fn check_explicit_returns_ordered(&mut self, expression: &SExpr, expected: &TypeTerm) {
        match expression {
            SExpr::List { values, .. } => {
                if matches!(
                    values.first().and_then(SExpr::as_form_head),
                    Some("fn" | "lambda" | "genfn")
                ) {
                    return;
                }
                if is_return_expression(expression) {
                    if let Some(value) = values.get(1) {
                        self.check_expected_return(value, expected);
                    }
                    return;
                }
                if self.checking_callable_flow() {
                    match values.first().and_then(SExpr::as_form_head) {
                        Some("if" | "?") if values.len() >= 3 => {
                            self.check_explicit_returns_ordered(&values[1], expected);
                            if self.has_opaque_call(&values[1]) {
                                self.clear_invalidated_facts_after(&values[1]);
                            }
                            let incoming = self.flow_facts();
                            let mut exits = Vec::new();
                            for branch in values.iter().skip(2).take(2) {
                                self.restore_flow_facts(incoming.clone());
                                self.check_explicit_returns_ordered(branch, expected);
                                if normal_outcome(branch) {
                                    if self.has_opaque_call(branch) {
                                        self.clear_invalidated_facts_after(branch);
                                    }
                                    exits.push(self.flow_facts());
                                }
                            }
                            if values.len() < 4 {
                                exits.push(incoming);
                            }
                            self.finish_flow(exits);
                            return;
                        }
                        Some("cond") => {
                            let mut fallthrough = self.flow_facts();
                            let mut exits = Vec::new();
                            let mut complete = false;
                            for clause in values.iter().skip(1).filter_map(SExpr::as_list) {
                                if clause.len() < 2 {
                                    continue;
                                }
                                self.restore_flow_facts(fallthrough.clone());
                                if is_else_clause(&clause[0]) {
                                    complete = true;
                                } else {
                                    self.check_explicit_returns_ordered(&clause[0], expected);
                                    if self.has_opaque_call(&clause[0]) {
                                        self.clear_invalidated_facts_after(&clause[0]);
                                    }
                                    fallthrough = self.flow_facts();
                                    complete |= literal_boolean(&clause[0]) == Some(true);
                                }
                                self.check_explicit_returns_ordered(&clause[1], expected);
                                if normal_outcome(&clause[1]) {
                                    if self.has_opaque_call(&clause[1]) {
                                        self.clear_invalidated_facts_after(&clause[1]);
                                    }
                                    exits.push(self.flow_facts());
                                }
                            }
                            if !complete {
                                exits.push(fallthrough);
                            }
                            self.finish_flow(exits);
                            return;
                        }
                        _ => {}
                    }
                }
                if values.first().and_then(SExpr::as_form_head) == Some("do") {
                    let scope = self.do_binding_scope(values);
                    for child in values.iter().skip(1) {
                        if crate::classifier::classify_nested_statement(child).is_some_and(|form| {
                            matches!(
                                form,
                                SurfaceForm::Bind { .. } | SurfaceForm::BindGroup { .. }
                            )
                        }) {
                            self.check_expr(child, None);
                        }
                        self.check_explicit_returns_ordered(child, expected);
                        if self.has_opaque_call(child) {
                            self.clear_invalidated_facts_after(child);
                        }
                    }
                    self.restore_do_binding_scope(scope);
                    return;
                }
                if let Some(SurfaceForm::Let { bindings, body, .. }) =
                    crate::classifier::classify_nested_statement(expression)
                {
                    let incoming = self.flow_facts();
                    let mut effectful = false;
                    for binding in bindings {
                        self.check_explicit_returns_ordered(&binding.value, expected);
                        self.check_initializer(
                            &binding.name,
                            &binding.value,
                            binding.type_ann.as_ref(),
                        );
                        effectful |= self.has_opaque_call(&binding.value);
                    }
                    for child in body {
                        self.check_explicit_returns_ordered(&child, expected);
                        if self.has_opaque_call(&child) {
                            self.clear_invalidated_facts_after(&child);
                            effectful = true;
                        }
                    }
                    self.restore_let_scope(incoming, effectful);
                    return;
                }
                for child in values {
                    self.check_explicit_returns_ordered(child, expected);
                }
            }
            SExpr::Cons { car, cdr, .. } => {
                self.check_explicit_returns_ordered(car, expected);
                self.check_explicit_returns_ordered(cdr, expected);
            }
            _ => {}
        }
    }

    fn check_expected_return(&mut self, expression: &SExpr, expected: &TypeTerm) {
        let diagnostic_count = self.diagnostics.len();
        let previous = self.proving_returned_closure;
        self.proving_returned_closure = matches!(expected, TypeTerm::Function { .. });
        let actual = self.infer_expr(expression, Some(expected));
        self.proving_returned_closure = previous;
        let runtime_asserted_match = self
            .runtime_assertion_matches
            .iter()
            .position(|span| *span == expression.span())
            .is_some();
        self.runtime_assertion_matches
            .retain(|span| *span != expression.span());
        if actual.is_none() && !runtime_asserted_match && self.only_fallback_since(diagnostic_count)
        {
            self.diagnostics.push(diagnostic(
                format!(
                    "function return has no checked construction evidence for {}",
                    self.term_name(expected)
                ),
                expression.span(),
                None,
            ));
        }
    }

    fn callable_name_is_shadowed(&self, name: &str) -> bool {
        let mut shadowed = false;
        for form in self.forms {
            let mut expressions = Vec::new();
            match form {
                SurfaceForm::Exports { .. } if self.verified_helper_exports => {}
                SurfaceForm::KernelPassthrough { raw, .. }
                    if let Some(bindings) = crate::fp::import_bindings(raw) =>
                {
                    shadowed |= bindings.iter().any(|(_, local)| local == name);
                }
                SurfaceForm::KernelPassthrough { raw, .. }
                    if self.verified_helper_exports
                        && raw
                            .as_list()
                            .and_then(|p| p.first())
                            .and_then(SExpr::as_form_head)
                            == Some("exports") => {}
                SurfaceForm::Bind {
                    name: binding,
                    value,
                    ..
                } => {
                    expressions.push(binding);
                    expressions.push(value);
                }
                SurfaceForm::BindGroup { bindings, .. } => {
                    for binding in bindings {
                        expressions.push(&binding.name);
                        expressions.push(&binding.value);
                    }
                }
                SurfaceForm::Func { clauses, .. } | SurfaceForm::GenericFunc { clauses, .. } => {
                    for clause in clauses {
                        for shape in &clause.args {
                            for parameter in shape.typed_params() {
                                if parameter.name == name {
                                    shadowed = true;
                                }
                            }
                        }
                        expressions.extend(clause.body.iter());
                    }
                }
                SurfaceForm::Express { target, .. } => expressions.push(target),
                SurfaceForm::Cell { value, .. } => expressions.push(value),
                SurfaceForm::FunctionCall { head, args, .. } => {
                    expressions.push(head);
                    expressions.extend(args.iter());
                }
                SurfaceForm::Obj { pairs, .. } => {
                    expressions.extend(pairs.iter().map(|(_, value)| value))
                }
                SurfaceForm::Type { .. } => {}
                SurfaceForm::KernelPassthrough { raw, .. }
                    if !self.local_types.imported().is_empty()
                        && raw
                            .as_list()
                            .and_then(|parts| parts.first())
                            .and_then(SExpr::as_form_head)
                            == Some("import") =>
                {
                    shadowed |= self
                        .local_types
                        .imported()
                        .iter()
                        .any(|binding| binding.local == name);
                }
                _ => {
                    shadowed = true;
                }
            }
            for expression in expressions {
                shadowed |= expression_defines_name(expression, name);
            }
        }
        shadowed
    }

    fn callable_name_escapes(&self, name: &str) -> bool {
        fn allowed_calls(expr: &SExpr, name: &str) -> bool {
            match expr {
                SExpr::Atom(_) => {
                    expr.as_atom() != Some(name) || expr.name_res() != NameRes::BindingRef
                }
                SExpr::List { values, .. } => {
                    let is_direct_call = values.first().is_some_and(|head| {
                        head.as_atom() == Some(name) && head.name_res() == NameRes::BindingRef
                    });
                    values.iter().enumerate().all(|(index, child)| {
                        if index == 0 && is_direct_call {
                            true
                        } else {
                            allowed_calls(child, name)
                        }
                    })
                }
                SExpr::Cons { car, cdr, .. } => {
                    allowed_calls(car, name) && allowed_calls(cdr, name)
                }
                _ => true,
            }
        }
        for form in self.forms {
            let expressions = match form {
                SurfaceForm::Exports { .. } if self.verified_helper_exports => continue,
                SurfaceForm::KernelPassthrough { raw, .. }
                    if self.verified_helper_exports
                        && raw
                            .as_list()
                            .and_then(|p| p.first())
                            .and_then(SExpr::as_form_head)
                            == Some("exports") =>
                {
                    continue;
                }
                SurfaceForm::Bind { value, .. } => vec![value],
                SurfaceForm::BindGroup { bindings, .. } => {
                    bindings.iter().map(|binding| &binding.value).collect()
                }
                SurfaceForm::Func { clauses, .. } => clauses
                    .iter()
                    .flat_map(|clause| clause.body.iter())
                    .collect(),
                SurfaceForm::GenericFunc { clauses, .. } => clauses
                    .iter()
                    .flat_map(|clause| clause.body.iter())
                    .collect(),
                SurfaceForm::Express { target, .. } => vec![target],
                SurfaceForm::Cell { value, .. } => vec![value],
                SurfaceForm::FunctionCall { head, args, .. } => {
                    if head.as_atom() == Some(name) && head.name_res() == NameRes::BindingRef {
                        args.iter().collect()
                    } else {
                        std::iter::once(head).chain(args.iter()).collect()
                    }
                }
                SurfaceForm::Obj { pairs, .. } => pairs.iter().map(|(_, value)| value).collect(),
                SurfaceForm::Type { .. } => continue,
                SurfaceForm::KernelPassthrough { raw, .. }
                    if crate::fp::import_bindings(raw).is_some() =>
                {
                    continue;
                }
                SurfaceForm::KernelPassthrough { raw, .. }
                    if !self.local_types.imported().is_empty()
                        && raw
                            .as_list()
                            .and_then(|parts| parts.first())
                            .and_then(SExpr::as_form_head)
                            == Some("import") =>
                {
                    continue;
                }
                _ => return true,
            };
            if expressions
                .into_iter()
                .any(|expression| !allowed_calls(expression, name))
            {
                return true;
            }
        }
        false
    }

    fn check_initializer(
        &mut self,
        name: &SExpr,
        value: &SExpr,
        annotation: Option<&TypeAnnotation>,
    ) {
        if name.as_atom().is_some()
            && annotation.is_none()
            && matches!(
                value.name_res(),
                NameRes::IntrinsicBind | NameRes::IntrinsicKleisli | NameRes::IntrinsicForward
            )
        {
            return;
        }
        let diagnostic_count = self.diagnostics.len();
        let unproved_source =
            !self.imported_names.is_empty() && self.contains_unproved_source(value);
        let helper_source = self.mentions_imported_call(value)
            || value
                .as_atom()
                .is_some_and(|name| self.helper_results.contains(name));
        let expected = annotation.and_then(|ann| self.resolve_annotation(ann));
        // A plain alias may retain the frozen outer slots without claiming
        // that the entire value still satisfies its original application.
        let previous_origin = self.expected_origin;
        self.expected_origin = annotation.map(|ann| ann.span);
        let actual = if expected.is_none()
            && self.binding_has_stale_referents(value)
            && value
                .as_atom()
                .and_then(|name| self.facts.get(name))
                .is_some_and(|term| self.is_frozen_owner_instance(term))
        {
            value
                .as_atom()
                .and_then(|name| self.facts.get(name))
                .cloned()
        } else {
            self.infer_expr(value, expected.as_ref())
        };
        self.expected_origin = previous_origin;
        if self.only_fallback_since(diagnostic_count)
            && let (Some(expected), None) = (expected.as_ref(), actual.as_ref())
            && (is_parametric_term(expected)
                || matches!(expected, TypeTerm::Function { .. })
                || self.contains_observed_qualified_match(value))
        {
            let suggestion = if matches!(expected, TypeTerm::Function { .. }) {
                "initialize the bind with a typed lambda or a local callable with checked exact signature"
            } else {
                "initialize the bind with a qualified constructor whose payloads can be checked here"
            };
            self.diagnostics.push(diagnostic(
                format!("typed bind expects {}, but its initializer has no checked construction evidence", self.term_name(expected)),
                value.span(),
                Some(suggestion.into()),
            ));
        }
        if let Some(actual) = actual.as_ref()
            && !self.is_complete(actual)
        {
            self.report_unresolved(actual, value.span());
        }
        let name = match name.as_atom().filter(|name| *name != "_") {
            Some(name) => name.to_string(),
            None => {
                if self.has_opaque_call(value) && !self.is_effect_free_guarded_reconstruction(value)
                {
                    self.clear_invalidated_facts_after(value);
                }
                // The initializer was checked in the incoming scope. A pattern
                // shadows each actual site, but proves no component type here.
                for site in crate::binding::binding_names_in_pattern(
                    name,
                    crate::binding::BindingKind::Bind,
                ) {
                    self.facts.remove(&site.name);
                    self.finite_number_bindings.remove(&site.name);
                    self.helper_results.remove(&site.name);
                    self.unproved_formals.remove(&site.name);
                    self.trusted_formal_names.remove(&site.name);
                    self.selected_arm_bindings.remove(&site.name);
                    self.stale_selected_arm_bindings.remove(&site.name);
                    self.nested_binding_sources.remove(&site.name);
                }
                return;
            }
        };
        self.finite_number_bindings.remove(&name);
        self.helper_results.remove(&name);
        if helper_source {
            self.helper_results.insert(name.clone());
        }
        let crosses_opaque_call =
            self.has_opaque_call(value) && !self.is_effect_free_guarded_reconstruction(value);
        if crosses_opaque_call {
            self.clear_invalidated_facts_after(value);
        }
        // A new binding shadows the old one even when its initializer has
        // no checked evidence. Evaluate the initializer in the incoming scope.
        let source_is_selected = value
            .as_atom()
            .is_some_and(|source| self.selected_arm_bindings.contains(source));
        self.facts.remove(&name);
        self.selected_arm_bindings.remove(&name);
        self.stale_selected_arm_bindings.remove(&name);
        if value.as_atom() != Some(name.as_str()) {
            self.nested_binding_sources.remove(&name);
        }
        let finite_literal = matches!(value, SExpr::Number { value, .. } if value.is_finite());
        if let Some(actual) = actual.filter(|term| self.is_complete(term)) {
            let is_finite_number = actual == TypeTerm::Builtin(BuiltinDtsType::Number);
            if !self.checking_callable && matches!(actual, TypeTerm::Function { .. }) {
                self.function_slots.insert(name.clone(), actual.clone());
            }
            if value.as_atom() != Some(name.as_str()) {
                self.remember_nested_initializer_sources(&name, value, &actual);
            }
            if matches!(actual, TypeTerm::Application { .. })
                && matches!(
                    crate::classifier::classify_nested_statement(value),
                    Some(SurfaceForm::Match { .. })
                )
            {
                // This binding holds the checked contextual result. Retain its
                // identity for subsequent matches; normal invalidation still
                // removes its evidence when the value can be mutated.
                self.nested_binding_sources
                    .insert(name.clone(), (name.clone(), Vec::new()));
            }
            self.unproved_formals.remove(&name);
            self.facts.insert(name.clone(), actual);
            if finite_literal && is_finite_number {
                self.finite_number_bindings.insert(name.clone());
            }
            if unproved_source && !self.imported_names.is_empty() {
                self.unproved_formals.insert(name.clone());
            }
            if source_is_selected {
                self.selected_arm_bindings.insert(name);
            }
        }
    }

    fn restore_let_scope(&mut self, incoming: FlowFacts, effectful: bool) {
        // Restore lexical evidence while keeping invalidations from execution.
        let invalidations = std::mem::take(&mut self.invalidated_nested_paths);
        self.restore_flow_facts(incoming);
        self.invalidated_nested_paths = invalidations;
        if effectful {
            self.clear_invalidated_facts();
            self.selected_arm_bindings.clear();
            self.stale_selected_arm_bindings.clear();
        }
    }

    fn infer_let(
        &mut self,
        bindings: &[crate::ast::surface::BindBinding],
        body: &[SExpr],
        expected: Option<&TypeTerm>,
    ) -> Option<TypeTerm> {
        let incoming = self.flow_facts();
        let mut effectful = false;
        let mut reachable = true;
        let mut result = None;
        for binding in bindings {
            if is_intrinsic(binding.value.name_res()) {
                self.diagnostics.push(diagnostic(
                    "intrinsic aliases require a single direct bind".into(),
                    binding.value.span(),
                    None,
                ));
            }
            self.check_initializer(&binding.name, &binding.value, binding.type_ann.as_ref());
            effectful |= self.has_opaque_call(&binding.value);
        }
        for (index, expression) in body.iter().enumerate() {
            let tail_context = expected.filter(|term| {
                is_stable_scalar(term)
                    || matches!(term, TypeTerm::Function { .. } | TypeTerm::Nominal(_))
            });
            if (self.checking_callable_flow() || tail_context.is_some())
                && reachable
                && index + 1 == body.len()
            {
                result = self
                    .infer_expr(expression, tail_context)
                    .filter(|term| tail_context.is_some() || is_stable_scalar(term));
            } else {
                self.check_expr(expression, None);
            }
            reachable &= has_normal_tail(expression);
            if self.has_opaque_call(expression) {
                self.clear_invalidated_facts_after(expression);
                effectful = true;
            }
        }
        self.restore_let_scope(incoming, effectful);
        result.and_then(|term| self.check_expected(term, expected, body.last()?.span()))
    }

    fn remember_nested_initializer_sources(
        &mut self,
        destination: &str,
        value: &SExpr,
        actual: &TypeTerm,
    ) {
        if let Some(source) = value.as_atom() {
            // A plain alias of a frozen wrapper carries the same stale
            // referent paths. Later effects also invalidate both names.
            let paths = self
                .invalidated_nested_paths
                .iter()
                .filter(|(name, _)| name == source)
                .map(|(_, path)| (destination.to_owned(), path.clone()))
                .collect::<Vec<_>>();
            self.invalidated_nested_paths.extend(paths);
            if self.facts.get(source).is_some_and(is_parametric_term)
                && !self.nested_binding_sources.contains_key(source)
            {
                self.nested_binding_sources
                    .insert(destination.to_owned(), (source.to_owned(), Vec::new()));
                return;
            }
        }
        if let Some(source) = value.as_atom()
            && let Some(origin) = self.nested_binding_sources.get(source).cloned()
        {
            self.nested_binding_sources
                .insert(destination.to_owned(), origin);
            return;
        }
        let Some(values) = value.as_list() else {
            return;
        };
        let Some(id) = values.first().and_then(SExpr::qualified_call_id) else {
            return;
        };
        let Some(case) = self.lexical_owners.qualified_call_case(id).cloned() else {
            return;
        };
        let TypeTerm::Application { owner, arguments } = actual else {
            return;
        };
        if owner != &case.owner.declaration {
            return;
        }
        let Some(generic) = self.generic_owner_for(&case.owner).cloned() else {
            return;
        };
        let Some(case_name) = self.local_types.case_name(&case, self.forms) else {
            return;
        };
        let Some(field_names) = self.local_types.case_field_names(&case, self.forms) else {
            return;
        };
        let field_arguments = arguments.iter().cloned().map(Some).collect::<Vec<_>>();
        for (index, argument) in values.iter().skip(1).enumerate() {
            let Some(source) = argument.as_atom() else {
                continue;
            };
            let Some(field_name) = field_names.get(index) else {
                continue;
            };
            let Some(field) = generic
                .fields
                .iter()
                .find(|field| field.constructor == case_name && field.field == *field_name)
            else {
                continue;
            };
            let Some(TypeTerm::Application { .. }) =
                self.instantiate_field(&field.ty, &generic, &field_arguments)
            else {
                continue;
            };
            self.nested_binding_sources
                .insert(source.to_owned(), (destination.to_owned(), vec![index]));
        }
    }

    fn resolve_annotation(&mut self, ann: &TypeAnnotation) -> Option<TypeTerm> {
        if let Some(application) = ann.application.as_deref() {
            return self.resolve_type_reference(application);
        }
        if let Some(builtin) = BuiltinDtsType::parse(&ann.name) {
            return Some(TypeTerm::Builtin(builtin));
        }
        if let Some(owner) = self.owner_named(&ann.name) {
            return Some(TypeTerm::Nominal(owner.declaration));
        }
        if let Some(generic) = self.generic_owner_named(&ann.name) {
            self.diagnostics.push(diagnostic(
                format!(
                    "generic owner `{}` needs all {} type arguments in this bind",
                    generic.name,
                    generic.parameter_names.len()
                ),
                ann.span,
                Some("write a complete typed bind such as `(:Owner :number)`".into()),
            ));
        }
        None
    }

    fn resolve_type_reference(&mut self, reference: &TypeReference) -> Option<TypeTerm> {
        if reference.name == "function"
            && reference.is_application
            && reference.arguments.len() == 2
        {
            let arguments = reference.arguments[0]
                .arguments
                .iter()
                .map(|arg| self.resolve_type_reference(arg))
                .collect::<Option<Vec<_>>>()?;
            let result = self.resolve_type_reference(&reference.arguments[1])?;
            return Some(TypeTerm::Function {
                arguments,
                result: Box::new(result),
            });
        }
        if !reference.is_application {
            if let Some(builtin) = BuiltinDtsType::parse(&reference.name) {
                if matches!(builtin, BuiltinDtsType::Void | BuiltinDtsType::Promise) {
                    self.diagnostics.push(diagnostic(
                        format!(
                            "type argument `:{}` is not supported for local ADT construction",
                            reference.name
                        ),
                        reference.span,
                        None,
                    ));
                    return None;
                }
                return Some(TypeTerm::Builtin(builtin));
            }
            if let Some(generic) = self.generic_owner_named(&reference.name) {
                self.diagnostics.push(diagnostic(
                    format!("generic owner `{}` must be fully applied", generic.name),
                    reference.span,
                    None,
                ));
                return None;
            }
            if let Some(owner) = self.owner_named(&reference.name) {
                return Some(TypeTerm::Nominal(owner.declaration));
            }
            self.diagnostics.push(diagnostic(
                format!(
                    "unknown type argument `:{}` in local ADT application",
                    reference.name
                ),
                reference.name_span,
                None,
            ));
            return None;
        }

        let Some(generic) = self.generic_owner_named(&reference.name).cloned() else {
            self.diagnostics.push(diagnostic(
                format!(
                    "type application `:{}` does not name a local parameterized owner",
                    reference.name
                ),
                reference.name_span,
                None,
            ));
            return None;
        };
        if reference.arguments.len() != generic.parameter_names.len() {
            self.diagnostics.push(diagnostic(
                format!(
                    "type application `{}` expects {} arguments, got {}",
                    generic.name,
                    generic.parameter_names.len(),
                    reference.arguments.len()
                ),
                reference.span,
                None,
            ));
            return None;
        }
        let arguments = reference
            .arguments
            .iter()
            .map(|argument| self.resolve_type_reference(argument))
            .collect::<Option<Vec<_>>>()?;
        Some(TypeTerm::Application {
            owner: generic.owner.declaration,
            arguments,
        })
    }

    fn check_expr(&mut self, expr: &SExpr, expected: Option<&TypeTerm>) {
        let _ = self.infer_expr(expr, expected);
    }

    /// Check uses in arms without projecting an applied proof. Pattern names
    /// shadow incoming bindings even when the subject cannot be proved.
    fn check_unproved_match_arms(&mut self, clauses: &[MatchClause]) {
        let mut incoming = self.facts.clone();
        let mut incoming_finite = self.finite_number_bindings.clone();
        let helper_results = self.helper_results.clone();
        let trusted = self.trusted_formal_names.clone();
        let selected = self.selected_arm_bindings.clone();
        let stale = self.stale_selected_arm_bindings.clone();
        let sources = self.nested_binding_sources.clone();
        let mut effectful = false;
        for clause in clauses {
            self.facts = incoming.clone();
            self.finite_number_bindings = incoming_finite.clone();
            self.helper_results = helper_results.clone();
            self.trusted_formal_names = trusted.clone();
            self.selected_arm_bindings = selected.clone();
            self.stale_selected_arm_bindings = stale.clone();
            self.nested_binding_sources = sources.clone();
            let mut names = Vec::new();
            pattern_bindings(&clause.pattern, &mut names);
            for name in names {
                self.facts.remove(&name);
                self.finite_number_bindings.remove(&name);
                self.helper_results.remove(&name);
                self.trusted_formal_names.remove(&name);
                self.selected_arm_bindings.remove(&name);
                self.stale_selected_arm_bindings.remove(&name);
                self.nested_binding_sources.remove(&name);
            }
            if let Some(guard) = &clause.guard {
                self.check_expr(guard, None);
                if self.has_opaque_call(guard) {
                    self.clear_invalidated_facts_after(guard);
                    incoming.retain(|name, term| self.facts.get(name) == Some(term));
                    incoming_finite.retain(|name| self.finite_number_bindings.contains(name));
                    effectful = true;
                }
            }
            for expression in &clause.body {
                self.check_expr(expression, None);
                if self.has_opaque_call(expression) {
                    self.clear_invalidated_facts_after(expression);
                    effectful = true;
                }
            }
        }
        self.facts = incoming;
        self.finite_number_bindings = incoming_finite;
        self.helper_results = helper_results;
        self.trusted_formal_names = trusted;
        self.selected_arm_bindings = selected;
        self.stale_selected_arm_bindings = stale;
        self.nested_binding_sources = sources;
        if effectful {
            self.clear_invalidated_facts();
            self.selected_arm_bindings.clear();
            self.stale_selected_arm_bindings.clear();
        }
    }

    fn check_invalidated_helper_match_arms(&mut self, clauses: &[MatchClause]) {
        let facts = self.facts.clone();
        let finite_number_bindings = self.finite_number_bindings.clone();
        let helper_results = self.helper_results.clone();
        let trusted = self.trusted_formal_names.clone();
        let selected = self.selected_arm_bindings.clone();
        let stale = self.stale_selected_arm_bindings.clone();
        for clause in clauses {
            self.facts = facts.clone();
            self.finite_number_bindings = finite_number_bindings.clone();
            self.helper_results = helper_results.clone();
            self.trusted_formal_names = trusted.clone();
            self.selected_arm_bindings = selected.clone();
            self.stale_selected_arm_bindings = stale.clone();
            let mut names = Vec::new();
            pattern_bindings(&clause.pattern, &mut names);
            for name in names {
                self.facts.remove(&name);
                self.finite_number_bindings.remove(&name);
                self.helper_results.remove(&name);
                self.trusted_formal_names.remove(&name);
                self.selected_arm_bindings.insert(name.clone());
                self.helper_results.insert(name.clone());
                self.stale_selected_arm_bindings.insert(name);
            }
            if let Some(guard) = &clause.guard {
                self.check_expr(guard, None);
            }
            for expression in &clause.body {
                self.check_expr(expression, None);
            }
        }
        self.facts = facts;
        self.finite_number_bindings = finite_number_bindings;
        self.helper_results = helper_results;
        self.trusted_formal_names = trusted;
        self.selected_arm_bindings = selected;
        self.stale_selected_arm_bindings = stale;
    }

    fn has_generic_pattern(&self, clauses: &[MatchClause]) -> bool {
        clauses.iter().any(|clause| {
            let Pattern::QualifiedConstructor {
                occurrence: Some(occurrence),
                ..
            } = &clause.pattern
            else {
                return false;
            };
            self.lexical_owners
                .qualified_pattern_case(*occurrence)
                .is_some_and(|case| self.generic_owner_for(&case.owner).is_some())
        })
    }

    fn only_fallback_since(&self, count: usize) -> bool {
        self.diagnostics[count..]
            .iter()
            .all(|diagnostic| diagnostic.message == UNPROVED_GENERIC_FALLBACK)
    }

    /// Generic patterns identify the policy to check, never the subject's
    /// owner. The caller must first consult the independent owner proof.
    fn require_unproved_generic_fallback(
        &mut self,
        clauses: &[MatchClause],
        span: Span,
        explicit_any: bool,
    ) {
        let has_fallback = clauses.iter().any(|clause| {
            clause.guard.is_none()
                && matches!(
                    clause.pattern,
                    Pattern::Wildcard(_) | Pattern::Binding { .. }
                )
        });
        if self.has_generic_pattern(clauses) && !has_fallback && !explicit_any {
            self.diagnostics.push(diagnostic(
                UNPROVED_GENERIC_FALLBACK.into(),
                span,
                Some("add an unguarded wildcard `_` or binding clause".into()),
            ));
        }
    }

    fn infer_match(
        &mut self,
        target: &SExpr,
        clauses: &[MatchClause],
        span: Span,
        expected: Option<&TypeTerm>,
    ) -> Option<TypeTerm> {
        let occurrence_ids = clauses
            .iter()
            .map(|clause| match &clause.pattern {
                Pattern::QualifiedConstructor { occurrence, .. } => *occurrence,
                _ => None,
            })
            .collect::<Vec<_>>();
        let matching_observation = self.observations.iter().find(|observation| {
            occurrence_ids.iter().any(Option::is_some)
                && observation.pattern_occurrences == occurrence_ids
        });
        // The explicit :any formal already has its own source diagnostic.
        let explicit_any = matching_observation
            .is_some_and(|observation| observation.explicit_any_diagnostic.is_some());
        let observed = matching_observation
            .filter(|observation| matches!(observation.proof, SubjectProof::Proven { .. }));
        // Matching can use the frozen outer identity even when a referenced
        // child is stale. Projection below checks each selected field.
        let subject_term = if self.binding_has_stale_referents(target) {
            target
                .as_atom()
                .and_then(|name| self.facts.get(name))
                .cloned()
        } else {
            self.infer_expr(target, None)
        };
        // An authenticated monomorphic owner needs no type arguments. An
        // applied owner still requires independently checked argument evidence.
        let subject_term = subject_term.or_else(|| {
            if !matches!(expected, Some(TypeTerm::Application { .. }))
                || !expected.is_some_and(|term| self.is_complete(term))
            {
                return None;
            }
            let SubjectProof::Proven { owner, .. } = &observed?.proof else {
                return None;
            };
            self.generic_owner_for(owner)
                .is_none()
                .then(|| TypeTerm::Nominal(owner.declaration.clone()))
        });
        // An owner observation alone cannot supply applied field evidence.
        // Still check the actual uses in every arm after an opaque effect.
        if !matches!(
            &subject_term,
            Some(TypeTerm::Application { .. } | TypeTerm::Nominal(_))
        ) {
            // Owner membership can survive loss of payload evidence. In that
            // case the independent observation already checks coverage.
            if observed.is_none() {
                self.require_unproved_generic_fallback(clauses, span, explicit_any);
            }
            if target
                .as_atom()
                .is_some_and(|name| self.helper_results.contains(name))
            {
                self.check_invalidated_helper_match_arms(clauses);
            } else {
                self.check_unproved_match_arms(clauses);
            }
            return None;
        }
        let downgraded_for_guard = self.observations.iter().any(|observation| {
            observation.pattern_occurrences == occurrence_ids
                && matches!(
                    observation.proof,
                    SubjectProof::Unproved(UnprovedReason::EffectfulGuard)
                )
        });
        let applied_observation = if matches!(&subject_term, Some(TypeTerm::Application { .. }))
            && observed.is_none()
            && (self.contains_imported_call(target)
                || target.as_atom().is_some_and(|name| {
                    !self.unproved_formals.contains(name)
                        && self.facts.contains_key(name)
                        && (downgraded_for_guard
                            || self.nested_binding_sources.contains_key(name)
                            || self.helper_results.contains(name)
                            || self
                                .facts
                                .get(name)
                                .is_some_and(|term| self.is_frozen_owner_instance(term)))
                        && !self
                            .invalidated_nested_paths
                            .contains(&(name.to_owned(), Vec::new()))
                })) {
            let Some(TypeTerm::Application { owner, .. }) = subject_term.as_ref() else {
                self.check_unproved_match_arms(clauses);
                return None;
            };
            let Some(generic) = self.generic_owner_by_id(owner) else {
                self.check_unproved_match_arms(clauses);
                return None;
            };
            let form = SurfaceForm::Match {
                target: target.clone(),
                clauses: clauses.to_vec(),
                span,
            };
            super::match_subject::observe_checked_applied_match(
                &form,
                &generic.owner,
                self.forms,
                self.collected,
            )
        } else {
            None
        };
        let formal_observation = if matches!(&subject_term, Some(TypeTerm::Application { .. }))
            && observed.is_none()
            && applied_observation.is_none()
            && target
                .as_atom()
                .is_some_and(|name| self.trusted_formal_names.contains(name))
        {
            let Some(TypeTerm::Application { owner, .. }) = subject_term.as_ref() else {
                self.check_unproved_match_arms(clauses);
                return None;
            };
            let Some(generic) = self.generic_owner_by_id(owner) else {
                self.check_unproved_match_arms(clauses);
                return None;
            };
            let form = SurfaceForm::Match {
                target: target.clone(),
                clauses: clauses.to_vec(),
                span,
            };
            super::match_subject::observe_checked_formal_match(
                &form,
                &generic.owner,
                self.forms,
                self.collected,
            )
        } else {
            None
        };
        let observation = observed
            .or(applied_observation.as_ref())
            .or(formal_observation.as_ref());
        let Some(observation) = observation else {
            self.require_unproved_generic_fallback(clauses, span, explicit_any);
            self.check_unproved_match_arms(clauses);
            return None;
        };
        for checked_observation in [applied_observation.as_ref(), formal_observation.as_ref()]
            .into_iter()
            .flatten()
        {
            self.diagnostics
                .extend(checked_observation.pending_diagnostics.clone());
        }
        if !observation.missing.is_empty() || observation.wrong_owner.is_some() {
            self.check_unproved_match_arms(clauses);
            return None;
        }
        let SubjectProof::Proven { owner, .. } = &observation.proof else {
            self.check_unproved_match_arms(clauses);
            return None;
        };
        let Some(applied_subject) = subject_term else {
            self.check_unproved_match_arms(clauses);
            return None;
        };
        let subject_matches = match &applied_subject {
            TypeTerm::Application {
                owner: applied_owner,
                arguments,
            } => {
                *applied_owner == owner.declaration
                    && arguments.iter().all(|argument| self.is_complete(argument))
            }
            TypeTerm::Nominal(nominal) => *nominal == owner.declaration,
            _ => false,
        };
        if !subject_matches {
            self.check_unproved_match_arms(clauses);
            return None;
        }
        if target
            .as_atom()
            .is_some_and(|name| self.unproved_formals.contains(name))
        {
            self.check_unproved_match_arms(clauses);
            return None;
        }

        let (source_key, source_base_path) = self.nested_source_context(target, span);
        let nested_coverage = self.nested_pattern_gaps(clauses, &applied_subject, span);
        if !nested_coverage.is_empty() {
            self.diagnostics.extend(nested_coverage);
            return None;
        }
        let mut saved_facts = self.facts.clone();
        let mut saved_finite_number_bindings = self.finite_number_bindings.clone();
        let saved_helper_results = self.helper_results.clone();
        let saved_trusted = self.trusted_formal_names.clone();
        let saved_selected_arm_bindings = self.selected_arm_bindings.clone();
        let saved_stale_selected_arm_bindings = self.stale_selected_arm_bindings.clone();
        let saved_nested_binding_sources = self.nested_binding_sources.clone();
        // Only failed guards can carry effects into a later alternative.
        // Body effects are accumulated separately for the match exit.
        let mut incoming_invalidations = self.invalidated_nested_paths.clone();
        let mut exit_invalidations = incoming_invalidations.clone();
        let mut joined = None;
        let mut invalidates_after_match = false;
        let mut unproved_normal_arm = false;
        let mut unknown_normal_result = false;
        let mut unknown_results_are_arithmetic = true;
        for clause in clauses {
            let admitted_pattern = match &clause.pattern {
                Pattern::QualifiedConstructor {
                    occurrence: Some(occurrence),
                    ..
                } => self
                    .lexical_owners
                    .qualified_pattern_case(*occurrence)
                    .is_some_and(|case| case.owner == *owner),
                Pattern::Wildcard(_) | Pattern::Binding { .. } => {
                    matches!(expected, Some(TypeTerm::Application { .. }))
                }
                _ => false,
            };
            if !admitted_pattern {
                self.facts = saved_facts.clone();
                self.finite_number_bindings = saved_finite_number_bindings.clone();
                self.helper_results = saved_helper_results.clone();
                self.trusted_formal_names = saved_trusted.clone();
                self.selected_arm_bindings = saved_selected_arm_bindings.clone();
                self.stale_selected_arm_bindings = saved_stale_selected_arm_bindings.clone();
                self.nested_binding_sources = saved_nested_binding_sources.clone();
                self.invalidated_nested_paths = incoming_invalidations.clone();
                if let Some(guard) = &clause.guard {
                    self.check_expr(guard, None);
                    if self.has_opaque_call(guard) {
                        self.clear_invalidated_facts_after(guard);
                        saved_facts.retain(|name, term| self.facts.get(name) == Some(term));
                        saved_finite_number_bindings
                            .retain(|name| self.finite_number_bindings.contains(name));
                        incoming_invalidations = self.invalidated_nested_paths.clone();
                        invalidates_after_match = true;
                    }
                }
                for expression in &clause.body {
                    unproved_normal_arm |= normal_outcome(expression);
                    self.check_expr(expression, None);
                    if self.has_opaque_call(expression) {
                        invalidates_after_match = true;
                        self.clear_invalidated_facts_after(expression);
                    }
                }
                exit_invalidations.extend(self.invalidated_nested_paths.iter().cloned());
                continue;
            }
            self.facts = saved_facts.clone();
            self.finite_number_bindings = saved_finite_number_bindings.clone();
            self.helper_results = saved_helper_results.clone();
            self.trusted_formal_names = saved_trusted.clone();
            self.selected_arm_bindings = saved_selected_arm_bindings.clone();
            self.stale_selected_arm_bindings = saved_stale_selected_arm_bindings.clone();
            self.nested_binding_sources = saved_nested_binding_sources.clone();
            self.invalidated_nested_paths = incoming_invalidations.clone();
            let stale_nested_path = self.nested_path_is_invalidated(&source_key, &source_base_path);
            // A pattern shadows incoming bindings even when a field has no
            // projectable evidence.
            let mut names = Vec::new();
            pattern_bindings(&clause.pattern, &mut names);
            for name in names {
                self.facts.remove(&name);
                self.helper_results.remove(&name);
                self.trusted_formal_names.remove(&name);
                self.selected_arm_bindings.remove(&name);
                self.stale_selected_arm_bindings.remove(&name);
                self.nested_binding_sources.remove(&name);
            }
            if let Pattern::Binding { name, .. } = &clause.pattern {
                if !stale_nested_path && !self.binding_has_stale_referents(target) {
                    self.facts.insert(name.clone(), applied_subject.clone());
                    self.finite_number_bindings.remove(name);
                    self.nested_binding_sources
                        .insert(name.clone(), (source_key.clone(), source_base_path.clone()));
                }
            } else if !matches!(applied_subject, TypeTerm::Nominal(_)) {
                self.project_pattern_bindings(
                    &clause.pattern,
                    &applied_subject,
                    &source_key,
                    &source_base_path,
                    stale_nested_path,
                );
            }
            if let Some(guard) = &clause.guard {
                let captured_scalars = self
                    .selected_arm_bindings
                    .iter()
                    .filter_map(|name| {
                        self.facts.get(name).and_then(|term| {
                            matches!(term, TypeTerm::Builtin(_))
                                .then(|| (name.clone(), term.clone()))
                        })
                    })
                    .collect::<Vec<_>>();
                self.check_expr(guard, None);
                if self.has_opaque_call(guard) {
                    let statement_body_already_invalidated = guard
                        .as_list()
                        .and_then(|values| values.first())
                        .and_then(SExpr::as_form_head)
                        .is_some_and(|head| matches!(head, "do" | "if" | "cond" | "match"));
                    if !statement_body_already_invalidated {
                        self.clear_invalidated_facts_after(guard);
                    }
                    if self.is_frozen_owner_instance(&applied_subject) {
                        for path in self.frozen_reference_paths(&applied_subject) {
                            let mut full_path = source_base_path.clone();
                            full_path.extend(path);
                            self.invalidated_nested_paths
                                .insert((source_key.clone(), full_path));
                        }
                    } else {
                        self.invalidated_nested_paths
                            .insert((source_key.clone(), source_base_path.clone()));
                    }
                    // A failed guard can reach every later clause. Keep only
                    // the incoming bindings whose proofs survived its effect.
                    saved_facts.retain(|name, term| self.facts.get(name) == Some(term));
                    saved_finite_number_bindings
                        .retain(|name| self.finite_number_bindings.contains(name));
                    self.facts.extend(captured_scalars);
                    incoming_invalidations = self.invalidated_nested_paths.clone();
                    invalidates_after_match = true;
                }
            }
            let mut reachable = true;
            for (index, expression) in clause.body.iter().enumerate() {
                let result =
                    if reachable && index + 1 == clause.body.len() && normal_outcome(expression) {
                        self.infer_expr(expression, expected)
                    } else {
                        self.check_expr(expression, None);
                        None
                    };
                if reachable
                    && index + 1 == clause.body.len()
                    && normal_outcome(expression)
                    && result.is_none()
                {
                    unknown_normal_result = true;
                    unknown_results_are_arithmetic &= is_numeric_operation(expression);
                }
                if self.has_opaque_call(expression) {
                    invalidates_after_match = true;
                    self.clear_invalidated_facts_after(expression);
                }
                if let Some(result) = result {
                    if let Some(previous) = &joined {
                        joined = merge_type_terms(previous, &result);
                    } else {
                        joined = Some(result);
                    }
                }
                reachable &= normal_outcome(expression);
            }
            exit_invalidations.extend(self.invalidated_nested_paths.iter().cloned());
        }
        self.invalidated_nested_paths = exit_invalidations;
        self.facts = saved_facts;
        self.finite_number_bindings = saved_finite_number_bindings;
        self.helper_results = saved_helper_results;
        self.trusted_formal_names = saved_trusted;
        self.selected_arm_bindings = saved_selected_arm_bindings;
        self.stale_selected_arm_bindings = saved_stale_selected_arm_bindings;
        self.nested_binding_sources = saved_nested_binding_sources;
        if invalidates_after_match {
            self.clear_invalidated_facts();
            self.selected_arm_bindings.clear();
            self.stale_selected_arm_bindings.clear();
        }
        if unproved_normal_arm || unknown_normal_result {
            if !unproved_normal_arm
                && unknown_normal_result
                && unknown_results_are_arithmetic
                && expected == Some(&TypeTerm::Builtin(BuiltinDtsType::Number))
            {
                self.runtime_assertion_matches.push(span);
            }
            return None;
        }
        joined.filter(|term| {
            !matches!(term, TypeTerm::Application { .. })
                || expected.is_some_and(|context| self.is_complete(context) && context == term)
        })
    }

    /// Check a monomorphic closure in its own scope. Its body is checked now,
    /// but its effects occur only when the closure is called.
    fn infer_inline_function(
        &mut self,
        params: &[crate::ast::surface::ParamShape],
        body: &[SExpr],
        expected: Option<&TypeTerm>,
        result_override: Option<&TypeTerm>,
        span: Span,
    ) -> Option<TypeTerm> {
        let expected_function = match expected {
            Some(TypeTerm::Function { arguments, result }) => Some((arguments, result.as_ref())),
            Some(TypeTerm::Builtin(BuiltinDtsType::Any)) | None => None,
            Some(other) => {
                self.diagnostics.push(diagnostic(
                    format!("function does not match expected {}", self.term_name(other)),
                    span,
                    None,
                ));
                return None;
            }
        };
        if expected_function.is_some_and(|(arguments, _)| arguments.len() != params.len()) {
            self.diagnostics.push(diagnostic(
                "callback has the wrong positional arity".into(),
                span,
                None,
            ));
            return None;
        }
        let generic = self.current_generic.clone();
        let parameters = generic
            .as_ref()
            .and_then(|name| self.generic_functions.get(name))
            .cloned()
            .unwrap_or_default();
        let mut arguments = Vec::new();
        let mut names = Vec::new();
        for (index, shape) in params.iter().enumerate() {
            let crate::ast::surface::ParamShape::Simple(parameter) = shape else {
                self.diagnostics.push(diagnostic(
                    "typed callbacks require simple positional parameters".into(),
                    span,
                    None,
                ));
                return None;
            };
            if parameter.is_rest || parameter.default_value.is_some() {
                self.diagnostics.push(diagnostic(
                    "typed callbacks do not support rest or default parameters".into(),
                    span,
                    None,
                ));
                return None;
            }
            let term = if let Some(owner) = generic.as_deref() {
                self.resolve_callable_annotation(&parameter.type_ann, owner, &parameters)
            } else {
                self.resolve_annotation(&parameter.type_ann)
            }?;
            if let Some((expected_args, _)) = expected_function {
                self.check_expected(
                    term.clone(),
                    expected_args.get(index),
                    parameter.type_ann.span,
                )?;
            }
            arguments.push(term);
            names.push(parameter.name.clone());
        }
        let saved_facts = self.facts.clone();
        let saved_finite_number_bindings = self.finite_number_bindings.clone();
        let saved_helper_results = self.helper_results.clone();
        let saved_unproved = self.unproved_formals.clone();
        let saved_trusted = self.trusted_formal_names.clone();
        let saved_selected = self.selected_arm_bindings.clone();
        let saved_stale = self.stale_selected_arm_bindings.clone();
        let saved_sources = self.nested_binding_sources.clone();
        let saved_invalidations = self.invalidated_nested_paths.clone();
        let saved_inferring_argument = self.inferring_callable_argument;
        self.inferring_callable_argument = true;
        // The closure may run after an opaque call or a write through a
        // captured alias. Only stable outer facts are available in its body.
        self.clear_facts_preserving_frozen();
        // A returned closure in a generic definition is checked for the
        // definition's rigid parameters. Its caller must separately establish
        // scalar capture lifetime. Ordinary opaque invalidation still applies
        // inside the body and everywhere outside this proof.
        if self.proving_returned_closure
            && !saved_inferring_argument
            && matches!(expected, Some(TypeTerm::Function { .. }))
            && let Some(owner) = self.current_generic.as_ref()
        {
            for (name, term) in &saved_facts {
                if matches!(term, TypeTerm::CallableParameter { owner: actual, .. } if actual == owner)
                {
                    self.facts.insert(name.clone(), term.clone());
                }
            }
        }
        for (name, term) in names.iter().zip(&arguments) {
            self.facts.insert(name.clone(), term.clone());
            self.finite_number_bindings.remove(name);
            self.helper_results.remove(name);
            self.unproved_formals.remove(name);
            self.trusted_formal_names.insert(name.clone());
            self.selected_arm_bindings.remove(name);
            self.stale_selected_arm_bindings.remove(name);
            self.nested_binding_sources.remove(name);
        }
        let result_context = expected_function
            .map(|(_, result)| result)
            .or(result_override);
        let mut result = None;
        for (index, expression) in body.iter().enumerate() {
            if let Some(context) = result_context {
                self.check_explicit_returns_without_effects(expression, context);
            } else if is_return_expression(expression) {
                self.diagnostics.push(diagnostic(
                    "callback with explicit returns requires a known result type".into(),
                    expression.span(),
                    None,
                ));
            }
            if index + 1 == body.len() && normal_outcome(expression) {
                result = self.infer_expr(expression, result_context);
            } else {
                self.check_expr(expression, None);
                if self.has_opaque_call(expression) {
                    self.clear_invalidated_facts_after(expression);
                }
            }
        }
        self.facts = saved_facts;
        self.finite_number_bindings = saved_finite_number_bindings;
        self.helper_results = saved_helper_results;
        self.unproved_formals = saved_unproved;
        self.trusted_formal_names = saved_trusted;
        self.selected_arm_bindings = saved_selected;
        self.stale_selected_arm_bindings = saved_stale;
        self.nested_binding_sources = saved_sources;
        self.invalidated_nested_paths = saved_invalidations;
        self.inferring_callable_argument = saved_inferring_argument;
        let result = result.or_else(|| {
            // An always-throwing body can satisfy an explicitly known result.
            body.last()
                .filter(|last| !normal_outcome(last))
                .and(result_context.cloned())
        })?;
        Some(TypeTerm::Function {
            arguments,
            result: Box::new(result),
        })
    }

    fn infer_named_callback(
        &mut self,
        callback: &str,
        inputs: &[TypeTerm],
        output: &TypeTerm,
        caller: &str,
        caller_slots: &[Option<TypeTerm>],
        span: Span,
    ) -> Option<TypeTerm> {
        let signature = self.signatures.get(callback)?.clone();
        let actual_inputs = signature
            .arguments
            .into_iter()
            .collect::<Option<Vec<_>>>()?;
        let actual_output = signature.returns?;
        let mut slots = vec![None; self.generic_functions.get(callback)?.len()];
        if actual_inputs.len() != inputs.len() {
            self.diagnostics.push(diagnostic(
                "callback has the wrong positional arity".into(),
                span,
                None,
            ));
            return None;
        }
        for (actual, formal) in actual_inputs.iter().zip(inputs) {
            if let Some(context) = substitute_callable(formal, caller, caller_slots)
                && !unify_callable(actual, &context, callback, &mut slots)
            {
                self.diagnostics.push(diagnostic(
                    format!("parametric callback `{callback}` has an incompatible input"),
                    span,
                    None,
                ));
                return None;
            }
        }
        if let Some(context) = substitute_callable(output, caller, caller_slots)
            && !unify_callable(&actual_output, &context, callback, &mut slots)
        {
            self.diagnostics.push(diagnostic(
                format!("parametric callback `{callback}` has an incompatible result"),
                span,
                None,
            ));
            return None;
        }
        let arguments = actual_inputs
            .iter()
            .map(|term| substitute_callable(term, callback, &slots))
            .collect::<Option<Vec<_>>>();
        let result = substitute_callable(&actual_output, callback, &slots);
        if matches!(actual_output, TypeTerm::Function { .. })
            && slots.iter().flatten().any(|term| !is_stable_scalar(term))
        {
            self.diagnostics.push(diagnostic(
                format!("returned closure of `{callback}` requires stable scalar capture evidence"),
                span,
                None,
            ));
            return None;
        }
        match (arguments, result) {
            (Some(arguments), Some(result)) if slots.iter().all(Option::is_some) => {
                Some(TypeTerm::Function {
                    arguments,
                    result: Box::new(result),
                })
            }
            _ => None,
        }
    }

    fn callback_conflict_diagnostic(
        &self,
        name: &str,
        slot: usize,
        substitutions: &[Option<TypeTerm>],
        origins: &[Option<(String, Span)>],
        argument: (usize, Span),
        actual: &TypeTerm,
    ) -> Option<Diagnostic> {
        let (origin, origin_span) = origins.get(slot)?.as_ref()?;
        let previous = substitutions.get(slot)?.as_ref()?;
        let parameter = self.generic_functions.get(name)?.get(slot)?;
        let (index, span) = argument;
        Some(diagnostic(
            format!(
                "type parameter `{parameter}` of `{name}` has conflicting types: {origin} at {}:{} is {}, argument {} at {}:{} is {}",
                origin_span.start.line,
                origin_span.start.column,
                self.term_name(previous),
                index + 1,
                span.start.line,
                span.start.column,
                self.term_name(actual)
            ),
            span,
            None,
        ))
    }

    fn callback_result_origin(
        &self,
        name: &str,
        result: &TypeTerm,
        substitutions: &[Option<TypeTerm>],
        origins: &[Option<(String, Span)>],
        argument: usize,
        body: &[SExpr],
    ) -> Option<CallbackResultOrigin> {
        let slots = self
            .generic_functions
            .get(name)?
            .iter()
            .enumerate()
            .filter_map(|(slot, parameter)| {
                let rigid = TypeTerm::CallableParameter {
                    owner: name.to_owned(),
                    slot,
                };
                if !term_contains(result, &rigid) {
                    return None;
                }
                let term = substitutions.get(slot)?.as_ref()?.clone();
                let (origin, span) = origins.get(slot)?.as_ref()?;
                Some((parameter.clone(), term, origin.clone(), *span))
            })
            .collect::<Vec<_>>();
        if slots.is_empty() {
            return None;
        }
        let mut spans = Vec::new();
        if let Some(last) = body.last() {
            self.callback_result_spans(last, &mut spans);
        }
        Some(CallbackResultOrigin {
            argument,
            spans,
            slots,
        })
    }

    // Only result positions can explain a callback result conflict. Do not
    // attach these origins to errors in arguments of arbitrary operations.
    fn callback_result_spans(&self, expression: &SExpr, spans: &mut Vec<Span>) {
        spans.push(expression.span());
        let Some(values) = expression.as_list() else {
            return;
        };
        if self.is_generic_call(expression) {
            for field in values.iter().skip(1) {
                self.callback_result_spans(field, spans);
            }
            return;
        }
        match values.first().and_then(SExpr::as_form_head) {
            Some("do" | "return") => {
                if let Some(last) = values.last() {
                    self.callback_result_spans(last, spans);
                }
            }
            Some("if" | "?") => {
                for branch in values.iter().skip(2).take(2) {
                    self.callback_result_spans(branch, spans);
                }
            }
            Some("cond") => {
                for branch in values
                    .iter()
                    .skip(1)
                    .filter_map(SExpr::as_list)
                    .filter_map(|clause| clause.get(1))
                {
                    self.callback_result_spans(branch, spans);
                }
            }
            Some("match") => {
                if let Some(SurfaceForm::Match { clauses, .. }) =
                    crate::classifier::classify_nested_statement(expression)
                {
                    for branch in clauses.iter().filter_map(|clause| clause.body.last()) {
                        self.callback_result_spans(branch, spans);
                    }
                }
            }
            _ => {}
        }
    }

    fn infer_generic_call(
        &mut self,
        name: &str,
        actuals: &[SExpr],
        expected: Option<&TypeTerm>,
        span: Span,
    ) -> Option<TypeTerm> {
        if let Some(current) = self.current_generic.as_deref()
            && current != name
            && generic_reaches(
                self.forms,
                &self.generic_functions,
                name,
                current,
                &mut std::collections::HashSet::new(),
            )
        {
            self.diagnostics.push(diagnostic(format!("mutually recursive parametric functions `{current}` and `{name}` are unsupported"), span, None));
            return None;
        }
        let signature = self.signatures.get(name)?.clone();
        if signature.arguments.len() != actuals.len() {
            self.diagnostics.push(diagnostic(
                format!(
                    "parametric function `{name}` expects {} arguments, got {}",
                    signature.arguments.len(),
                    actuals.len()
                ),
                span,
                None,
            ));
            return None;
        }
        let mut substitutions = vec![None; self.generic_functions.get(name)?.len()];
        let mut origins: Vec<Option<(String, Span)>> = vec![None; substitutions.len()];
        let result = signature.returns?;
        if let Some(expected) = expected
            && expected != &TypeTerm::Builtin(BuiltinDtsType::Any)
            && !unify_callable(&result, expected, name, &mut substitutions)
        {
            self.diagnostics.push(diagnostic(
                format!("result of `{name}` conflicts with its expected type"),
                span,
                None,
            ));
            return None;
        }
        for (slot, value) in substitutions.iter().enumerate() {
            if value.is_some() {
                origins[slot] = Some((
                    "result context".into(),
                    self.expected_origin.unwrap_or(span),
                ));
            }
        }
        let mut pending = Vec::new();
        let mut named_callbacks = Vec::new();
        let mut earlier_mutable = Vec::new();
        for (index, (actual, formal)) in actuals.iter().zip(&signature.arguments).enumerate() {
            if self.imported_names.contains(name) && self.contains_unproved_source(actual) {
                self.diagnostics.push(diagnostic(
                    format!(
                        "argument {} to `{name}` has no checked type evidence",
                        index + 1
                    ),
                    actual.span(),
                    None,
                ));
                return None;
            }
            if self.has_opaque_call(actual) {
                for previous in &earlier_mutable {
                    self.diagnostics.push(diagnostic(
                        format!("argument to `{name}` may be mutated by a later argument before function entry"),
                        *previous,
                        None,
                    ));
                }
            }
            let formal = formal.as_ref()?;
            if matches!(formal, TypeTerm::Function { .. })
                && actual.name_res() == NameRes::BindingRef
                && actual.as_atom().is_some_and(|callback| {
                    self.generic_functions.contains_key(callback)
                        && !self.facts.contains_key(callback)
                })
            {
                // A named function reference is evaluated without invoking
                // it. Its instance can depend on later argument evidence.
                named_callbacks.push(index);
                continue;
            }
            let context = substitute_callable(formal, name, &substitutions);
            // Simple values already have evidence. Compare their resolved types
            // before passing context into the ordinary expression checker.
            let known = self
                .literal_type(actual)
                .map(TypeTerm::Builtin)
                .or_else(|| {
                    actual
                        .as_atom()
                        .and_then(|binding| self.facts.get(binding))
                        .cloned()
                });
            if let Some(known) = known.as_ref()
                && context != Some(TypeTerm::Builtin(BuiltinDtsType::Any))
                && let Some(slot) = callable_conflict(formal, known, name, &substitutions)
                && let Some((origin, origin_span)) = origins.get(slot).and_then(Option::as_ref)
            {
                let parameter = &self.generic_functions[name][slot];
                self.diagnostics.push(diagnostic(
                    format!("type parameter `{parameter}` of `{name}` has conflicting types: {origin} at {}:{} is {}, argument {} at {}:{} is {}",
                        origin_span.start.line, origin_span.start.column,
                        self.term_name(substitutions[slot].as_ref()?),
                        index + 1, actual.span().start.line, actual.span().start.column, self.term_name(known)),
                    actual.span(), None));
                return None;
            }
            // Check explicitly annotated callback inputs and simple results
            // against the original parameter relationships before substituting
            // them away, so conflicts retain both sources of evidence.
            if let TypeTerm::Function { arguments, result } = formal
                && let Some(SurfaceForm::Fn { params, body, .. }) =
                    crate::classifier::classify_nested_statement(actual)
            {
                let generic = self.current_generic.clone();
                let parameters = generic
                    .as_ref()
                    .and_then(|owner| self.generic_functions.get(owner))
                    .cloned()
                    .unwrap_or_default();
                let mut inputs = Vec::new();
                for (shape, formal_input) in params.iter().zip(arguments) {
                    let crate::ast::surface::ParamShape::Simple(parameter) = shape else {
                        continue;
                    };
                    let input = if let Some(owner) = generic.as_deref() {
                        self.resolve_callable_annotation(&parameter.type_ann, owner, &parameters)
                    } else {
                        self.resolve_annotation(&parameter.type_ann)
                    };
                    if let Some(input) = input {
                        if let Some(slot) =
                            callable_conflict(formal_input, &input, name, &substitutions)
                            && let Some(error) = self.callback_conflict_diagnostic(
                                name,
                                slot,
                                &substitutions,
                                &origins,
                                (index, parameter.type_ann.span),
                                &input,
                            )
                        {
                            self.diagnostics.push(error);
                            return None;
                        }
                        inputs.push((parameter.name.clone(), input));
                    }
                }
                if body.len() == 1
                    && let Some(last) = body.last()
                {
                    let output = self.literal_type(last).map(TypeTerm::Builtin).or_else(|| {
                        let binding = last.as_atom()?;
                        inputs
                            .iter()
                            .find(|(name, _)| name == binding)
                            .map(|(_, term)| term.clone())
                    });
                    if let Some(output) = output
                        && let Some(slot) = callable_conflict(result, &output, name, &substitutions)
                        && let Some(error) = self.callback_conflict_diagnostic(
                            name,
                            slot,
                            &substitutions,
                            &origins,
                            (index, last.span()),
                            &output,
                        )
                    {
                        self.diagnostics.push(error);
                        return None;
                    }
                }
            }
            let before = self.diagnostics.len();
            let previous = self.inferring_callable_argument;
            self.inferring_callable_argument = true;
            let actual_type = if let TypeTerm::Function { arguments, result } = formal {
                // A callback can supply a result parameter that is still
                // unknown. Give its body the known portions of the result
                // context without guessing the remaining parameters.
                let callback_result = partial_callable_context(result, name, &substitutions);
                if let Some(SurfaceForm::Fn { params, body, .. }) =
                    crate::classifier::classify_nested_statement(actual)
                {
                    let origin = self.callback_result_origin(
                        name,
                        result,
                        &substitutions,
                        &origins,
                        index,
                        &body,
                    );
                    let previous_origin =
                        std::mem::replace(&mut self.callback_result_origin, origin);
                    let inferred = self.infer_inline_function(
                        &params,
                        &body,
                        context.as_ref(),
                        callback_result.as_ref(),
                        actual.span(),
                    );
                    self.callback_result_origin = previous_origin;
                    inferred
                } else if let Some(callback_name) = actual
                    .as_atom()
                    .filter(|_| actual.name_res() == NameRes::BindingRef)
                    .filter(|callback_name| self.generic_functions.contains_key(*callback_name))
                {
                    self.infer_named_callback(
                        callback_name,
                        arguments,
                        result,
                        name,
                        &substitutions,
                        actual.span(),
                    )
                } else {
                    self.infer_expr(actual, context.as_ref())
                }
            } else {
                self.infer_expr(actual, context.as_ref())
            };
            self.inferring_callable_argument = previous;
            if self.has_opaque_call(actual) {
                self.clear_invalidated_facts_after(actual);
            }
            match actual_type {
                Some(TypeTerm::Builtin(BuiltinDtsType::Any))
                    if self.imported_names.contains(name) =>
                {
                    self.diagnostics.push(diagnostic(
                        format!(
                            "argument {} to `{name}` has no checked type evidence",
                            index + 1
                        ),
                        actual.span(),
                        None,
                    ));
                    return None;
                }
                Some(actual_type)
                    if self.is_complete(&actual_type)
                        || matches!(actual_type, TypeTerm::PartialApplication { .. })
                            && matches!(formal, TypeTerm::Application { .. }) =>
                {
                    if !is_stable_scalar(&actual_type)
                        && !matches!(actual_type, TypeTerm::Function { .. })
                        && !self.is_stable_frozen_primitive_instance(&actual_type)
                    {
                        earlier_mutable.push(actual.span());
                    }
                    if !unify_callable(formal, &actual_type, name, &mut substitutions) {
                        self.diagnostics.push(diagnostic(
                            format!(
                                "argument {} to `{name}` conflicts with the inferred type",
                                index + 1
                            ),
                            actual.span(),
                            None,
                        ));
                    }
                    if !self.is_complete(&actual_type) {
                        pending.push(index);
                    }
                    for (slot, value) in substitutions.iter().enumerate() {
                        if value.is_some() && origins[slot].is_none() {
                            origins[slot] =
                                Some((format!("argument {}", index + 1), actual.span()));
                        }
                    }
                }
                _ if self.diagnostics.len() == before => pending.push(index),
                _ => {}
            }
        }
        while !named_callbacks.is_empty() {
            let mut remaining = Vec::new();
            let mut progress = false;
            for index in named_callbacks {
                let actual = &actuals[index];
                let callback = actual.as_atom()?;
                let formal = signature.arguments[index].as_ref()?;
                let TypeTerm::Function { arguments, result } = formal else {
                    return None;
                };
                let before = self.diagnostics.len();
                if let Some(instance) = self.infer_named_callback(
                    callback,
                    arguments,
                    result,
                    name,
                    &substitutions,
                    actual.span(),
                ) {
                    if !unify_callable(formal, &instance, name, &mut substitutions) {
                        self.diagnostics.push(diagnostic(
                            format!(
                                "callback argument {} to `{name}` conflicts with the inferred type",
                                index + 1
                            ),
                            actual.span(),
                            None,
                        ));
                    }
                    for (slot, value) in substitutions.iter().enumerate() {
                        if value.is_some() && origins[slot].is_none() {
                            origins[slot] =
                                Some((format!("argument {}", index + 1), actual.span()));
                        }
                    }
                    progress = true;
                } else if self.diagnostics.len() == before {
                    remaining.push(index);
                }
            }
            if !progress && !remaining.is_empty() {
                for index in remaining {
                    self.diagnostics.push(diagnostic(
                        format!(
                            "cannot infer one instance of callback `{}`",
                            actuals[index].as_atom().unwrap_or_default()
                        ),
                        actuals[index].span(),
                        None,
                    ));
                }
                return None;
            }
            named_callbacks = remaining;
        }
        if self.current_generic.as_deref() == Some(name)
            && substitutions.iter().enumerate().any(|(slot, value)| {
                value.as_ref()
                    != Some(&TypeTerm::CallableParameter {
                        owner: name.to_owned(),
                        slot,
                    })
            })
        {
            self.diagnostics.push(diagnostic(
                format!("recursive call to `{name}` must retain the same type instance"),
                span,
                None,
            ));
            return None;
        }
        if let Some(slot) = substitutions.iter().position(Option::is_none) {
            let parameter = &self.generic_functions[name][slot];
            self.diagnostics.push(diagnostic(
                format!("cannot infer type parameter `{parameter}` of `{name}` at this call"),
                span,
                Some(
                    "supply a typed bind for the result when its type determines this parameter"
                        .into(),
                ),
            ));
            return None;
        }
        for index in pending {
            if let Some(context) =
                substitute_callable(signature.arguments[index].as_ref()?, name, &substitutions)
            {
                let before = self.diagnostics.len();
                if self.infer_expr(&actuals[index], Some(&context)).is_none()
                    && self.diagnostics.len() == before
                {
                    self.diagnostics.push(diagnostic(
                        format!(
                            "argument {} to `{name}` has no checked type evidence",
                            index + 1
                        ),
                        actuals[index].span(),
                        None,
                    ));
                }
            } else {
                self.diagnostics.push(diagnostic(
                    format!(
                        "argument {} to `{name}` has no checked type evidence",
                        index + 1
                    ),
                    actuals[index].span(),
                    None,
                ));
            }
        }
        let Some(result) = substitute_callable(&result, name, &substitutions) else {
            let slot = substitutions.iter().position(Option::is_none)?;
            let parameter = &self.generic_functions[name][slot];
            self.diagnostics.push(diagnostic(
                format!("cannot infer type parameter `{parameter}` of `{name}` at this call"),
                span,
                Some(
                    "supply a typed bind for the result when its type determines this parameter"
                        .into(),
                ),
            ));
            return None;
        };
        if matches!(result, TypeTerm::Function { .. })
            && substitutions.iter().flatten().any(|term| {
                !is_stable_scalar(term)
                    && !matches!(term, TypeTerm::CallableParameter { owner, .. } if Some(owner.as_str()) == self.current_generic.as_deref())
            })
        {
            self.diagnostics.push(diagnostic(
                format!("returned closure of `{name}` requires stable scalar capture evidence"),
                span,
                None,
            ));
            return None;
        }
        Some(result)
    }

    fn check_direct_call(&mut self, head: &SExpr, actuals: &[SExpr], span: Span) {
        let Some(name) = head
            .as_atom()
            .filter(|_| head.name_res() == NameRes::BindingRef)
        else {
            if self.is_returned_function_call(head) {
                let mut values = vec![head.clone()];
                values.extend_from_slice(actuals);
                self.infer_expr(
                    &SExpr::List {
                        origin: None,
                        values,
                        span,
                    },
                    None,
                );
                return;
            }
            for actual in actuals {
                self.check_expr(actual, None);
            }
            return;
        };
        if head.name_res() == NameRes::BindingRef
            && !self.facts.contains_key(name)
            && self.generic_functions.contains_key(name)
            && self.checked_callable_reference(head)
        {
            self.infer_generic_call(name, actuals, None, span);
            return;
        }
        if let Some(TypeTerm::Function { arguments, .. }) = self.facts.get(name).cloned() {
            self.check_function_arguments(name, &arguments, actuals, span);
            return;
        }
        if !self.checked_callable_reference(head) {
            for actual in actuals {
                self.check_expr(actual, None);
            }
            return;
        }
        let Some(signature) = self.signatures.get(name).cloned() else {
            if let Some(arguments) = self.primitive_signatures.get(name).cloned() {
                for (argument, expected) in actuals.iter().zip(arguments) {
                    if argument
                        .as_atom()
                        .is_some_and(|binding| self.selected_arm_bindings.contains(binding))
                    {
                        let before = self.diagnostics.len();
                        let _ = self.infer_expr(argument, Some(&expected));
                        if self.diagnostics.len() == before
                            && argument.as_atom().is_some_and(|binding| {
                                self.stale_selected_arm_bindings.contains(binding)
                            })
                        {
                            self.diagnostics.push(diagnostic(
                                format!(
                                    "selected match value has no checked evidence for {}",
                                    self.term_name(&expected)
                                ),
                                argument.span(),
                                None,
                            ));
                        }
                    } else {
                        self.check_expr(argument, None);
                    }
                    if self.has_opaque_call(argument) {
                        self.clear_invalidated_facts_after(argument);
                    }
                }
                return;
            }
            for actual in actuals {
                self.check_expr(actual, None);
            }
            return;
        };
        if actuals.len() != signature.arguments.len() {
            self.diagnostics.push(diagnostic(
                format!(
                    "applied-signature function `{name}` expects {} arguments, got {}",
                    signature.arguments.len(),
                    actuals.len()
                ),
                span,
                None,
            ));
            return;
        }
        let mut trusted_candidates = Vec::new();
        for (index, (argument, expected)) in actuals.iter().zip(signature.arguments).enumerate() {
            let argument_has_effect = self.has_opaque_call(argument);
            if argument_has_effect {
                for (_, frozen, _, previous_span) in &trusted_candidates {
                    if !frozen {
                        self.diagnostics.push(diagnostic(
                            format!(
                                "argument to `{name}` is mutated by a later argument before callee entry"
                            ),
                            *previous_span,
                            None,
                        ));
                    }
                }
                trusted_candidates.retain(|(_, frozen, _, _)| *frozen);
                self.clear_invalidated_facts_after(argument);
            }
            if let Some(expected) = expected {
                if expected == TypeTerm::Builtin(BuiltinDtsType::Any) {
                    self.check_expr(argument, None);
                    continue;
                }
                let before = self.diagnostics.len();
                let actual = self.infer_expr(argument, Some(&expected));
                if actual.is_none() && self.diagnostics.len() == before {
                    self.diagnostics.push(diagnostic(
                        format!(
                            "argument to `{name}` has no checked construction evidence for {}",
                            self.term_name(&expected)
                        ),
                        argument.span(),
                        None,
                    ));
                } else if let Some(actual) = actual {
                    let unproved_formal = argument
                        .as_atom()
                        .is_some_and(|binding| self.unproved_formals.contains(binding));
                    if is_parametric_term(&expected) {
                        trusted_candidates.push((
                            index,
                            self.is_stable_frozen_primitive_instance(&actual),
                            !unproved_formal,
                            argument.span(),
                        ));
                    }
                }
            } else {
                self.check_expr(argument, None);
            }
            if !argument_has_effect && self.has_opaque_call(argument) {
                self.clear_invalidated_facts_after(argument);
            }
        }
        if !self.checking_callable {
            for (index, _, may_seed_formal, _) in trusted_candidates {
                if may_seed_formal && !self.unvalidated_call_targets.contains(name) {
                    self.trusted_formals.insert((name.to_owned(), index));
                }
            }
        }
    }

    fn check_function_arguments(
        &mut self,
        name: &str,
        arguments: &[TypeTerm],
        actuals: &[SExpr],
        span: Span,
    ) {
        if arguments.len() != actuals.len() {
            self.diagnostics.push(diagnostic(
                format!(
                    "function slot `{name}` expects {} arguments, got {}",
                    arguments.len(),
                    actuals.len()
                ),
                span,
                None,
            ));
            return;
        }
        for (actual, expected) in actuals.iter().zip(arguments) {
            let before = self.diagnostics.len();
            if self.infer_expr(actual, Some(expected)).is_none() && self.diagnostics.len() == before
            {
                self.diagnostics.push(diagnostic(
                    format!("argument to `{name}` has no checked type evidence"),
                    actual.span(),
                    None,
                ));
            }
            if self.has_opaque_call(actual) {
                self.clear_invalidated_facts_after(actual);
            }
        }
    }

    fn is_returned_function_call(&self, head: &SExpr) -> bool {
        head.as_list()
            .and_then(|parts| parts.first())
            .filter(|name| name.name_res() == NameRes::BindingRef)
            .and_then(SExpr::as_atom)
            .filter(|name| !self.facts.contains_key(*name))
            .and_then(|name| self.signatures.get(name))
            .is_some_and(|signature| matches!(signature.returns, Some(TypeTerm::Function { .. })))
    }

    fn infer_expr(&mut self, expr: &SExpr, expected: Option<&TypeTerm>) -> Option<TypeTerm> {
        if let Some(parts) = expr.as_syntax_list()
            && let Some(head) = parts.first()
            && matches!(
                head.name_res(),
                NameRes::IntrinsicBind | NameRes::IntrinsicKleisli | NameRes::IntrinsicForward
            )
        {
            return self.infer_fp_call(head, &parts[1..], expected);
        }
        if matches!(
            expr.name_res(),
            NameRes::IntrinsicBind | NameRes::IntrinsicKleisli | NameRes::IntrinsicForward
        ) {
            self.diagnostics.push(diagnostic(
                "intrinsic operator may only be called or bound as an immutable alias".into(),
                expr.span(),
                None,
            ));
            return None;
        }
        match crate::classifier::classify_nested_statement(expr) {
            Some(SurfaceForm::ThreadFirst { initial, steps, .. }) => {
                let expanded = crate::ast::surface::thread_application(&initial, &steps, true);
                return self.infer_expr(&expanded, expected);
            }
            Some(SurfaceForm::ThreadLast { initial, steps, .. }) => {
                let expanded = crate::ast::surface::thread_application(&initial, &steps, false);
                return self.infer_expr(&expanded, expected);
            }
            _ => {}
        }
        if let Some(SurfaceForm::Fn { params, body, .. }) =
            crate::classifier::classify_nested_statement(expr)
        {
            // Ordinary untyped bindings retain the legacy callable behavior.
            // Infer a checked signature only at a typed callback boundary.
            if !matches!(expected, Some(TypeTerm::Function { .. }))
                && !self.inferring_callable_argument
                && !body.iter().any(contains_intrinsic)
            {
                return None;
            }
            if matches!(
                expected,
                Some(TypeTerm::Builtin(
                    BuiltinDtsType::Function | BuiltinDtsType::Any
                ))
            ) {
                return None;
            }
            return self.infer_inline_function(&params, &body, expected, None, expr.span());
        }
        if let Some(case) = expr
            .qualified_call_id()
            .and_then(|id| self.lexical_owners.qualified_reference_case(id))
            .cloned()
            && self
                .local_types
                .case_field_count(&case, self.forms)
                .is_some_and(|n| n > 0)
        {
            return self.infer_constructor_function(expr, &case, expected);
        }
        if self.is_generic_value(expr) || self.is_generic_call(expr) {
            return self.infer_constructor(expr, expected);
        }
        if let Some(case) = expr
            .as_list()
            .and_then(|values| values.first())
            .and_then(SExpr::qualified_call_id)
            .and_then(|id| self.lexical_owners.qualified_call_case(id))
            .or_else(|| {
                expr.qualified_call_id()
                    .and_then(|id| self.lexical_owners.qualified_value_case(id))
            })
            .cloned()
        {
            return self.infer_nominal_constructor(expr, &case, expected);
        }
        if let Some(values) = expr.as_list()
            && let Some(head) = values.first()
            && head.name_res() == NameRes::BindingRef
            && let Some(name) = head.as_atom()
            && !self.facts.contains_key(name)
            && self.generic_functions.contains_key(name)
            && self.checked_callable_reference(head)
        {
            return self.infer_generic_call(name, &values[1..], expected, expr.span());
        }
        if let Some(values) = expr.as_list()
            && let Some(head) = values.first()
            && head.name_res() == NameRes::BindingRef
            && let Some(TypeTerm::Function { result, .. }) = head
                .as_atom()
                .and_then(|name| self.facts.get(name))
                .cloned()
        {
            self.check_direct_call(head, &values[1..], expr.span());
            return self.check_expected(*result, expected, expr.span());
        }
        if let Some(values) = expr.as_list()
            && let Some(head) = values.first()
            && head.name_res() == NameRes::BindingRef
            && self.checked_callable_reference(head)
            && (self
                .signatures
                .contains_key(head.as_atom().unwrap_or_default())
                || (head
                    .as_atom()
                    .is_some_and(|name| self.primitive_signatures.contains_key(name))
                    && values.iter().skip(1).any(|argument| {
                        argument
                            .as_atom()
                            .is_some_and(|name| self.selected_arm_bindings.contains(name))
                    })))
        {
            self.check_direct_call(head, &values[1..], expr.span());
            if let Some(result) = head
                .as_atom()
                .and_then(|name| self.signatures.get(name))
                .and_then(|signature| signature.returns.clone())
            {
                // The definition is checked separately. Retain a complete
                // applied result only when the actuals carry their own proof.
                let applied = self.is_stable_frozen_primitive_instance(&result)
                    && !values[1..]
                        .iter()
                        .any(|arg| self.contains_unproved_source(arg));
                if matches!(&result, TypeTerm::Function { .. }) || applied {
                    return self.check_expected(result, expected, expr.span());
                }
            }
            // Other ordinary results retain their existing evidence policy.
            return None;
        }
        if let Some(values) = expr.as_list()
            && let Some(head @ SExpr::List { .. }) = values.first()
            && self.is_returned_function_call(head)
            && let Some(TypeTerm::Function { arguments, result }) = self.infer_expr(head, None)
        {
            self.check_function_arguments(
                "returned function",
                &arguments,
                &values[1..],
                expr.span(),
            );
            return self.check_expected(*result, expected, expr.span());
        }
        if let Some(form) = crate::classifier::classify_nested_statement(expr)
            && let SurfaceForm::Match {
                target,
                clauses,
                span,
            } = form
        {
            return self.infer_match(&target, &clauses, span, expected);
        }
        if let Some(SurfaceForm::Bind {
            name,
            type_ann,
            value,
            ..
        }) = crate::classifier::classify_nested_statement(expr)
        {
            self.check_initializer(&name, &value, type_ann.as_ref());
            return None;
        }
        if let Some(SurfaceForm::BindGroup { bindings, .. }) =
            crate::classifier::classify_nested_statement(expr)
        {
            for binding in bindings {
                self.check_initializer(&binding.name, &binding.value, binding.type_ann.as_ref());
            }
            return None;
        }
        if let Some(SurfaceForm::Let { bindings, body, .. }) =
            crate::classifier::classify_nested_statement(expr)
        {
            return self.infer_let(&bindings, &body, expected);
        }
        if let Some(term) = self.literal_type(expr).map(TypeTerm::Builtin) {
            return self.check_expected(term, expected, expr.span());
        }
        if let Some(name) = expr.as_atom() {
            if self.stale_selected_arm_bindings.contains(name)
                && self.helper_results.contains(name)
                && expected
                    .is_some_and(|term| !matches!(term, TypeTerm::Builtin(BuiltinDtsType::Any)))
            {
                self.diagnostics.push(diagnostic(
                    format!("selected match value `{name}` has no checked type evidence"),
                    expr.span(),
                    None,
                ));
                return None;
            }
            if let Some(term) = self.facts.get(name).cloned() {
                if self.binding_has_stale_referents(expr) {
                    return None;
                }
                return self.check_expected(term, expected, expr.span());
            }
            if self.generic_functions.contains_key(name)
                && expr.name_res() == NameRes::BindingRef
                && self.checked_callable_reference(expr)
            {
                let signature = self.signatures.get(name)?.clone();
                let Some(TypeTerm::Function { arguments, result }) = expected else {
                    self.diagnostics.push(diagnostic(format!("parametric function `{name}` cannot escape without an exact function type"), expr.span(), None));
                    return None;
                };
                let mut substitutions = vec![None; self.generic_functions[name].len()];
                let actual_args = signature
                    .arguments
                    .iter()
                    .cloned()
                    .collect::<Option<Vec<_>>>()?;
                let actual_result = signature.returns?;
                if actual_args.len() != arguments.len()
                    || !actual_args
                        .iter()
                        .zip(arguments)
                        .all(|(a, b)| unify_callable(a, b, name, &mut substitutions))
                    || !unify_callable(&actual_result, result, name, &mut substitutions)
                    || substitutions.iter().any(Option::is_none)
                {
                    self.diagnostics.push(diagnostic(
                        format!(
                            "parametric function `{name}` does not match the exact function slot"
                        ),
                        expr.span(),
                        None,
                    ));
                    return None;
                }
                if matches!(actual_result, TypeTerm::Function { .. })
                    && substitutions
                        .iter()
                        .flatten()
                        .any(|term| !is_stable_scalar(term))
                {
                    self.diagnostics.push(diagnostic(
                        format!(
                            "returned closure of `{name}` requires stable scalar capture evidence"
                        ),
                        expr.span(),
                        None,
                    ));
                    return None;
                }
                return expected.cloned();
            }
            if let Some(owner) = self.generic_owner_for_value_name(name) {
                self.diagnostics.push(diagnostic(
                    format!(
                        "generic owner `{}` cannot escape as an untyped value or constructor alias",
                        owner.name
                    ),
                    expr.span(),
                    Some("construct a qualified case directly inside a checked bind".into()),
                ));
                return None;
            }
            return None;
        }
        let SExpr::List { values, .. } = expr else {
            return None;
        };
        match values.first().and_then(SExpr::as_form_head) {
            Some("=" | "!=")
                if values
                    .iter()
                    .skip(1)
                    .any(|value| self.imported_namespace(value)) =>
            {
                // Namespace identity comparisons carry no applied type fact.
                for value in values.iter().skip(1) {
                    if !self.imported_namespace(value) {
                        self.check_expr(value, None);
                    }
                }
                self.check_expected(
                    TypeTerm::Builtin(BuiltinDtsType::Boolean),
                    expected,
                    expr.span(),
                )
            }
            Some("String") if values.len() == 2 && self.inferring_callable_argument => {
                let input = self.infer_expr(&values[1], None);
                if self.has_opaque_call(&values[1]) {
                    self.clear_invalidated_facts_after(&values[1]);
                }
                is_proved_text_part(input.as_ref())
                    .then(|| self.check_expected(TypeTerm::Builtin(BuiltinDtsType::String), expected, expr.span()))
                    .flatten()
            }
            Some("template") => {
                if self.inferring_callable_argument {
                    let mut proved = true;
                    for value in values.iter().skip(1) {
                        let input = self.infer_expr(value, None);
                        proved &= is_proved_text_part(input.as_ref());
                        if self.has_opaque_call(value) {
                            self.clear_invalidated_facts_after(value);
                        }
                    }
                    return proved
                        .then(|| self.check_expected(TypeTerm::Builtin(BuiltinDtsType::String), expected, expr.span()))
                        .flatten();
                }
                for value in values.iter().skip(1) {
                    self.check_expr(value, None);
                }
                self.check_expected(
                    TypeTerm::Builtin(BuiltinDtsType::String),
                    expected,
                    expr.span(),
                )
            }
            Some("*")
                if self.inferring_callable_argument
                    && values.len() == 3
                    && values[1..].iter().any(|value| matches!(value,
                        SExpr::Number { value, .. }
                            if value.is_finite() && *value != 0.0 && value.abs() <= 9_007_199_254_740_991.0
                    )) =>
            {
                // A finite nonzero literal cannot turn a non-NaN number into NaN.
                // Check in source order so effects cannot preserve stale evidence.
                let number = TypeTerm::Builtin(BuiltinDtsType::Number);
                let mut proved = true;
                for value in &values[1..] {
                    proved &= self.infer_expr(value, Some(&number)).is_some();
                    if self.has_opaque_call(value) {
                        self.clear_invalidated_facts_after(value);
                    }
                }
                proved.then(|| self.check_expected(number, expected, expr.span())).flatten()
            }
            Some("=")
                if self.inferring_callable_argument && values.len() == 3 =>
            {
                let mut operands = Vec::new();
                for value in &values[1..] {
                    operands.push(self.infer_expr(value, None));
                    if self.has_opaque_call(value) {
                        self.clear_invalidated_facts_after(value);
                    }
                }
                let scalar = matches!(operands[0],
                    Some(TypeTerm::Builtin(BuiltinDtsType::Number | BuiltinDtsType::String | BuiltinDtsType::Boolean)));
                if scalar && operands[0] == operands[1] {
                    self.check_expected(TypeTerm::Builtin(BuiltinDtsType::Boolean), expected, expr.span())
                } else {
                    None
                }
            }
            Some("+" | "-")
                if (self.inferring_callable_argument || self.current_generic.is_some())
                    && values.len() == 3
                    && (matches!(&values[2], SExpr::Number { value, .. } if value.is_finite())
                        || values[2].as_atom().is_some_and(|name| {
                            values[2].name_res() == NameRes::BindingRef
                                && self.finite_number_bindings.contains(name)
                        })) =>
            {
                // Adding or subtracting a finite literal from a proven
                // number cannot introduce NaN. Other arithmetic needs its
                // own proof, such as a nonzero divisor.
                let number = TypeTerm::Builtin(BuiltinDtsType::Number);
                let proved = self.infer_expr(&values[1], Some(&number)).is_some();
                proved
                    .then(|| self.check_expected(number, expected, expr.span()))
                    .flatten()
            }
            Some("if" | "?") => self.infer_if(values, expected, expr.span()),
            Some("cond") => self.infer_cond(values, expected, expr.span()),
            Some("match") => None,
            Some("do") => {
                let scope = self.do_binding_scope(values);
                for expression in values.iter().skip(1).take(values.len().saturating_sub(2)) {
                    self.check_expr(expression, None);
                    if self.has_opaque_call(expression) {
                        self.clear_invalidated_facts_after(expression);
                    }
                }
                let result = values
                    .last()
                    .and_then(|result| self.infer_expr(result, expected));
                self.restore_do_binding_scope(scope);
                result
            }
            Some("throw" | "return" | "quote" | "quasiquote" | "syntax-quote") => None,
            _ => {
                // A member call without a resolved owner can be an ordinary
                // lexical object shadowing an imported namespace. Its head
                // is not a standalone constructor value.
                let member = values.first().is_some_and(|head| {
                    crate::codegen::names::direct_member_call_parts(head).is_some()
                });
                for value in values.iter().skip(usize::from(member)) {
                    self.check_expr(value, None);
                }
                if expected == Some(&TypeTerm::Builtin(BuiltinDtsType::Any)) {
                    Some(TypeTerm::Builtin(BuiltinDtsType::Any))
                } else {
                    None
                }
            }
        }
    }

    fn record_fp_call(&mut self, head: &SExpr, selection: Option<String>) -> bool {
        let Some(id) = head.intrinsic_id() else {
            self.diagnostics.push(diagnostic(
                "intrinsic reference lacks a resolved identity".into(),
                head.span(),
                None,
            ));
            return false;
        };
        if let Some(previous) = self.fp_calls.get(&id) {
            if previous != &selection {
                self.diagnostics.push(diagnostic(
                    "intrinsic reference selects conflicting owners".into(),
                    head.span(),
                    None,
                ));
                return false;
            }
        } else {
            self.fp_calls.insert(id, selection);
        }
        true
    }

    fn infer_fp_call(
        &mut self,
        head: &SExpr,
        args: &[SExpr],
        expected: Option<&TypeTerm>,
    ) -> Option<TypeTerm> {
        let operation = head.name_res();
        let span = head.span();
        let fail = |checker: &mut Self, message: &str| {
            checker
                .diagnostics
                .push(diagnostic(message.into(), span, None));
        };
        let [first, second] = args else {
            fail(self, "composition requires exactly two arguments");
            return None;
        };
        if self.checking_callable {
            for operand in [first, second] {
                if self.contains_unproved_source(operand) {
                    let contradictory = self.contains_contradictory_formal(operand);
                    self.diagnostics.push(diagnostic(
                        if contradictory {
                            "composition operand has a contradictory written scalar at a call boundary"
                        } else {
                            "composition operand uses an unproved formal at an unchecked call boundary"
                        }.into(),
                        operand.span(),
                        None,
                    ));
                    return None;
                }
            }
        }
        // A named generic first stage can be specialized from the second
        // stage's concrete input. Its reference has no evaluation effects.
        let named_first = first.as_atom().filter(|name| {
            first.name_res() == NameRes::BindingRef
                && self.generic_functions.contains_key(*name)
                && !self.facts.contains_key(*name)
                && self.checked_callable_reference(first)
        });
        let contextual_first = named_first.and_then(|name| {
            let TypeTerm::Function {
                arguments: expected_args,
                ..
            } = expected?
            else {
                return None;
            };
            let [input] = expected_args.as_slice() else {
                return None;
            };
            let signature = self.signatures.get(name)?;
            let [Some(formal)] = signature.arguments.as_slice() else {
                return None;
            };
            let mut slots = vec![None; self.generic_functions.get(name)?.len()];
            if !unify_callable(formal, input, name, &mut slots) || slots.iter().any(Option::is_none)
            {
                return None;
            }
            Some(TypeTerm::Function {
                arguments: vec![input.clone()],
                result: Box::new(substitute_callable(
                    signature.returns.as_ref()?,
                    name,
                    &slots,
                )?),
            })
        });
        let first_type = if operation != NameRes::IntrinsicBind && contextual_first.is_some() {
            contextual_first
        } else if operation != NameRes::IntrinsicBind && named_first.is_some() {
            // Read an existing exact binding as a hint. Do not inspect an
            // expression by evaluating its inference flow out of source order.
            let second_hint = second.as_atom().and_then(|name| {
                self.facts.get(name).cloned().or_else(|| {
                    if !self.checked_callable_reference(second)
                        || !self.generic_functions.get(name)?.is_empty()
                    {
                        return None;
                    }
                    let signature = self.signatures.get(name)?;
                    Some(TypeTerm::Function {
                        arguments: signature
                            .arguments
                            .iter()
                            .cloned()
                            .collect::<Option<Vec<_>>>()?,
                        result: Box::new(signature.returns.clone()?),
                    })
                })
            });
            let Some(TypeTerm::Function {
                arguments: second_args,
                result: second_result,
            }) = &second_hint
            else {
                fail(self, "composition requires a proved second function");
                return None;
            };
            let [input] = second_args.as_slice() else {
                fail(self, "composition requires unary functions");
                return None;
            };
            let target = if operation == NameRes::IntrinsicKleisli {
                let TypeTerm::Application { owner, arguments } = second_result.as_ref() else {
                    fail(self, ">=> requires a proved second result owner");
                    return None;
                };
                let Some((_, slot)) = self.fp_owners.get(owner) else {
                    fail(self, ">=> has no checked implementation for this owner");
                    return None;
                };
                let mut arguments = arguments.clone();
                *arguments.get_mut(*slot)? = input.clone();
                TypeTerm::Application {
                    owner: owner.clone(),
                    arguments,
                }
            } else {
                input.clone()
            };
            let name = named_first?;
            let signature = self.signatures.get(name)?.clone();
            let mut slots = vec![None; self.generic_functions.get(name)?.len()];
            if !unify_callable(signature.returns.as_ref()?, &target, name, &mut slots)
                || slots.iter().any(Option::is_none)
            {
                fail(self, "composition cannot specialize the first function");
                return None;
            }
            let arguments = signature
                .arguments
                .iter()
                .map(|arg| substitute_callable(arg.as_ref()?, name, &slots))
                .collect::<Option<Vec<_>>>()?;
            Some(TypeTerm::Function {
                arguments,
                result: Box::new(target),
            })
        } else {
            let previous = self.inferring_callable_argument;
            self.inferring_callable_argument = true;
            let inferred = self.infer_expr(first, None);
            self.inferring_callable_argument = previous;
            inferred
        };
        if first_type
            .as_ref()
            .is_some_and(|term| !proved_fp_term(term))
        {
            fail(self, "composition requires exact first-argument evidence");
            return None;
        }
        if operation == NameRes::IntrinsicBind {
            let Some(TypeTerm::Application { owner, .. }) = first_type else {
                fail(self, ">>= requires a proved local owner");
                return None;
            };
            let Some((name, _)) = self.fp_owners.get(&owner).cloned() else {
                fail(self, ">>= has no checked implementation for this owner");
                return None;
            };
            if !self.record_fp_call(head, Some(name.clone())) {
                return None;
            }
            let result = self.infer_generic_call(&name, args, expected, span);
            if result.is_none() {
                fail(
                    self,
                    ">>= requires arguments matching the selected implementation",
                );
            }
            return result;
        }
        let Some(TypeTerm::Function { arguments, result }) = first_type else {
            fail(self, "composition requires a proved first function");
            return None;
        };
        if arguments.len() != 1 {
            fail(self, "composition requires unary functions");
            return None;
        }
        let selected = if operation == NameRes::IntrinsicKleisli {
            let TypeTerm::Application { owner, .. } = result.as_ref() else {
                fail(self, ">=> requires a proved local result owner");
                return None;
            };
            let Some((name, slot)) = self.fp_owners.get(owner).cloned() else {
                fail(self, ">=> has no checked implementation for this owner");
                return None;
            };
            Some((name, slot))
        } else {
            None
        };
        let named_second = second.as_atom().filter(|name| {
            operation == NameRes::IntrinsicForward
                && second.name_res() == NameRes::BindingRef
                && self.generic_functions.contains_key(*name)
                && !self.facts.contains_key(*name)
                && self.checked_callable_reference(second)
        });
        let second_type = if let Some(name) = named_second {
            let signature = self.signatures.get(name)?.clone();
            let [Some(formal)] = signature.arguments.as_slice() else {
                fail(self, "composition requires unary functions");
                return None;
            };
            let mut slots = vec![None; self.generic_functions.get(name)?.len()];
            if !unify_callable(formal, &result, name, &mut slots) {
                fail(self, ">>> requires matching stage types");
                return None;
            }
            let output = signature.returns.as_ref()?;
            if let Some(TypeTerm::Function {
                result: expected_result,
                ..
            }) = expected
                && !unify_callable(output, expected_result, name, &mut slots)
            {
                fail(self, ">>> result conflicts with its expected type");
                return None;
            }
            if slots.iter().any(Option::is_none) {
                fail(self, ">>> cannot specialize the second function");
                return None;
            }
            Some(TypeTerm::Function {
                arguments: vec![*result.clone()],
                result: Box::new(substitute_callable(output, name, &slots)?),
            })
        } else if let Some((name, _)) = selected.as_ref()
            && let Some(callback) = second.as_atom()
            && second.name_res() == NameRes::BindingRef
            && self.generic_functions.contains_key(callback)
        {
            let signature = self.signatures.get(name)?.clone();
            let mut slots = vec![None; self.generic_functions.get(name)?.len()];
            let formal = signature.arguments.first()?.as_ref()?;
            if !unify_callable(formal, &result, name, &mut slots) {
                fail(
                    self,
                    ">=> first stage conflicts with the selected implementation",
                );
                return None;
            }
            let TypeTerm::Function {
                arguments: input,
                result: output,
            } = signature.arguments.get(1)?.as_ref()?
            else {
                return None;
            };
            self.infer_named_callback(callback, input, output, name, &slots, second.span())
        } else {
            let previous = self.inferring_callable_argument;
            self.inferring_callable_argument = true;
            let inferred = self.infer_expr(second, None);
            self.inferring_callable_argument = previous;
            inferred
        };
        let Some(TypeTerm::Function {
            arguments: second_args,
            result: second_result,
        }) = second_type
        else {
            fail(self, "composition requires a proved second function");
            return None;
        };
        if !second_args.iter().all(proved_fp_term) || !proved_fp_term(&second_result) {
            fail(self, "composition requires exact second-function evidence");
            return None;
        }
        if second_args.len() != 1 {
            fail(self, "composition requires unary functions");
            return None;
        }
        let output = if let Some((name, slot)) = selected {
            let TypeTerm::Application {
                owner: first_owner,
                arguments: first_slots,
            } = result.as_ref()
            else {
                return None;
            };
            let TypeTerm::Application {
                owner: second_owner,
                arguments: second_slots,
            } = second_result.as_ref()
            else {
                fail(self, ">=> requires a result of the same owner");
                return None;
            };
            if first_owner != second_owner
                || first_slots.len() != second_slots.len()
                || first_slots.get(slot) != second_args.first()
                || first_slots
                    .iter()
                    .zip(second_slots)
                    .enumerate()
                    .any(|(i, (a, b))| i != slot && a != b)
            {
                fail(
                    self,
                    ">=> requires matching payload and invariant owner slots",
                );
                return None;
            }
            if !self.record_fp_call(head, Some(name)) {
                return None;
            }
            *second_result
        } else {
            if result.as_ref() != &second_args[0] {
                fail(self, ">>> requires matching stage types");
                return None;
            }
            if !self.record_fp_call(head, None) {
                return None;
            }
            *second_result
        };
        self.check_expected(
            TypeTerm::Function {
                arguments,
                result: Box::new(output),
            },
            expected,
            span,
        )
    }

    fn infer_if(
        &mut self,
        values: &[SExpr],
        expected: Option<&TypeTerm>,
        span: Span,
    ) -> Option<TypeTerm> {
        let test = values.get(1)?;
        if self.checking_callable_flow() {
            self.check_expr(test, None);
            if self.has_opaque_call(test) {
                self.clear_invalidated_facts_after(test);
            }
            let incoming = self.flow_facts();
            let mut joined = None;
            let mut exits = Vec::new();
            let mut proved = true;
            for branch in values.iter().skip(2).take(2) {
                self.restore_flow_facts(incoming.clone());
                proved &= self.infer_flow_branch(branch, expected, &mut joined, &mut exits);
            }
            let implicit = values.len() < 4;
            if implicit {
                exits.push(incoming);
            }
            self.finish_flow(exits);
            if implicit && joined.is_some() {
                self.diagnostics.push(diagnostic(
                    "conditional has a normal path without a value for this typed bind".into(),
                    span,
                    Some("add an else branch with the same exact result type".into()),
                ));
                return None;
            }
            return if proved { joined } else { None };
        }
        if let Some(selected) = literal_boolean(test) {
            if self.checking_stored_host_operands {
                if let Some(branch) = values.get(if selected { 3 } else { 2 }) {
                    let incoming = self.flow_facts();
                    let result = if selected {
                        values
                            .get(2)
                            .and_then(|value| self.infer_expr(value, expected))
                    } else {
                        None
                    };
                    let outgoing = self.flow_facts();
                    self.restore_flow_facts(incoming);
                    self.checking_stored_host_operands = false;
                    self.check_stored_function_uses(Some(branch));
                    self.checking_stored_host_operands = true;
                    self.restore_flow_facts(outgoing);
                    if selected {
                        return result;
                    }
                }
            } else if let Some(branch) = values.get(if selected { 3 } else { 2 }) {
                // Check the earlier source arm first, without exporting its flow.
                if !selected {
                    self.check_stored_function_uses(Some(branch));
                } else {
                    let incoming = self.flow_facts();
                    let result = values
                        .get(2)
                        .and_then(|value| self.infer_expr(value, expected));
                    let outgoing = self.flow_facts();
                    self.restore_flow_facts(incoming);
                    self.check_stored_function_uses(Some(branch));
                    self.restore_flow_facts(outgoing);
                    return result;
                }
            }
            return if selected {
                values
                    .get(2)
                    .and_then(|branch| self.infer_expr(branch, expected))
            } else {
                values
                    .get(3)
                    .and_then(|branch| self.infer_expr(branch, expected))
            };
        }
        if values.len() == 4
            && let Some(payload_name) = self.guarded_constructor_payload(test, &values[2])
        {
            let previous = self.guarded_number_payload.replace(payload_name);
            let then_term = normal_outcome(&values[2])
                .then(|| self.infer_expr(&values[2], expected))
                .flatten();
            self.guarded_number_payload = previous;
            let else_term = normal_outcome(&values[3])
                .then(|| self.infer_expr(&values[3], expected))
                .flatten();
            return match (then_term, else_term) {
                (Some(then_term), Some(else_term)) => {
                    if let Some(merged) = merge_type_terms(&then_term, &else_term) {
                        Some(merged)
                    } else {
                        self.diagnostics.push(diagnostic(
                            format!(
                                "normal branches have incompatible constructor instances: {} and {}",
                                self.term_name(&then_term),
                                self.term_name(&else_term)
                            ),
                            values[3].span(),
                            Some("make the normal branches construct the same exact type instance".into()),
                        ));
                        None
                    }
                }
                (Some(term), None) if !normal_outcome(&values[3]) => Some(term),
                (None, Some(term)) if !normal_outcome(&values[2]) => Some(term),
                _ => None,
            };
        }
        let branches = values.get(2..values.len().min(4))?;
        if expected.is_none()
            && !branches
                .iter()
                .any(|branch| self.contains_parametric_expression(branch))
        {
            for branch in branches {
                self.check_expr(branch, None);
            }
            return None;
        }
        self.join_branches(branches, expected, span, values.len() < 4)
    }

    fn guarded_constructor_payload(&self, test: &SExpr, branch: &SExpr) -> Option<String> {
        if self.checking_callable {
            return None;
        }
        let test = test.as_list()?;
        if test.len() != 3 || test.first().and_then(SExpr::as_form_head) != Some("and") {
            return None;
        }
        let typeof_check = test[1].as_list()?;
        if typeof_check.len() != 3
            || typeof_check.first().and_then(SExpr::as_form_head) != Some("=")
        {
            return None;
        }
        let typeof_call = typeof_check[1].as_list()?;
        if typeof_call.len() != 2
            || typeof_call.first().and_then(SExpr::as_form_head) != Some("js:typeof")
            || !matches!(&typeof_check[2], SExpr::String { value, .. } if value == "number")
        {
            return None;
        }
        let equality_check = test[2].as_list()?;
        if equality_check.len() != 3
            || equality_check.first().and_then(SExpr::as_form_head) != Some("=")
        {
            return None;
        }
        let payload = typeof_call.get(1)?;
        let name = payload
            .as_atom()
            .filter(|_| payload.name_res() == NameRes::BindingRef)?;
        if !self.captured_payload_names.contains(name)
            || equality_check[1].as_atom() != Some(name)
            || equality_check[2].as_atom() != Some(name)
            || equality_check[1].name_res() != NameRes::BindingRef
            || equality_check[2].name_res() != NameRes::BindingRef
        {
            return None;
        }
        let constructor = branch.as_list()?;
        let actual = constructor.get(1)?;
        (constructor.len() == 2
            && self.is_generic_call(branch)
            && actual.as_atom() == Some(name)
            && actual.name_res() == NameRes::BindingRef)
            .then(|| name.to_owned())
    }

    fn is_effect_free_guarded_reconstruction(&self, expression: &SExpr) -> bool {
        let Some(values) = expression.as_list() else {
            return false;
        };
        values.len() == 4
            && values.first().and_then(SExpr::as_form_head) == Some("if")
            && self
                .guarded_constructor_payload(&values[1], &values[2])
                .is_some()
            && self.is_generic_value(&values[3])
    }

    fn infer_cond(
        &mut self,
        values: &[SExpr],
        expected: Option<&TypeTerm>,
        span: Span,
    ) -> Option<TypeTerm> {
        if self.checking_callable_flow() {
            let mut joined = None;
            let mut exits = Vec::new();
            let mut fallthrough = self.flow_facts();
            let mut proved = true;
            let mut complete = false;
            for clause in values.iter().skip(1).filter_map(SExpr::as_list) {
                if clause.len() < 2 {
                    continue;
                }
                self.restore_flow_facts(fallthrough.clone());
                if is_else_clause(&clause[0]) {
                    complete = true;
                } else {
                    self.check_expr(&clause[0], None);
                    if self.has_opaque_call(&clause[0]) {
                        self.clear_invalidated_facts_after(&clause[0]);
                    }
                    // A failed guard still ran. Its effects reach later
                    // guards and the else clause, but this body does not.
                    fallthrough = self.flow_facts();
                    complete |= literal_boolean(&clause[0]) == Some(true);
                }
                proved &= self.infer_flow_branch(&clause[1], expected, &mut joined, &mut exits);
            }
            if !complete {
                exits.push(fallthrough);
            }
            self.finish_flow(exits);
            if !complete && joined.is_some() {
                self.diagnostics.push(diagnostic(
                    "conditional has a normal path without a value for this typed bind".into(),
                    span,
                    Some("add an else branch with the same exact result type".into()),
                ));
                return None;
            }
            return if proved { joined } else { None };
        }
        let mut branches = Vec::new();
        let mut has_else = false;
        let mut complete = false;
        for clause in values.iter().skip(1).filter_map(SExpr::as_list) {
            if clause.len() < 2 {
                continue;
            }
            if is_else_clause(&clause[0]) {
                has_else = true;
                complete = true;
                branches.push(&clause[1]);
            } else if literal_boolean(&clause[0]) == Some(false) {
                continue;
            } else {
                branches.push(&clause[1]);
                if literal_boolean(&clause[0]) == Some(true) {
                    complete = true;
                    break;
                }
            }
        }
        if branches.is_empty() {
            return None;
        }
        if expected.is_none()
            && !branches
                .iter()
                .any(|branch| self.contains_parametric_expression(branch))
        {
            for branch in branches {
                self.check_expr(branch, None);
            }
            return None;
        }
        let refs = branches
            .iter()
            .map(|branch| (*branch).clone())
            .collect::<Vec<_>>();
        self.join_branches(&refs, expected, span, !complete && !has_else)
    }

    fn infer_flow_branch(
        &mut self,
        branch: &SExpr,
        expected: Option<&TypeTerm>,
        joined: &mut Option<TypeTerm>,
        exits: &mut Vec<FlowFacts>,
    ) -> bool {
        if !normal_outcome(branch) {
            self.check_expr(branch, None);
            return true;
        }
        let term = self.infer_expr(branch, expected);
        if self.has_opaque_call(branch) {
            self.clear_invalidated_facts_after(branch);
        }
        exits.push(self.flow_facts());
        let Some(term) = term else { return false };
        if let Some(previous) = joined.as_ref() {
            if let Some(merged) = merge_type_terms(previous, &term) {
                *joined = Some(merged);
            } else {
                self.diagnostics.push(diagnostic(
                    format!(
                        "normal branches have incompatible types: {} and {}",
                        self.term_name(previous),
                        self.term_name(&term)
                    ),
                    branch.span(),
                    Some("make all normal branches return the same exact type".into()),
                ));
                return false;
            }
        } else {
            *joined = Some(term);
        }
        true
    }

    fn finish_flow(&mut self, exits: Vec<FlowFacts>) {
        if let Some(flow) = exits.into_iter().reduce(|mut left, right| {
            left.intersect(&right);
            left
        }) {
            self.restore_flow_facts(flow);
        }
    }

    fn join_branches(
        &mut self,
        branches: &[SExpr],
        expected: Option<&TypeTerm>,
        span: Span,
        implicit_undefined: bool,
    ) -> Option<TypeTerm> {
        let mut joined = None;
        for branch in branches {
            if !normal_outcome(branch) {
                continue;
            }
            let term = self.infer_expr(branch, expected)?;
            if let Some(previous) = &joined {
                if let Some(merged) = merge_type_terms(previous, &term) {
                    joined = Some(merged);
                } else {
                    self.diagnostics.push(diagnostic(
                        format!(
                            "normal branches have incompatible constructor instances: {} and {}",
                            self.term_name(previous),
                            self.term_name(&term)
                        ),
                        branch.span(),
                        Some(
                            "make the normal branches construct the same exact type instance"
                                .into(),
                        ),
                    ));
                    return None;
                }
            } else {
                joined = Some(term);
            }
        }
        if implicit_undefined && joined.is_some() {
            self.diagnostics.push(diagnostic(
                "conditional has a normal path without a value for this typed bind".into(),
                span,
                Some("add an else branch with the same exact constructor instance".into()),
            ));
            return None;
        }
        joined
    }

    /// A fielded case denotes the declaration's function itself. Generic
    /// cases require a complete application at this reference site.
    fn infer_constructor_function(
        &mut self,
        expr: &SExpr,
        case: &super::local_types::CaseRef,
        expected: Option<&TypeTerm>,
    ) -> Option<TypeTerm> {
        // A broad guard establishes callability only. It supplies no generic
        // application and must never be promoted to an exact signature.
        if let Some(TypeTerm::Builtin(kind @ (BuiltinDtsType::Function | BuiltinDtsType::Any))) =
            expected
        {
            return Some(TypeTerm::Builtin(*kind));
        }
        let ordinal = self.local_types.owner_source_ordinal(&case.owner)?;
        let declaration = self.local_types.declaration_at_forms(self.forms, ordinal)?;
        let constructor = declaration.constructors.get(case.constructor_index)?;
        let result = TypeTerm::Nominal(case.owner.declaration.clone());
        let fields = if let Some(generic) = self.generic_owner_for(&case.owner).cloned() {
            let Some(TypeTerm::Function { result, .. }) = expected else {
                self.diagnostics.push(diagnostic(
                    format!(
                        "generic owner `{}` cannot escape as an untyped value or constructor alias",
                        generic.name
                    ),
                    expr.span(),
                    Some(
                        "provide an exact function type with a complete result application".into(),
                    ),
                ));
                return None;
            };
            let TypeTerm::Application { owner, arguments } = result.as_ref() else {
                self.diagnostics.push(diagnostic(
                    "generic constructor reference requires a complete result application".into(),
                    expr.span(),
                    None,
                ));
                return None;
            };
            if *owner != case.owner.declaration
                || arguments.len() != generic.parameter_names.len()
                || !arguments.iter().all(|term| self.is_complete(term))
            {
                self.diagnostics.push(diagnostic(
                    "generic constructor reference has a conflicting result owner or application"
                        .into(),
                    expr.span(),
                    None,
                ));
                return None;
            }
            let substitutions = arguments.iter().cloned().map(Some).collect::<Vec<_>>();
            let mut fields = Vec::new();
            for field in &constructor.fields {
                let resolved = generic.fields.iter().find(|candidate| {
                    candidate.constructor == constructor.name && candidate.field == field.name
                })?;
                fields.push(self.instantiate_field(&resolved.ty, &generic, &substitutions)?);
            }
            return self.check_expected(
                TypeTerm::Function {
                    arguments: fields,
                    result: Box::new(TypeTerm::Application {
                        owner: owner.clone(),
                        arguments: arguments.clone(),
                    }),
                },
                expected,
                expr.span(),
            );
        } else {
            let mut fields = Vec::new();
            for (index, field) in constructor.field_types.iter().enumerate() {
                fields.push(
                    self.local_types
                        .external_field_owner(ordinal, case.constructor_index, index)
                        .map(|owner| TypeTerm::Nominal(owner.declaration.clone()))
                        .or_else(|| self.resolve_type_reference(field))?,
                );
            }
            fields
        };
        self.check_expected(
            TypeTerm::Function {
                arguments: fields,
                result: Box::new(result),
            },
            expected,
            expr.span(),
        )
    }

    fn infer_nominal_constructor(
        &mut self,
        expr: &SExpr,
        case: &super::local_types::CaseRef,
        expected: Option<&TypeTerm>,
    ) -> Option<TypeTerm> {
        let ordinal = self.local_types.owner_source_ordinal(&case.owner)?;
        let declaration = self.local_types.declaration_at_forms(self.forms, ordinal)?;
        if !declaration.parameters.is_empty() {
            return None;
        }
        let constructor = declaration.constructors.get(case.constructor_index)?;
        let fields = constructor.field_types.clone();
        let actuals = expr.as_list().map_or(&[][..], |values| &values[1..]);
        // Check every argument even when an earlier field cannot prove the
        // outer owner or the call has the wrong arity.
        let actual_terms = actuals
            .iter()
            .map(|actual| self.infer_expr(actual, None))
            .collect::<Vec<_>>();
        if fields.len() != actuals.len() {
            return None;
        }
        let result = TypeTerm::Nominal(case.owner.declaration.clone());
        // A broad ordinary annotation keeps its runtime boundary and does not
        // establish the narrower nominal type.
        let broad = matches!(expected, Some(TypeTerm::Builtin(_)));
        if !broad
            && self
                .check_expected(result.clone(), expected, expr.span())
                .is_none()
        {
            return None;
        }
        for (index, (field, actual)) in fields.iter().zip(actual_terms).enumerate() {
            let expected_field = self
                .local_types
                .external_field_owner(ordinal, case.constructor_index, index)
                .map(|owner| TypeTerm::Nominal(owner.declaration.clone()))
                .or_else(|| self.resolve_type_reference(field))?;
            // The declaration deliberately admits any field value. The outer
            // constructor still identifies its owner without narrowing it.
            if expected_field == TypeTerm::Builtin(BuiltinDtsType::Any) {
                continue;
            }
            if actual.as_ref() != Some(&expected_field) {
                return None;
            }
        }
        (!broad).then_some(result)
    }

    fn infer_constructor(&mut self, expr: &SExpr, expected: Option<&TypeTerm>) -> Option<TypeTerm> {
        let (id, actuals, span) = match expr {
            SExpr::List { values, span, .. } => {
                (values.first()?.qualified_call_id()?, &values[1..], *span)
            }
            SExpr::Atom(_) => (expr.qualified_call_id()?, &[][..], expr.span()),
            _ => return None,
        };
        let case = self
            .lexical_owners
            .qualified_call_case(id)
            .or_else(|| self.lexical_owners.qualified_value_case(id))
            .cloned()?;
        let generic = self.generic_owner_for(&case.owner).cloned()?;
        let expected_arguments = match expected {
            Some(TypeTerm::Application { owner, arguments })
                if *owner == generic.owner.declaration =>
            {
                if arguments.len() != generic.parameter_names.len() {
                    return None;
                }
                Some(arguments.iter().cloned().map(Some).collect::<Vec<_>>())
            }
            Some(TypeTerm::PartialApplication { owner, arguments })
                if *owner == generic.owner.declaration
                    && arguments.len() == generic.parameter_names.len() =>
            {
                Some(arguments.clone())
            }
            Some(TypeTerm::Application { .. }) => {
                self.diagnostics.push(diagnostic(
                    format!(
                        "constructor belongs to `{}` but the expected type has another owner",
                        generic.name
                    ),
                    span,
                    None,
                ));
                return None;
            }
            Some(other) => {
                self.diagnostics.push(diagnostic(
                    format!(
                        "qualified constructor for `{}` cannot initialize {}",
                        generic.name,
                        self.term_name(other)
                    ),
                    span,
                    None,
                ));
                return None;
            }
            None => None,
        };
        let ordinal = self.local_types.owner_source_ordinal(&case.owner)?;
        let declaration = self.local_types.declaration_at_forms(self.forms, ordinal)?;
        let constructor = declaration.constructors.get(case.constructor_index)?;
        let mut inferred =
            expected_arguments.unwrap_or_else(|| vec![None; generic.parameter_names.len()]);

        for (index, actual) in actuals.iter().enumerate() {
            let Some(field_decl) = constructor.fields.get(index) else {
                continue;
            };
            let Some(field) = generic.fields.iter().find(|field| {
                field.constructor == constructor.name && field.field == field_decl.name
            }) else {
                continue;
            };
            match &field.ty {
                ResolvedType::Parameter { owner, slot } if *owner == generic.owner.declaration => {
                    let expected_field = inferred[*slot].clone();
                    let guarded_number = actuals.len() == 1
                        && constructor.fields.len() == 1
                        && expected_field == Some(TypeTerm::Builtin(BuiltinDtsType::Number))
                        && actual.as_atom() == self.guarded_number_payload.as_deref()
                        && actual.name_res() == NameRes::BindingRef;
                    let actual_term =
                        self.infer_expr(actual, expected_field.as_ref())
                            .or_else(|| {
                                guarded_number.then_some(TypeTerm::Builtin(BuiltinDtsType::Number))
                            });
                    let Some(actual_term) = actual_term else {
                        self.diagnostics.push(diagnostic(
                            format!("cannot establish the payload type for {}.{} from this constructor argument", generic.name, generic.parameter_names[*slot]),
                            actual.span(),
                            Some("use a directly known value or supply a compatible complete typed bind".into()),
                        ));
                        continue;
                    };
                    if inferred[*slot]
                        .as_ref()
                        .is_some_and(|previous| previous != &actual_term)
                    {
                        self.diagnostics.push(diagnostic(
                            format!(
                                "constructor payload conflicts with {}.{}",
                                generic.name, generic.parameter_names[*slot]
                            ),
                            actual.span(),
                            None,
                        ));
                    } else {
                        inferred[*slot] = Some(actual_term);
                    }
                }
                _ => {
                    let Some(expected_field) =
                        self.instantiate_field(&field.ty, &generic, &inferred)
                    else {
                        continue;
                    };
                    if self.infer_expr(actual, Some(&expected_field)).is_none() {
                        self.diagnostics.push(diagnostic(
                            format!("constructor payload for `{}:{}` does not satisfy its declared field type", generic.name, constructor.name),
                            actual.span(),
                            None,
                        ));
                    }
                }
            }
        }

        if inferred.iter().all(Option::is_some) {
            Some(TypeTerm::Application {
                owner: generic.owner.declaration,
                arguments: inferred.into_iter().flatten().collect(),
            })
        } else {
            Some(TypeTerm::PartialApplication {
                owner: generic.owner.declaration,
                arguments: inferred,
            })
        }
    }

    fn instantiate_field(
        &self,
        field: &ResolvedType,
        generic: &GenericTypeOwner,
        arguments: &[Option<TypeTerm>],
    ) -> Option<TypeTerm> {
        match field {
            ResolvedType::Builtin(builtin) => Some(TypeTerm::Builtin(*builtin)),
            ResolvedType::MonomorphicOwner(owner) => Some(TypeTerm::Nominal(owner.clone())),
            ResolvedType::Parameter { owner, slot } if *owner == generic.owner.declaration => {
                arguments.get(*slot)?.clone()
            }
            ResolvedType::Parameter { owner, slot } => Some(TypeTerm::Parameter {
                owner: owner.clone(),
                slot: *slot,
            }),
            ResolvedType::Application {
                owner,
                arguments: nested,
            } => Some(TypeTerm::Application {
                owner: owner.clone(),
                arguments: nested
                    .iter()
                    .map(|argument| self.instantiate_field(argument, generic, arguments))
                    .collect::<Option<Vec<_>>>()?,
            }),
        }
    }

    fn nested_pattern_gaps(
        &self,
        clauses: &[MatchClause],
        subject: &TypeTerm,
        span: Span,
    ) -> Vec<Diagnostic> {
        if clauses.iter().any(|clause| {
            clause.guard.is_none()
                && matches!(
                    clause.pattern,
                    Pattern::Wildcard(_) | Pattern::Binding { .. }
                )
        }) {
            return Vec::new();
        }
        let matrix = clauses
            .iter()
            .filter(|clause| clause.guard.is_none())
            .filter_map(|clause| {
                super::match_check::deconstruct_authenticated_pattern(
                    &clause.pattern,
                    &self.collected.registry,
                    self.local_types,
                    self.lexical_owners,
                    self.forms,
                )
                .ok()
                .map(|row| vec![row])
            })
            .collect::<Vec<_>>();
        let mut diagnostics = Vec::new();
        let mut reported = std::collections::HashSet::new();
        let mut checked_candidates = Vec::new();
        for clause in clauses.iter().filter(|clause| clause.guard.is_none()) {
            self.collect_nested_pattern_gaps(
                &clause.pattern,
                subject,
                &clause.pattern,
                subject,
                &[],
                &matrix,
                span,
                &mut reported,
                &mut checked_candidates,
                &mut diagnostics,
            );
        }
        diagnostics
    }

    #[allow(clippy::too_many_arguments)]
    fn collect_nested_pattern_gaps(
        &self,
        pattern: &Pattern,
        expected: &TypeTerm,
        root_pattern: &Pattern,
        root_expected: &TypeTerm,
        path: &[usize],
        matrix: &crate::analysis::maranget::PatternMatrix,
        match_span: Span,
        reported: &mut std::collections::HashSet<String>,
        checked_candidates: &mut Vec<(crate::analysis::pattern::DeconPattern, bool)>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let Pattern::QualifiedConstructor {
            occurrence: Some(occurrence),
            bindings,
            ..
        } = pattern
        else {
            return;
        };
        let Some(case) = self.lexical_owners.qualified_pattern_case(*occurrence) else {
            return;
        };
        if matches!(
            expected,
            TypeTerm::Builtin(BuiltinDtsType::Any) | TypeTerm::Nominal(_)
        ) {
            return;
        }
        let TypeTerm::Application { owner, arguments } = expected else {
            return;
        };
        if owner != &case.owner.declaration {
            return;
        }
        let Some(generic) = self.generic_owner_for(&case.owner).cloned() else {
            return;
        };
        let Some(case_name) = self.local_types.case_name(case, self.forms) else {
            return;
        };
        let Some(field_names) = self.local_types.case_field_names(case, self.forms) else {
            return;
        };
        if !path.is_empty()
            && let Some(ordinal) = self.local_types.owner_source_ordinal(&generic.owner)
            && let Some(cases) = self.local_types.cases_at(ordinal)
        {
            for nested_case in cases {
                let Some(candidate) =
                    self.nested_case_candidate(root_pattern, root_expected, path, nested_case)
                else {
                    continue;
                };
                let useful = if let Some((_, useful)) = checked_candidates
                    .iter()
                    .find(|(checked, _)| checked == &candidate)
                {
                    *useful
                } else {
                    let useful = crate::analysis::maranget::is_useful(
                        matrix,
                        std::slice::from_ref(&candidate),
                        &self.collected.registry,
                    );
                    checked_candidates.push((candidate.clone(), useful));
                    useful
                };
                if !useful {
                    continue;
                }
                let nested_name = self
                    .local_types
                    .case_name(nested_case, self.forms)
                    .unwrap_or("<unknown>");
                let owner_name = self
                    .local_types
                    .owner_name(&nested_case.owner, self.forms)
                    .unwrap_or("<unknown>");
                let root_label = match root_pattern {
                    Pattern::QualifiedConstructor {
                        occurrence: Some(root_occurrence),
                        ..
                    } => self
                        .lexical_owners
                        .qualified_pattern_case(*root_occurrence)
                        .and_then(|root_case| {
                            Some(format!(
                                "{}:{}",
                                self.local_types.owner_name(&root_case.owner, self.forms)?,
                                self.local_types.case_name(root_case, self.forms)?
                            ))
                        })
                        .unwrap_or_else(|| "<unknown>".to_owned()),
                    _ => "<unknown>".to_owned(),
                };
                let key = format!("{:?}:{nested_name}:{path:?}", nested_case.owner.declaration);
                if reported.insert(key) {
                    diagnostics.push(diagnostic(
                        format!(
                            "match is missing nested case `{root_label} -> {owner_name}:{}`",
                            crate::codegen::names::to_js_identifier(nested_name),
                        ),
                        match_span,
                        None,
                    ));
                }
            }
        }
        let field_arguments = arguments.iter().cloned().map(Some).collect::<Vec<_>>();
        for (index, child) in bindings.iter().enumerate() {
            let Pattern::QualifiedConstructor { .. } = child else {
                continue;
            };
            let Some(field_name) = field_names.get(index) else {
                continue;
            };
            let Some(field) = generic
                .fields
                .iter()
                .find(|field| field.constructor == case_name && field.field == *field_name)
            else {
                continue;
            };
            let Some(field_type) = self.instantiate_field(&field.ty, &generic, &field_arguments)
            else {
                continue;
            };
            let mut child_path = path.to_vec();
            child_path.push(index);
            self.collect_nested_pattern_gaps(
                child,
                &field_type,
                root_pattern,
                root_expected,
                &child_path,
                matrix,
                match_span,
                reported,
                checked_candidates,
                diagnostics,
            );
        }
    }

    fn nested_case_candidate(
        &self,
        pattern: &Pattern,
        expected: &TypeTerm,
        path: &[usize],
        target_case: &super::local_types::CaseRef,
    ) -> Option<crate::analysis::pattern::DeconPattern> {
        use crate::analysis::pattern::DeconPattern;

        let TypeTerm::Application { owner, arguments } = expected else {
            return None;
        };
        if path.is_empty() {
            if owner != &target_case.owner.declaration {
                return None;
            }
            let owner_name = self
                .local_types
                .owner_name(&target_case.owner, self.forms)?;
            let case_name = self.local_types.case_name(target_case, self.forms)?;
            let arity = self.local_types.case_field_count(target_case, self.forms)?;
            return Some(DeconPattern::Constructor {
                type_name: owner_name.to_owned(),
                ctor_name: crate::codegen::names::to_js_identifier(case_name),
                fields: vec![DeconPattern::Wildcard; arity],
            });
        }
        let Pattern::QualifiedConstructor {
            occurrence: Some(occurrence),
            bindings,
            ..
        } = pattern
        else {
            return None;
        };
        let case = self.lexical_owners.qualified_pattern_case(*occurrence)?;
        if owner != &case.owner.declaration {
            return None;
        }
        let generic = self.generic_owner_for(&case.owner)?;
        let case_name = self.local_types.case_name(case, self.forms)?;
        let owner_name = self.local_types.owner_name(&case.owner, self.forms)?;
        let field_names = self.local_types.case_field_names(case, self.forms)?;
        let arity = self.local_types.case_field_count(case, self.forms)?;
        let index = *path.first()?;
        let field_name = field_names.get(index)?;
        let field = generic
            .fields
            .iter()
            .find(|field| field.constructor == case_name && field.field == *field_name)?;
        let field_arguments = arguments.iter().cloned().map(Some).collect::<Vec<_>>();
        let field_type = self.instantiate_field(&field.ty, generic, &field_arguments)?;
        let child =
            self.nested_case_candidate(bindings.get(index)?, &field_type, &path[1..], target_case)?;
        let mut fields = vec![DeconPattern::Wildcard; arity];
        fields[index] = child;
        Some(DeconPattern::Constructor {
            type_name: owner_name.to_owned(),
            ctor_name: crate::codegen::names::to_js_identifier(case_name),
            fields,
        })
    }

    fn project_pattern_bindings(
        &mut self,
        pattern: &Pattern,
        expected: &TypeTerm,
        source: &str,
        path: &[usize],
        stale: bool,
    ) {
        let Pattern::QualifiedConstructor {
            occurrence: Some(occurrence),
            bindings,
            span,
            ..
        } = pattern
        else {
            return;
        };
        let Some(case) = self.lexical_owners.qualified_pattern_case(*occurrence) else {
            return;
        };
        if matches!(
            expected,
            TypeTerm::Builtin(BuiltinDtsType::Any) | TypeTerm::Nominal(_)
        ) {
            return;
        }
        let TypeTerm::Application { owner, arguments } = expected else {
            self.diagnostics.push(diagnostic(
                format!(
                    "nested constructor pattern does not match field type {}",
                    self.term_name(expected)
                ),
                *span,
                None,
            ));
            return;
        };
        if owner != &case.owner.declaration {
            let case_name = self
                .local_types
                .case_name(case, self.forms)
                .unwrap_or("<unknown>");
            self.diagnostics.push(diagnostic(
                format!(
                    "nested case `{}:{case_name}` does not match field type {}",
                    self.local_types
                        .owner_name(&case.owner, self.forms)
                        .unwrap_or("<unknown>"),
                    self.term_name(expected)
                ),
                *span,
                None,
            ));
            return;
        }
        let Some(generic) = self.generic_owner_for(&case.owner).cloned() else {
            return;
        };
        let Some(case_name) = self.local_types.case_name(case, self.forms) else {
            return;
        };
        let Some(field_names) = self.local_types.case_field_names(case, self.forms) else {
            return;
        };
        let field_arguments = arguments.iter().cloned().map(Some).collect::<Vec<_>>();
        for (index, binding) in bindings.iter().enumerate() {
            let Some(field_name) = field_names.get(index) else {
                continue;
            };
            let Some(field) = generic
                .fields
                .iter()
                .find(|field| field.constructor == case_name && field.field == *field_name)
            else {
                continue;
            };
            let Some(field_type) = self.instantiate_field(&field.ty, &generic, &field_arguments)
            else {
                continue;
            };
            let mut child_path = path.to_vec();
            child_path.push(index);
            // A different case can have a reference at this same position.
            // The selected frozen case still protects its own scalar slot.
            let frozen_scalar =
                self.is_frozen_owner_instance(expected) && is_stable_scalar(&field_type);
            let child_stale =
                stale || (!frozen_scalar && self.nested_path_is_invalidated(source, &child_path));
            let effective_field_type = if child_stale {
                erased_application_arguments(&field_type).unwrap_or(field_type)
            } else {
                field_type
            };
            match binding {
                Pattern::Binding { name, .. } => {
                    if matches!(&effective_field_type, TypeTerm::Application { .. }) {
                        self.nested_binding_sources
                            .insert(name.clone(), (source.to_owned(), child_path));
                    }
                    if child_stale {
                        self.selected_arm_bindings.insert(name.clone());
                        self.stale_selected_arm_bindings.insert(name.clone());
                    } else if self.is_complete(&effective_field_type)
                        && !contains_dynamic_any(&effective_field_type)
                    {
                        self.facts.insert(name.clone(), effective_field_type);
                        self.finite_number_bindings.remove(name);
                        self.selected_arm_bindings.insert(name.clone());
                    } else if matches!(&effective_field_type, TypeTerm::Application { .. })
                        && self.is_complete(&effective_field_type)
                    {
                        self.facts.insert(name.clone(), effective_field_type);
                        self.finite_number_bindings.remove(name);
                    }
                }
                Pattern::QualifiedConstructor { .. } => {
                    self.project_pattern_bindings(
                        binding,
                        &effective_field_type,
                        source,
                        &child_path,
                        child_stale,
                    );
                }
                _ => {}
            }
        }
    }

    fn check_expected(
        &mut self,
        actual: TypeTerm,
        expected: Option<&TypeTerm>,
        span: Span,
    ) -> Option<TypeTerm> {
        let Some(expected) = expected else {
            return Some(actual);
        };
        if matches!(expected, TypeTerm::PartialApplication { .. })
            && let Some(merged) = merge_type_terms(expected, &actual)
        {
            return Some(merged);
        }
        if expected == &TypeTerm::Builtin(BuiltinDtsType::Any) || expected == &actual {
            return Some(expected.clone());
        }
        let label = if self.current_generic.is_some()
            || self.inferring_callable_argument
            || contains_callable_parameter(&actual)
            || contains_callable_parameter(expected)
        {
            "value type"
        } else {
            "constructor payload type"
        };
        let origin_note = self.callback_result_origin.as_ref().and_then(|context| {
            if !context.spans.contains(&span) {
                return None;
            }
            let notes = context
                .slots
                .iter()
                .filter(|(_, term, _, _)| term_contains(expected, term))
                .map(|(slot, term, origin, origin_span)| {
                    format!(
                        "`{slot}` being {} from {origin} at {}:{}",
                        self.term_name(term),
                        origin_span.start.line,
                        origin_span.start.column
                    )
                })
                .collect::<Vec<_>>();
            (!notes.is_empty()).then(|| {
                format!(
                    "callback argument {} result depends on {}",
                    context.argument + 1,
                    notes.join("; ")
                )
            })
        });
        self.diagnostics.push(diagnostic(
            format!(
                "{label} {} does not match expected {}",
                self.term_name(&actual),
                self.term_name(expected)
            ),
            span,
            origin_note,
        ));
        None
    }

    fn contains_parametric_expression(&self, expr: &SExpr) -> bool {
        if self.is_generic_call(expr) || self.is_generic_value(expr) {
            return true;
        }
        if let Some(name) = expr.as_atom() {
            return self.facts.get(name).is_some_and(is_parametric_term);
        }
        match expr {
            SExpr::List { values, .. } => values
                .iter()
                .any(|value| self.contains_parametric_expression(value)),
            SExpr::Cons { car, cdr, .. } => {
                self.contains_parametric_expression(car) || self.contains_parametric_expression(cdr)
            }
            _ => false,
        }
    }

    fn contains_observed_qualified_match(&self, expr: &SExpr) -> bool {
        if let Some(SurfaceForm::Match { clauses, span, .. }) =
            crate::classifier::classify_nested_statement(expr)
        {
            let occurrences = clauses
                .iter()
                .map(|clause| match &clause.pattern {
                    Pattern::QualifiedConstructor { occurrence, .. } => *occurrence,
                    _ => None,
                })
                .collect::<Vec<_>>();
            if occurrences.iter().any(Option::is_some)
                && self.observations.iter().any(|observation| {
                    observation.span == span && observation.pattern_occurrences == occurrences
                })
            {
                return true;
            }
        }
        match expr {
            SExpr::List { values, .. } => values
                .iter()
                .any(|value| self.contains_observed_qualified_match(value)),
            SExpr::Cons { car, cdr, .. } => {
                self.contains_observed_qualified_match(car)
                    || self.contains_observed_qualified_match(cdr)
            }
            _ => false,
        }
    }

    fn is_complete(&self, term: &TypeTerm) -> bool {
        match term {
            TypeTerm::PartialApplication { .. } | TypeTerm::Parameter { .. } => false,
            TypeTerm::Application { arguments, .. } => {
                arguments.iter().all(|argument| self.is_complete(argument))
            }
            TypeTerm::Function { arguments, result } => {
                arguments.iter().all(|t| self.is_complete(t)) && self.is_complete(result)
            }
            TypeTerm::Builtin(_) | TypeTerm::Nominal(_) | TypeTerm::CallableParameter { .. } => {
                true
            }
        }
    }

    fn report_unresolved(&mut self, term: &TypeTerm, span: Span) {
        match term {
            TypeTerm::PartialApplication { owner, arguments } => {
                if let Some(generic) = self.generic_owner_by_id(owner).cloned() {
                    for (slot, argument) in arguments.iter().enumerate() {
                        if argument.is_none() {
                            self.diagnostics.push(diagnostic(
                                format!("cannot infer {}.{} from this constructor; the type argument is unresolved", generic.name, generic.parameter_names[slot]),
                                span,
                                Some(format!("add a complete typed bind such as `(:{} {})`", generic.name, vec![":number"; generic.parameter_names.len()].join(" "))),
                            ));
                        } else if let Some(argument) = argument {
                            self.report_unresolved(argument, span);
                        }
                    }
                }
            }
            TypeTerm::Application { arguments, .. } => {
                for argument in arguments {
                    self.report_unresolved(argument, span);
                }
            }
            _ => {}
        }
    }

    fn literal_type(&self, expr: &SExpr) -> Option<BuiltinDtsType> {
        match expr {
            SExpr::String { .. } => Some(BuiltinDtsType::String),
            SExpr::Number { .. } => Some(BuiltinDtsType::Number),
            SExpr::Bool { .. } => Some(BuiltinDtsType::Boolean),
            _ => None,
        }
    }

    fn is_generic_call(&self, expr: &SExpr) -> bool {
        let SExpr::List { values, .. } = expr else {
            return false;
        };
        values
            .first()
            .and_then(SExpr::qualified_call_id)
            .and_then(|id| self.lexical_owners.qualified_call_case(id))
            .is_some_and(|case| self.generic_owner_for(&case.owner).is_some())
    }

    fn is_generic_value(&self, expr: &SExpr) -> bool {
        expr.qualified_call_id()
            .and_then(|id| self.lexical_owners.qualified_value_case(id))
            .is_some_and(|case| self.generic_owner_for(&case.owner).is_some())
    }

    fn has_opaque_call(&self, expr: &SExpr) -> bool {
        match crate::classifier::classify_nested_statement(expr) {
            Some(SurfaceForm::ThreadFirst { initial, steps, .. }) => {
                return self.has_opaque_call(&crate::ast::surface::thread_application(
                    &initial, &steps, true,
                ));
            }
            Some(SurfaceForm::ThreadLast { initial, steps, .. }) => {
                return self.has_opaque_call(&crate::ast::surface::thread_application(
                    &initial, &steps, false,
                ));
            }
            _ => {}
        }
        if self.is_generic_value(expr) {
            return false;
        }
        if let SExpr::List { values, .. } = expr {
            if let Some(head) = values.first()
                && matches!(
                    head.name_res(),
                    NameRes::IntrinsicKleisli | NameRes::IntrinsicForward
                )
                && head
                    .intrinsic_id()
                    .is_some_and(|id| self.fp_calls.contains_key(&id))
                && values.len() == 3
                && values[1..].iter().all(|stage| stage.as_atom().is_some())
            {
                // Composition of checked lexical stages creates a function.
                // The stages execute only when that function is invoked.
                return false;
            }
            if matches!(
                values.first().and_then(SExpr::as_form_head),
                Some("if" | "?")
            ) && let Some(selected) = values.get(1).and_then(literal_boolean)
            {
                return values
                    .get(if selected { 2 } else { 3 })
                    .is_some_and(|branch| self.has_opaque_call(branch));
            }
            if matches!(
                values.first().and_then(SExpr::as_form_head),
                Some("fn" | "lambda")
            ) {
                // Creating a closure does not run its body. Invoking it is
                // still an opaque effect, including effects on captures.
                return false;
            }
            let local_constructor = values
                .first()
                .and_then(SExpr::qualified_call_id)
                .and_then(|id| self.lexical_owners.qualified_call_case(id))
                .is_some_and(|case| self.local_types.owner_source_ordinal(&case.owner).is_some());
            if values.first().is_some_and(|head| {
                head.name_res() == NameRes::BindingRef
                    && head
                        .as_atom()
                        .is_some_and(|name| self.generic_functions.contains_key(name))
            }) {
                // A checked signature has no effect summary. The function
                // can mutate captured aliases even without a callback.
                return true;
            }
            if self.is_generic_call(expr) || local_constructor {
                return values
                    .iter()
                    .skip(1)
                    .any(|argument| self.has_opaque_call(argument));
            }
            match values.first().and_then(SExpr::as_form_head) {
                Some("match") => {
                    if let Some(SurfaceForm::Match {
                        target, clauses, ..
                    }) = crate::classifier::classify_nested_statement(expr)
                    {
                        return self.has_opaque_call(&target)
                            || clauses.iter().any(|clause| {
                                clause
                                    .guard
                                    .as_ref()
                                    .is_some_and(|guard| self.has_opaque_call(guard))
                                    || clause.body.iter().any(|body| self.has_opaque_call(body))
                            });
                    }
                    true
                }
                Some("bind") => match crate::classifier::classify_nested_statement(expr) {
                    Some(SurfaceForm::Bind { value, .. }) => self.has_opaque_call(&value),
                    Some(SurfaceForm::BindGroup { bindings, .. }) => bindings
                        .iter()
                        .any(|binding| self.has_opaque_call(&binding.value)),
                    _ => true,
                },
                Some("let") => {
                    if let Some(SurfaceForm::Let { bindings, body, .. }) =
                        crate::classifier::classify_nested_statement(expr)
                    {
                        bindings
                            .iter()
                            .any(|binding| self.has_opaque_call(&binding.value))
                            || body.iter().any(|value| self.has_opaque_call(value))
                    } else {
                        true
                    }
                }
                Some(
                    "if" | "cond" | "do" | "throw" | "return" | "obj" | "object" | "array"
                    | "quote" | "+" | "-" | "*" | "/" | "%" | "**" | "=" | "==" | "!=" | "<" | ">"
                    | "<=" | ">=",
                ) => values
                    .iter()
                    .skip(1)
                    .any(|child| self.has_opaque_call(child)),
                _ => true,
            }
        } else {
            false
        }
    }

    fn imported_namespace(&self, value: &SExpr) -> bool {
        value.as_atom().is_some_and(|name| {
            !self.facts.contains_key(name)
                && self
                    .local_types
                    .imported()
                    .iter()
                    .any(|binding| binding.local == name)
        })
    }

    fn generic_owner_named(&self, name: &str) -> Option<&GenericTypeOwner> {
        self.local_types
            .generic_graph
            .as_ref()?
            .owners
            .iter()
            .find(|owner| owner.name == name && !owner.parameter_names.is_empty())
    }

    fn generic_owner_for_value_name(&self, name: &str) -> Option<&GenericTypeOwner> {
        let owner_name = name.split_once(':').map_or(name, |(owner, _)| owner);
        self.generic_owner_named(owner_name)
    }

    fn generic_owner_for(&self, owner: &OwnerRef) -> Option<&GenericTypeOwner> {
        self.local_types
            .generic_graph
            .as_ref()?
            .owners
            .iter()
            .find(|generic| generic.owner == *owner && !generic.parameter_names.is_empty())
    }

    fn owner_named(&self, name: &str) -> Option<OwnerRef> {
        self.forms
            .iter()
            .enumerate()
            .find_map(|(ordinal, _form)| {
                let declaration = self.local_types.declaration_at_forms(self.forms, ordinal)?;
                (declaration.name == name)
                    .then(|| self.local_types.owner_at(ordinal))
                    .flatten()
            })
            .or_else(|| {
                if self.generic_owner_named(name).is_some() {
                    return None;
                }
                self.local_types
                    .imported()
                    .iter()
                    .find(|binding| binding.local == name)
                    .map(|binding| binding.owner.clone())
            })
    }

    fn term_name(&self, term: &TypeTerm) -> String {
        match term {
            TypeTerm::Builtin(builtin) => format!(":{}", builtin_name(*builtin)),
            TypeTerm::Nominal(owner) => self
                .owner_name_by_id(owner)
                .unwrap_or("<nominal>")
                .to_owned(),
            TypeTerm::Parameter { slot, .. } => format!("<parameter {slot}>"),
            TypeTerm::CallableParameter { owner, slot } => self
                .generic_functions
                .get(owner)
                .and_then(|names| names.get(*slot))
                .map_or_else(
                    || format!("<{owner} parameter {slot}>"),
                    |name| format!("type parameter {name} of {owner}"),
                ),
            TypeTerm::Function { arguments, result } => format!(
                "function ({}) -> {}",
                arguments
                    .iter()
                    .map(|t| self.term_name(t))
                    .collect::<Vec<_>>()
                    .join(", "),
                self.term_name(result)
            ),
            TypeTerm::Application { owner, arguments } => {
                let name = self
                    .generic_owner_by_id(owner)
                    .map_or("<owner>", |generic| generic.name.as_str());
                format!(
                    "{}<{}>",
                    name,
                    arguments
                        .iter()
                        .map(|argument| self.term_name(argument))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            TypeTerm::PartialApplication { owner, arguments } => {
                let name = self
                    .generic_owner_by_id(owner)
                    .map_or("<owner>", |generic| generic.name.as_str());
                format!(
                    "{}<{}>",
                    name,
                    arguments
                        .iter()
                        .map(|argument| argument
                            .as_ref()
                            .map_or("?".to_owned(), |term| self.term_name(term)))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
        }
    }

    fn generic_owner_by_id(&self, id: &DeclarationId) -> Option<&GenericTypeOwner> {
        self.local_types
            .generic_graph
            .as_ref()?
            .owners
            .iter()
            .find(|owner| owner.owner.declaration == *id && !owner.parameter_names.is_empty())
    }

    fn owner_name_by_id(&self, id: &DeclarationId) -> Option<&str> {
        if let Some(binding) = self
            .local_types
            .imported()
            .iter()
            .find(|binding| binding.owner.declaration == *id)
        {
            return Some(&binding.local);
        }
        self.forms.iter().enumerate().find_map(|(ordinal, _)| {
            let owner = self.local_types.owner_at(ordinal)?;
            (owner.declaration == *id).then(|| self.local_types.owner_name(&owner, self.forms))?
        })
    }
}

fn diagnostic(message: String, span: Span, suggestion: Option<String>) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        message,
        span,
        suggestion,
    }
}

fn term_contains(term: &TypeTerm, needle: &TypeTerm) -> bool {
    if term == needle {
        return true;
    }
    match term {
        TypeTerm::Application { arguments, .. } => {
            arguments.iter().any(|t| term_contains(t, needle))
        }
        TypeTerm::Function { arguments, result } => {
            arguments.iter().any(|t| term_contains(t, needle)) || term_contains(result, needle)
        }
        _ => false,
    }
}

fn contains_callable_parameter(term: &TypeTerm) -> bool {
    match term {
        TypeTerm::CallableParameter { .. } => true,
        TypeTerm::Application { arguments, .. } => {
            arguments.iter().any(contains_callable_parameter)
        }
        TypeTerm::Function { arguments, result } => {
            arguments.iter().any(contains_callable_parameter) || contains_callable_parameter(result)
        }
        TypeTerm::PartialApplication { arguments, .. } => {
            arguments.iter().flatten().any(contains_callable_parameter)
        }
        _ => false,
    }
}

fn callable_conflict(
    formal: &TypeTerm,
    actual: &TypeTerm,
    owner: &str,
    slots: &[Option<TypeTerm>],
) -> Option<usize> {
    match (formal, actual) {
        (
            TypeTerm::CallableParameter {
                owner: parameter_owner,
                slot,
            },
            _,
        ) if parameter_owner == owner
            && slots
                .get(*slot)?
                .as_ref()
                .is_some_and(|previous| previous != actual) =>
        {
            Some(*slot)
        }
        (
            TypeTerm::Application {
                owner: a,
                arguments: aa,
            },
            TypeTerm::Application {
                owner: b,
                arguments: ba,
            },
        ) if a == b => aa
            .iter()
            .zip(ba)
            .find_map(|(a, b)| callable_conflict(a, b, owner, slots)),
        (
            TypeTerm::Function {
                arguments: aa,
                result: ar,
            },
            TypeTerm::Function {
                arguments: ba,
                result: br,
            },
        ) => aa
            .iter()
            .zip(ba)
            .find_map(|(a, b)| callable_conflict(a, b, owner, slots))
            .or_else(|| callable_conflict(ar, br, owner, slots)),
        _ => None,
    }
}

fn generic_reaches(
    forms: &[SurfaceForm],
    functions: &std::collections::HashMap<String, Vec<String>>,
    from: &str,
    target: &str,
    seen: &mut std::collections::HashSet<String>,
) -> bool {
    fn calls(
        expr: &SExpr,
        functions: &std::collections::HashMap<String, Vec<String>>,
        found: &mut Vec<String>,
    ) {
        if let Some(values) = expr.as_list() {
            if matches!(
                values.first().and_then(SExpr::as_form_head),
                Some("quote" | "quasiquote" | "syntax-quote")
            ) {
                return;
            }
            if let Some(name) = values
                .first()
                .filter(|head| head.name_res() != NameRes::BindingDef)
                .and_then(SExpr::as_atom)
                && functions.contains_key(name)
            {
                found.push(name.to_owned());
            }
            for child in values {
                calls(child, functions, found);
            }
        }
    }
    if !seen.insert(from.to_owned()) {
        return false;
    }
    let mut found = Vec::new();
    for form in forms {
        if let SurfaceForm::GenericFunc { name, clauses, .. } = form
            && name == from
        {
            for clause in clauses {
                let mut local = Vec::new();
                for expr in &clause.body {
                    calls(expr, functions, &mut local);
                }
                found.extend(local.into_iter().filter(|candidate| {
                    !clause
                        .args
                        .iter()
                        .flat_map(|shape| shape.typed_params())
                        .any(|p| &p.name == candidate)
                        && !clause
                            .body
                            .iter()
                            .any(|expr| expression_defines_name(expr, candidate))
                }));
            }
        }
    }
    found
        .iter()
        .any(|name| name == target || generic_reaches(forms, functions, name, target, seen))
}

fn unify_callable(
    formal: &TypeTerm,
    actual: &TypeTerm,
    owner: &str,
    slots: &mut [Option<TypeTerm>],
) -> bool {
    match (formal, actual) {
        (
            TypeTerm::CallableParameter {
                owner: parameter_owner,
                slot,
            },
            _,
        ) if parameter_owner == owner => {
            if matches!(actual, TypeTerm::Builtin(BuiltinDtsType::Void)) {
                return false;
            }
            let Some(value) = slots.get_mut(*slot) else {
                return false;
            };
            if let Some(previous) = value {
                previous == actual
            } else {
                *value = Some(actual.clone());
                true
            }
        }
        (
            TypeTerm::Application {
                owner: a,
                arguments: aa,
            },
            TypeTerm::Application {
                owner: b,
                arguments: ba,
            },
        ) => {
            a == b
                && aa.len() == ba.len()
                && aa
                    .iter()
                    .zip(ba)
                    .all(|(a, b)| unify_callable(a, b, owner, slots))
        }
        (
            TypeTerm::Application {
                owner: formal_owner,
                arguments: formal_args,
            },
            TypeTerm::PartialApplication {
                owner: actual_owner,
                arguments: actual_args,
            },
        ) => {
            formal_owner == actual_owner
                && formal_args.len() == actual_args.len()
                && formal_args.iter().zip(actual_args).all(|(formal, actual)| {
                    actual
                        .as_ref()
                        .is_none_or(|actual| unify_callable(formal, actual, owner, slots))
                })
        }
        (
            TypeTerm::Function {
                arguments: aa,
                result: ar,
            },
            TypeTerm::Function {
                arguments: ba,
                result: br,
            },
        ) => {
            aa.len() == ba.len()
                && aa
                    .iter()
                    .zip(ba)
                    .all(|(a, b)| unify_callable(a, b, owner, slots))
                && unify_callable(ar, br, owner, slots)
        }
        _ => formal == actual,
    }
}

fn substitute_callable(
    term: &TypeTerm,
    owner: &str,
    slots: &[Option<TypeTerm>],
) -> Option<TypeTerm> {
    match term {
        TypeTerm::CallableParameter {
            owner: parameter_owner,
            slot,
        } if parameter_owner == owner => slots.get(*slot)?.clone(),
        TypeTerm::Application {
            owner: id,
            arguments,
        } => Some(TypeTerm::Application {
            owner: id.clone(),
            arguments: arguments
                .iter()
                .map(|t| substitute_callable(t, owner, slots))
                .collect::<Option<Vec<_>>>()?,
        }),
        TypeTerm::Function { arguments, result } => Some(TypeTerm::Function {
            arguments: arguments
                .iter()
                .map(|t| substitute_callable(t, owner, slots))
                .collect::<Option<Vec<_>>>()?,
            result: Box::new(substitute_callable(result, owner, slots)?),
        }),
        _ => Some(term.clone()),
    }
}

/// Preserve the known slots of an applied callback result while its other
/// slots are inferred from the callback body.
fn partial_callable_context(
    term: &TypeTerm,
    owner: &str,
    slots: &[Option<TypeTerm>],
) -> Option<TypeTerm> {
    if let Some(complete) = substitute_callable(term, owner, slots) {
        return Some(complete);
    }
    match term {
        TypeTerm::Application {
            owner: nominal,
            arguments,
        } => Some(TypeTerm::PartialApplication {
            owner: nominal.clone(),
            arguments: arguments
                .iter()
                .map(|arg| substitute_callable(arg, owner, slots))
                .collect(),
        }),
        _ => None,
    }
}

fn builtin_name(ty: BuiltinDtsType) -> &'static str {
    match ty {
        BuiltinDtsType::Number => "number",
        BuiltinDtsType::String => "string",
        BuiltinDtsType::Boolean => "boolean",
        BuiltinDtsType::Function => "function",
        BuiltinDtsType::Object => "object",
        BuiltinDtsType::Array => "array",
        BuiltinDtsType::Symbol => "symbol",
        BuiltinDtsType::Bigint => "bigint",
        BuiltinDtsType::Any => "any",
        BuiltinDtsType::Void => "void",
        BuiltinDtsType::Promise => "promise",
    }
}

fn literal_boolean(expr: &SExpr) -> Option<bool> {
    match expr {
        SExpr::Bool { value, .. } => Some(*value),
        _ => match expr.as_atom()? {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        },
    }
}

fn is_return_expression(expr: &SExpr) -> bool {
    expr.as_list()
        .and_then(|values| values.first())
        .and_then(SExpr::as_form_head)
        == Some("return")
}

fn is_numeric_operation(expr: &SExpr) -> bool {
    expr.as_list()
        .and_then(|values| values.first())
        .and_then(SExpr::as_form_head)
        .is_some_and(|head| matches!(head, "+" | "-" | "*" | "/" | "%" | "**"))
}

fn expression_defines_name(expr: &SExpr, name: &str) -> bool {
    match expr {
        SExpr::Atom(_) => expr.as_atom() == Some(name) && expr.name_res() == NameRes::BindingDef,
        SExpr::List { values, .. } => values
            .iter()
            .any(|child| expression_defines_name(child, name)),
        SExpr::Cons { car, cdr, .. } => {
            expression_defines_name(car, name) || expression_defines_name(cdr, name)
        }
        _ => false,
    }
}

fn is_else_clause(expression: &SExpr) -> bool {
    matches!(expression, SExpr::Keyword { value, .. } if value == "else")
}

fn pattern_bindings(pattern: &Pattern, names: &mut Vec<String>) {
    match pattern {
        Pattern::Binding { name, .. } => names.push(name.clone()),
        Pattern::Constructor { bindings, .. } | Pattern::QualifiedConstructor { bindings, .. } => {
            for child in bindings {
                pattern_bindings(child, names);
            }
        }
        Pattern::Obj { pairs, .. } => {
            for (_, child) in pairs {
                pattern_bindings(child, names);
            }
        }
        _ => {}
    }
}

// Ordinary result tails include the implicit else path.
fn has_normal_tail(expression: &SExpr) -> bool {
    let Some(values) = expression.as_list() else {
        return true;
    };
    match values.first().and_then(SExpr::as_form_head) {
        Some("return" | "throw") => false,
        Some("do") => values.iter().skip(1).all(has_normal_tail),
        Some("let") => values.iter().skip(2).all(has_normal_tail),
        Some("if" | "?") => match values.get(1).and_then(literal_boolean) {
            Some(true) => values.get(2).is_none_or(has_normal_tail),
            Some(false) => values.get(3).is_none_or(has_normal_tail),
            None => values
                .get(3)
                .is_none_or(|_| values.iter().skip(2).take(2).any(has_normal_tail)),
        },
        _ => normal_outcome(expression),
    }
}

fn normal_outcome(expression: &SExpr) -> bool {
    let Some(values) = expression.as_list() else {
        return true;
    };
    match values.first().and_then(SExpr::as_form_head) {
        Some("throw" | "return") => false,
        Some("do") => values.iter().skip(1).all(normal_outcome),
        Some("let") => values
            .get(2..)
            .is_none_or(|body| body.iter().all(normal_outcome)),
        Some("if" | "?") => values
            .get(2..4)
            .is_none_or(|branches| branches.iter().any(normal_outcome)),
        Some("cond") => {
            let mut has_else = false;
            let mut has_normal_result = false;
            for clause in values.iter().skip(1).filter_map(SExpr::as_list) {
                if clause.first().is_some_and(is_else_clause) {
                    has_else = true;
                }
                if clause.last().is_some_and(normal_outcome) {
                    has_normal_result = true;
                }
            }
            has_normal_result || !has_else
        }
        _ => true,
    }
}

fn is_parametric_term(term: &TypeTerm) -> bool {
    match term {
        TypeTerm::Application { .. } | TypeTerm::PartialApplication { .. } => true,
        TypeTerm::Builtin(_)
        | TypeTerm::Nominal(_)
        | TypeTerm::Parameter { .. }
        | TypeTerm::CallableParameter { .. }
        | TypeTerm::Function { .. } => false,
    }
}

fn is_proved_text_part(term: Option<&TypeTerm>) -> bool {
    matches!(
        term,
        Some(TypeTerm::Builtin(
            BuiltinDtsType::Number
                | BuiltinDtsType::String
                | BuiltinDtsType::Boolean
                | BuiltinDtsType::Bigint
        ))
    )
}

fn is_stable_scalar(term: &TypeTerm) -> bool {
    matches!(
        term,
        TypeTerm::Builtin(
            BuiltinDtsType::Number | BuiltinDtsType::String | BuiltinDtsType::Boolean
        )
    )
}

fn erased_application_arguments(term: &TypeTerm) -> Option<TypeTerm> {
    let TypeTerm::Application { owner, arguments } = term else {
        return None;
    };
    Some(TypeTerm::Application {
        owner: owner.clone(),
        arguments: vec![TypeTerm::Builtin(BuiltinDtsType::Any); arguments.len()],
    })
}

fn contains_dynamic_any(term: &TypeTerm) -> bool {
    match term {
        TypeTerm::Builtin(BuiltinDtsType::Any) => true,
        TypeTerm::Application { arguments, .. } => arguments.iter().any(contains_dynamic_any),
        TypeTerm::PartialApplication { arguments, .. } => {
            arguments.iter().flatten().any(contains_dynamic_any)
        }
        TypeTerm::Function { arguments, result } => {
            arguments.iter().any(contains_dynamic_any) || contains_dynamic_any(result)
        }
        TypeTerm::Builtin(_)
        | TypeTerm::Nominal(_)
        | TypeTerm::Parameter { .. }
        | TypeTerm::CallableParameter { .. } => false,
    }
}

fn merge_type_terms(left: &TypeTerm, right: &TypeTerm) -> Option<TypeTerm> {
    match (left, right) {
        (
            TypeTerm::Application {
                owner: left_owner,
                arguments: left_args,
            },
            TypeTerm::Application {
                owner: right_owner,
                arguments: right_args,
            },
        ) if left_owner == right_owner => {
            let arguments = left_args
                .iter()
                .zip(right_args)
                .map(|(left, right)| merge_type_terms(left, right))
                .collect::<Option<Vec<_>>>()?;
            (left_args.len() == right_args.len()).then_some(TypeTerm::Application {
                owner: left_owner.clone(),
                arguments,
            })
        }
        (
            TypeTerm::PartialApplication {
                owner: left_owner,
                arguments: left_args,
            },
            TypeTerm::PartialApplication {
                owner: right_owner,
                arguments: right_args,
            },
        ) if left_owner == right_owner && left_args.len() == right_args.len() => {
            let arguments = left_args
                .iter()
                .zip(right_args)
                .map(|(left, right)| merge_optional_terms(left, right))
                .collect::<Option<Vec<_>>>()?;
            if arguments.iter().all(Option::is_some) {
                Some(TypeTerm::Application {
                    owner: left_owner.clone(),
                    arguments: arguments.into_iter().flatten().collect(),
                })
            } else {
                Some(TypeTerm::PartialApplication {
                    owner: left_owner.clone(),
                    arguments,
                })
            }
        }
        (
            TypeTerm::Application { owner, arguments },
            TypeTerm::PartialApplication {
                owner: partial_owner,
                arguments: partial_args,
            },
        )
        | (
            TypeTerm::PartialApplication {
                owner: partial_owner,
                arguments: partial_args,
            },
            TypeTerm::Application { owner, arguments },
        ) if owner == partial_owner && arguments.len() == partial_args.len() => {
            let full = arguments.iter().cloned().map(Some).collect::<Vec<_>>();
            let merged = full
                .iter()
                .zip(partial_args)
                .map(|(left, right)| merge_optional_terms(left, right))
                .collect::<Option<Vec<_>>>()?;
            Some(TypeTerm::Application {
                owner: owner.clone(),
                arguments: merged.into_iter().flatten().collect(),
            })
        }
        _ if left == right => Some(left.clone()),
        _ => None,
    }
}

fn merge_optional_terms(
    left: &Option<TypeTerm>,
    right: &Option<TypeTerm>,
) -> Option<Option<TypeTerm>> {
    match (left, right) {
        (Some(left), Some(right)) => merge_type_terms(left, right).map(Some),
        (Some(term), None) | (None, Some(term)) => Some(Some(term.clone())),
        (None, None) => Some(None),
    }
}

#[cfg(test)]
mod tests {
    fn analyze(source: &str) -> Result<super::super::AnalyzedUnit, super::super::AnalysisFailure> {
        let parsed = crate::reader::read(source).expect("test source reads");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("test source classifies");
        super::super::analyze_strict_source(forms)
    }

    #[test]
    fn test_stored_slot_ordinary_return_contradiction() {
        let error = analyze(
            "(bind (:function (:number) :number) step (fn (:number n) (+ n 2)))\n\
             (func answer :args () :returns :string :body (step 40))",
        )
        .expect_err("a proved number slot cannot supply a string return")
        .to_string();
        assert!(
            error.contains("stored function result :number does not match expected :string"),
            "{error}"
        );
    }

    #[test]
    fn test_stored_slot_skipped_host_operand() {
        let error = analyze(
            "(bind (:function (:number) :number) step (fn (:number n) (+ n 2)))\n\
             (console:log (? true 42 (step \"tea\")))",
        )
        .expect_err("skipped host operands still check stored-slot arguments")
        .to_string();
        assert!(error.contains("does not match expected :number"), "{error}");
    }

    #[test]
    fn test_stored_slot_module_admission() {
        let slot = "(bind (:function (:number) :number) step (fn (:number n) (+ n 2)))";
        for expression in [
            "(? true 42 (step \"tea\"))",
            "(? false 42 (step \"tea\"))",
            "(bind answer (? true 42 (step \"tea\")))",
            "(bind :number answer (? true 42 (step \"tea\")))",
            "(and false (step \"tea\"))",
            "(do (? true 42 (step \"tea\")) 17)",
        ] {
            let source = format!("{slot} {expression}");
            let error = analyze(&source).expect_err(&source).to_string();
            assert!(error.contains("does not match expected :number"), "{error}");
        }
        let source = format!("{slot} (? true 42 (step))");
        let error = analyze(&source).expect_err(&source).to_string();
        assert!(error.contains("argument"), "{error}");
    }

    #[test]
    fn test_stored_slot_match_lexical_evidence() {
        let prefix = "(type (Parcel T) :constructors ((Wrap :T item))) \
            (bind (:Parcel :string) packet (Parcel:Wrap \"tea\")) \
            (bind :number offset 2) \
            (bind (:function (:number) :number) step (fn (:number n) (+ n 2)))";
        for condition in ["true", "false"] {
            for arm in [
                "((Parcel:Wrap offset) (step offset))",
                "((Parcel:Wrap offset) :when (= (step offset) 2) 42) (_ 42)",
                "((Parcel:Wrap offset) (let (saved step) (saved offset)))",
            ] {
                let source =
                    format!("{prefix} (bind answer (? {condition} 42 (match packet {arm})))");
                let error = analyze(&source).expect_err(&source).to_string();
                assert!(
                    error.contains("does not match expected :number"),
                    "{source}: {error}"
                );
            }
            for arm in [
                "((Parcel:Wrap step) (? true 42 (step \"tea\")))",
                "((Parcel:Wrap offset) (let (offset 40) (step offset)))",
                "((Parcel:Wrap other) (step offset))",
                "((Parcel:Wrap offset) :when false 42) (_ (step offset))",
            ] {
                let source =
                    format!("{prefix} (bind answer (? {condition} 42 (match packet {arm})))");
                assert!(analyze(&source).is_ok(), "{source}");
            }
            let source = format!(
                "(type (Parcel T) :constructors ((Wrap :T item))) (bind (:Parcel :number) packet (Parcel:Wrap 40)) \
                 (bind (:function (:number) :number) step (fn (:number n) (+ n 2))) \
                 (bind answer (? {condition} 42 (match packet ((Parcel:Wrap value) (step value)))))"
            );
            assert!(analyze(&source).is_ok(), "{source}");
        }
    }

    #[test]
    fn test_match_payload_does_not_inherit_finite_capture() {
        let prefix = "(type (Parcel T) :constructors ((Wrap :T item))) (bind offset 2)";
        let closure = "(bind (:function (:number) :number) plus (fn (:number n) (+ n offset)))";
        for ty in [":number", ":string"] {
            let value = if ty == ":number" { "40" } else { "\"tea\"" };
            let source = format!(
                "{prefix} (bind (:Parcel {ty}) packet (Parcel:Wrap {value})) \
                 (bind answer (? true 42 (match packet ((Parcel:Wrap offset) (do {closure} (plus 40))))))"
            );
            let error = analyze(&source).expect_err(&source).to_string();
            assert!(
                error.contains("no checked construction evidence"),
                "{source}: {error}"
            );
        }
        for arm in [
            format!("((Parcel:Wrap other) (do {closure} (plus 40)))"),
            format!("((Parcel:Wrap offset) (do (bind offset 2) {closure} (plus 40)))"),
        ] {
            let source = format!(
                "{prefix} (bind (:Parcel :number) packet (Parcel:Wrap 40)) (bind answer (? true 42 (match packet {arm})))"
            );
            assert!(analyze(&source).is_ok(), "{source}");
        }
    }

    #[test]
    fn test_stored_slot_inline_match_subject() {
        let prefix = "(type (Parcel T) :constructors ((Wrap :T item))) \
            (bind (:function (:number) :number) step (fn (:number n) (+ n 2)))";
        for prelude in [
            "",
            "(bind (:Parcel :number) packet (Parcel:Wrap 40)) (bind :number offset 2)",
        ] {
            for condition in ["true", "false"] {
                let source = format!(
                    "{prefix} {prelude} (bind answer (? {condition} 42 \
                     (match (Parcel:Wrap 40) ((Parcel:Wrap value) (step value)))))"
                );
                assert!(analyze(&source).is_ok(), "{source}");
                let source = format!(
                    "{prefix} {prelude} (bind answer (? {condition} 42 \
                     (match (Parcel:Wrap \"tea\") ((Parcel:Wrap value) (step value)))))"
                );
                let error = analyze(&source).expect_err(&source).to_string();
                assert!(
                    error.contains("does not match expected :number"),
                    "{source}: {error}"
                );
            }
        }
    }

    #[test]
    fn test_stored_slot_use_only_preserves_other_admission() {
        let slot = "(bind (:function (:number) :number) step (fn (:number n) (+ n 2)))";
        let generic = "(func (id T) :args (:T x) :returns :T :body x)";
        for prefix in [String::new(), slot.to_owned()] {
            for value in ["id", "(id 1 2)"] {
                let source =
                    format!("{generic} {prefix} (bind n (? true 42 {value})) (console:log n)");
                assert!(analyze(&source).is_ok(), "{source}");
            }
            let source = format!(
                "(type (Box T) :constructors ((Pack :T value))) {prefix} (bind n (? true 42 Box))"
            );
            assert!(analyze(&source).is_ok(), "{source}");
        }
        assert!(analyze(&format!("{slot} (quote (step \"tea\")) (console:log 42)")).is_ok());
        for condition in ["true", "false"] {
            let source = format!("{slot} (console:log (? {condition} (step \"tea\") (step)))");
            let error = analyze(&source).expect_err(&source).to_string();
            assert!(error.contains("does not match expected :number"), "{error}");
            assert!(!error.starts_with("2:36"), "{error}");
            let source =
                format!("{generic} {slot} (bind answer (? {condition} 42 (step (id 40))))");
            assert!(analyze(&source).is_ok(), "{source}");
            let source =
                format!("{generic} {slot} (bind answer (? {condition} 42 (step (id \"tea\"))))");
            let error = analyze(&source).expect_err(&source).to_string();
            assert!(error.contains("conflicting types"), "{error}");
        }
    }

    #[test]
    fn test_stored_slot_flow_and_aliases() {
        let slot = "(bind (:function (:number) :number) step (fn (:number n) (+ n 2)))";
        let erased_result = "(bind (:function (:any) :any) pass (fn (:any x) x)) \
            (func answer :args () :returns :string :body (pass \"safe\"))";
        assert!(analyze(erased_result).is_ok(), "{erased_result}");
        let lexical = format!("{slot} (bind x 40) (console:log (let (y x) (step y)))");
        assert!(analyze(&lexical).is_ok(), "{lexical}");
        for body in [
            "(bind saved step) (bind (:function (:number) :number) again saved) (again 40)",
            "(let (saved step) (do (bind (:function (:number) :number) again saved) (again 40)))",
            "(let (n 40) 0 (step n))",
        ] {
            let source = format!("{slot} (func answer :args () :returns :number :body {body})");
            assert!(analyze(&source).is_ok(), "{source}");
        }
        for body in [
            "(if true (return \"42\")) (step 40)",
            "(if done (return \"x\") (return \"42\")) (step 40)",
            "(if true \"safe\" (step 40))",
        ] {
            let source =
                format!("{slot} (func answer :args (:boolean done) :returns :string :body {body})");
            assert!(analyze(&source).is_ok(), "{source}");
        }
        let source = format!(
            "{slot} (func answer :args (:boolean done) :returns :string :body (if done (return \"x\")) (step 40))"
        );
        let error = analyze(&source)
            .expect_err("implicit fallthrough reaches the slot")
            .to_string();
        assert!(error.contains("does not match expected :string"), "{error}");
        for call in [
            "(step \"tea\")",
            "(console:log (step \"tea\"))",
            "(console:log (? true (step \"tea\") 42))",
        ] {
            let source = format!("{slot} {call}");
            let error = analyze(&source)
                .expect_err("invalid slot argument")
                .to_string();
            assert_eq!(
                error.matches("does not match expected :number").count(),
                1,
                "{source}: {error}"
            );
        }
        let source =
            "(bind (:function (:number) :number) plus (fn (:number n) (let (:any k 2) (+ n k))))";
        let error = analyze(source)
            .expect_err("erased let is not finite proof")
            .to_string();
        assert!(
            error.contains("does not match expected :number") || error.contains("evidence"),
            "{error}"
        );
    }

    #[test]
    fn open_generic_matches_require_an_unguarded_fallback() {
        let prelude = r#"
          (import "./foreign.js" (issue))
          (type (Receipt T) :constructors ((Issued :T value) Pending))
          (bind value (issue true "foreign"))
          (bind alias value)
          (bind copied (obj :tag "Issued" :value "foreign"))
        "#;
        for subject in ["(issue true \"foreign\")", "value", "alias", "copied"] {
            for clauses in [
                "((Receipt:Issued text) text)",
                "((Receipt:Issued text) text) (Receipt:Pending \"pending\")",
                "((Receipt:Issued text) text) (Receipt:Pending \"pending\") (_ :when false \"fallback\")",
            ] {
                let source = format!("{prelude} (console:log (match {subject} {clauses}))");
                let failure = analyze(&source).expect_err(&source);
                assert!(
                    failure
                        .to_string()
                        .contains("unproved generic subject requires an unguarded fallback"),
                    "{source}: {failure}"
                );
            }
            for fallback in ["(_ \"fallback\")", "(remaining \"fallback\")"] {
                let source = format!(
                    "{prelude} (console:log (match {subject} ((Receipt:Issued text) text) (Receipt:Pending \"pending\") {fallback}))"
                );
                analyze(&source).unwrap_or_else(|failure| panic!("{source}: {failure}"));
            }
        }
        let shadow = format!(
            "{prelude} (let (issue (fn (:boolean ready :string text) text)) (match (issue true \"x\") ((Receipt:Issued text) text) (Receipt:Pending \"pending\")))"
        );
        let failure = analyze(&shadow).expect_err("shadowed helper has no owner proof");
        assert!(
            failure.to_string().contains("unguarded fallback"),
            "{failure}"
        );

        for expression in [
            "(console:log (match (JSON:parse \"{}\") ((Receipt:Issued _) \"issued\") (Receipt:Pending \"pending\")))",
            "(let (response (JSON:parse \"{}\")) (console:log (match response ((Receipt:Issued _) \"issued\") (Receipt:Pending \"pending\"))))",
            "(func read :args (:any response) :body (console:log (match response ((Receipt:Issued _) \"issued\") (Receipt:Pending \"pending\"))))",
        ] {
            let source = format!(
                "(type (Receipt T) :constructors ((Issued :T value) Pending)) {expression}"
            );
            let failure = analyze(&source).expect_err(&source);
            assert!(
                failure.to_string().contains("unguarded fallback"),
                "{source}: {failure}"
            );
        }

        let explicit_any = analyze(
            r#"
          (type (Receipt T) :constructors ((Issued :T value) Pending))
          (func read :args (:any value) :body
            (match value ((Receipt:Issued text) text) (Receipt:Pending "pending")))
        "#,
        )
        .expect_err("explicit any retains its diagnostic");
        let message = explicit_any.to_string();
        assert!(
            message.contains("explicit :any subject requires an unguarded fallback"),
            "{message}"
        );
        assert!(!message.contains("unproved generic subject"), "{message}");
    }

    const RESULT_HELPERS: &str = r#"
        (type (Result T E) :constructors ((Ok :T value) (Err :E error)))
        (func (map-error A E F)
          :args ((:Result :A :E) result (:function (:E) :F) convert)
          :returns (:Result :A :F)
          :body (match result
            ((Result:Ok value) (Result:Ok value))
            ((Result:Err problem) (Result:Err (convert problem)))))
        (func (and-then-result A B E)
          :args ((:Result :A :E) result (:function (:A) (:Result :B :E)) next)
          :returns (:Result :B :E)
          :body (match result
            ((Result:Ok value) (next value))
            ((Result:Err problem) (Result:Err problem))))
        (func (map-result A B E)
          :args ((:Result :A :E) result (:function (:A) :B) transform)
          :returns (:Result :B :E)
          :body (match result
            ((Result:Ok value) (Result:Ok (transform value)))
            ((Result:Err problem) (Result:Err problem))))
        (func (fold-result A E R)
          :args ((:Result :A :E) result (:function (:A) :R) on-ok (:function (:E) :R) on-err)
          :returns :R
          :body (match result
            ((Result:Ok value) (on-ok value))
            ((Result:Err problem) (on-err problem))))
    "#;

    #[test]
    fn higher_order_rigid_helpers_and_callbacks() {
        analyze(RESULT_HELPERS).expect("all four unused helper bodies check rigidly");
        let direct = r#"
            (bind (:Result :number :number) reading (Result:Ok 42))
            (bind :string label
              (fold-result
                (map-result
                  (and-then-result
                    (map-error reading (fn (:number code) (template "scale fault " code)))
                    (fn (:number grams)
                      (if (< grams 0)
                        (Result:Err "negative weight")
                        (Result:Ok grams))))
                  (fn (:number grams) (template grams " g")))
                (fn (:string text) text)
                (fn (:string problem) (template "error: " problem))))
        "#;
        analyze(&format!("{RESULT_HELPERS} {direct}")).expect("direct pipeline checks");
    }

    #[test]
    fn higher_order_rejects_invalid_skipped_callbacks_and_rigid_bodies() {
        for source in [
            "(bind (:Result :number :string) r (Result:Err \"bad\")) (map-result r (fn (:string x) x))",
            "(bind (:Result :number :string) r (Result:Ok 1)) (map-error r (fn (:number x) x))",
            "(type (Other T E) :constructors ((Ok :T value) (Err :E error))) (bind (:Result :number :string) r (Result:Err \"bad\")) (and-then-result r (fn (:number x) (Other:Ok x)))",
            "(bind (:Result :number :string) r (Result:Err \"bad\")) (and-then-result r (fn (:number x) (bind (:Result :number :number) next (Result:Ok x)) next))",
            "(bind (:Result :number :string) r (Result:Err \"bad\")) (fold-result r (fn (:number x) x) (fn (:string x) x))",
        ] {
            analyze(&format!("{RESULT_HELPERS} {source}")).expect_err(source);
        }
        let wrong_body =
            RESULT_HELPERS.replace("(Result:Err (convert problem))", "(Result:Err problem)");
        analyze(&wrong_body).expect_err("rigid error conversion cannot be omitted");
    }

    #[test]
    fn higher_order_callback_conflicts_report_slot_and_origins() {
        for (source, slot, first, second) in [
            (
                "(bind (:Result :number :string) r (Result:Err \"bad\")) (bind (:Result :string :string) out (map-result r (fn (:string x) x)))",
                "A",
                ":number",
                ":string",
            ),
            (
                "(bind (:Result :number :number) r (Result:Ok 1)) (map-error r (fn (:boolean x) \"bad\"))",
                "E",
                ":number",
                ":boolean",
            ),
            (
                "(bind (:Result :number :string) r (Result:Ok 1)) (bind :string out (fold-result r (fn (:number x) \"ok\") (fn (:string e) 42)))",
                "R",
                ":string",
                ":number",
            ),
        ] {
            let error = analyze(&format!("{RESULT_HELPERS} {source}"))
                .expect_err("callback conflict")
                .to_string();
            assert!(
                error.contains(&format!("type parameter `{slot}`"))
                    && error.contains("argument")
                    && error.contains(first)
                    && error.contains(second),
                "{error}"
            );
        }
    }

    #[test]
    fn higher_order_computed_callback_results_report_origins() {
        for source in [
            "(func (via A B) :args (:A x (:function (:A) :B) f) :returns :B :body (f x)) (bind :string out (via 4 (fn (:number n) (+ n 1))))",
            "(func (via A B) :args ((:function (:A) :B) f :A x) :returns :B :body (f x)) (bind :string out (via (fn (:number n) (+ n 1)) 4))",
            "(func (via A B) :args (:A x (:function (:A) :B) f) :returns :B :body (f x)) (bind :number out (via 4 (fn (:number n) (String n))))",
        ] {
            let error = analyze(source)
                .expect_err("computed callback result conflicts")
                .to_string();
            assert!(
                error.contains("callback argument")
                    && error.contains("`B`")
                    && error.contains("result context")
                    && error.contains(":number")
                    && error.contains(":string"),
                "{error}"
            );
        }
        let unrelated = analyze(
            "(func (via A B) :args (:A x (:function (:A) :B) f) :returns :B :body (f x)) (bind :number out (via 4 (fn (:number n) (+ \"bad\" 1))))"
        ).expect_err("invalid arithmetic operand").to_string();
        assert!(
            !unrelated.contains("callback argument 2 result depends"),
            "{unrelated}"
        );
        let nested = analyze(&format!(
            "{RESULT_HELPERS} (bind (:Result :number :string) r (Result:Ok 1)) (and-then-result r (fn (:number n) (Result:Err 9)))"
        )).expect_err("callback cannot change the error slot").to_string();
        assert!(
            nested.contains("callback argument 2 result depends")
                && nested.contains("`E`")
                && nested.contains("argument 1")
                && nested.contains(":string")
                && nested.contains(":number"),
            "{nested}"
        );
    }

    #[test]
    fn higher_order_callback_arithmetic_requires_non_nan_evidence() {
        let source = "(bind (:Result :number :string) r (Result:Ok 1))";
        analyze(&format!(
            "{RESULT_HELPERS} {source} (bind (:Result :number :string) out (map-result r (fn (:number n) (+ n 1))))"
        )).expect("adding a finite literal to a proven number");
        for expression in ["(/ 0 0)", "(* 0 (/ 1 0))", "(+ (/ 0 0) 1)"] {
            analyze(&format!(
                "{RESULT_HELPERS} {source} (bind (:Result :number :string) out (map-result r (fn (:number n) {expression})))"
            )).expect_err("unproved arithmetic cannot establish a numeric callback result");
        }
    }

    #[test]
    fn exact_scalar_callbacks_prove_only_bounded_literal_products_and_equality() {
        for body in [
            "(func (scale A) :args (:A tag :number n) :returns :number :body (* n 2))",
            "(func (equal A) :args (:A tag :number n) :returns :boolean :body (= n 2))",
        ] {
            assert!(analyze(body).is_err(), "ordinary generic body: {body}");
        }
        analyze("(func (scaled A) :args (:A tag) :returns (:function (:number) :number) :body (fn (:number n) (* n 2))) (bind twice (scaled true)) (twice 21)")
            .expect("a returned exact callback proves the product");
        for expression in [
            "(* n 2)",
            "(* 2 n)",
            "(* n -2)",
            "(* 0.5 n)",
            "(* n 0.00000001)",
        ] {
            analyze(&format!(
                "(bind (:function (:number) :number) scale (fn (:number n) {expression})) (scale 3)"
            ))
            .expect("a nonzero bounded literal preserves non-NaN numeric evidence");
        }
        for expression in [
            "(* n 0)",
            "(* -0 n)",
            "(* n Infinity)",
            "(* n 9007199254740992)",
            "(* n (+ 1 1))",
            "(* n 2 3)",
            "(+ n n)",
            "(* n \"2\")",
            "(let (* (fn (:number a :number b) \"bad\")) (* n 2))",
        ] {
            assert!(
                analyze(&format!(
                    "(bind (:function (:number) :number) scale (fn (:number n) {expression}))"
                ))
                .is_err(),
                "{expression}"
            );
        }
        let tiny_zero = format!("0.{}1", "0".repeat(400));
        assert!(
            analyze(&format!(
                "(bind (:function (:number) :number) scale (fn (:number n) (* n {tiny_zero})))"
            ))
            .is_err()
        );
        for (input, expression) in [
            (":number", "(= n 42)"),
            (":string", "(= \"42\" n)"),
            (":boolean", "(= n false)"),
        ] {
            analyze(&format!(
                "(bind (:function ({input}) :boolean) same (fn ({input} n) {expression}))"
            ))
            .expect("same scalar equality proves boolean");
        }
        for expression in [
            "(!= n 42)",
            "(= n)",
            "(= n 42 42)",
            "(= n \"42\")",
            "(= n (js:eval \"42\"))",
            "(let (= (fn (:number a :number b) \"bad\")) (= n 42))",
        ] {
            assert!(
                analyze(&format!(
                    "(bind (:function (:number) :boolean) same (fn (:number n) {expression}))"
                ))
                .is_err(),
                "{expression}"
            );
        }
    }

    #[test]
    fn exact_text_callbacks_require_proved_scalar_parts() {
        let check = "(bind (:function (:number) :number) check (fn (:number n) n))";
        for wrapper in ["String", "template"] {
            for part in ["n", "\"tea\"", "false", "(check n)", "(+ n 1)"] {
                analyze(&format!(
                    "{check} (bind (:function (:number) :string) show (fn (:number n) ({wrapper} {part}))) (show 3)"
                )).expect("proved scalar text part");
            }
            for part in [
                "null",
                "#a(3)",
                "(js:eval \"3\")",
                "((fn (:number x) x) n)",
                "((fn (:number x) x) \"bad\")",
                "(check \"bad\")",
                "(+ n \"bad\")",
                "(? true 3 (check \"bad\"))",
            ] {
                assert!(analyze(&format!(
                    "{check} (bind (:function (:number) :string) show (fn (:number n) ({wrapper} {part})))"
                )).is_err(), "{wrapper} {part}");
            }
            assert!(
                analyze(&format!(
                    "(bind (:function (:any) :string) show (fn (:any n) ({wrapper} n)))"
                ))
                .is_err()
            );
            analyze(&format!(
                "(bind (:function (:bigint) :string) show (fn (:bigint n) ({wrapper} n)))"
            ))
            .expect("existing bigint type is a proved text part");
        }
        analyze("(func (show A) :args (:A value) :returns :string :body (template value))")
            .expect("ordinary generic template retains its existing policy");
    }

    #[test]
    fn higher_order_cond_guards_invalidate_fallthrough_and_selected_bodies() {
        let analyze = analyze_mutable;
        let setup = r#"
            (type (Parcel T) :constructors ((Wrap :T item)))
            (func (apply A B) :args (:A start (:function (:A) :B) callback)
              :returns :B :body (callback start))
            (bind (:Parcel :number) packet (Parcel:Wrap 8))
        "#;
        for callback in [
            "(cond ((do (set! current:item \"changed\") true) (match current ((Parcel:Wrap n) n))) (:else 0))",
            "(cond ((do (set! current:item \"changed\") false) 0) (:else (match current ((Parcel:Wrap n) n))))",
            "(cond ((do (set! current:item \"changed\") false) 0) ((> 2 1) (match current ((Parcel:Wrap n) n))) (:else 0))",
            "(if (do (set! current:item \"changed\") true) (match current ((Parcel:Wrap n) n)) 0)",
        ] {
            analyze(&format!(
                "{setup} (bind :number stale (apply packet (fn ((:Parcel :number) current) {callback})))"
            )).expect_err("a guard can mutate the matched input");
        }
        for callback in [
            "(if (> 2 1) (do (set! current:item \"changed\") 0) (match current ((Parcel:Wrap n) n)))",
            "(cond ((> 2 1) (do (set! current:item \"changed\") 0)) (:else (match current ((Parcel:Wrap n) n))))",
            "(do (bind :number snapshot (match current ((Parcel:Wrap n) n))) (set! current:item \"changed\") snapshot)",
        ] {
            analyze(&format!(
                "{setup} (bind :number safe (apply packet (fn ((:Parcel :number) current) {callback})))"
            )).expect("sibling paths and primitive snapshots remain valid");
        }
    }

    #[test]
    fn returned_closures_retain_fixed_instances() {
        let factory = "(func make-step :args () :returns (:function (:number) :number) :body (bind by 2) (fn (:number n) (+ n by)))";
        let generic = "(func (capture A) :args (:A value) :returns (:function () :A) :body (fn () value)) (func (keep A) :args (:A fallback) :returns (:function (:A) :A) :body (fn (:A item) fallback))";
        for neighbor in [
            "",
            "(func (identity A) :args (:A value) :returns :A :body value)",
        ] {
            analyze(&format!(
                "{neighbor} {factory} (bind step (make-step)) (bind saved step) (step 40) (saved 3)"
            ))
            .expect("returned concrete function retains its signature");
            analyze(&format!("{neighbor} {generic} (bind num (capture 42)) (bind text (capture \"tea\")) (bind once (keep 42)) (num) (text) (once 3)"))
                .expect("returned generic function has independent instances");
            for use_site in [
                "(step \"bad\")",
                "(step)",
                "((make-step) \"bad\")",
                "(? true 42 (step \"bad\"))",
            ] {
                analyze(&format!(
                    "{neighbor} {factory} (bind step (make-step)) {use_site}"
                ))
                .expect_err("returned function checks every call");
            }
            analyze(&format!(
                "{neighbor} {generic} (bind once (keep 42)) (once \"bad\")"
            ))
            .expect_err("a stored instance cannot be generalized");
        }
    }

    #[test]
    fn returned_closure_proof_tracks_local_flow_and_capture_lifetime() {
        let factory = "(func make-step :args () :returns (:function (:number) :number) :body (bind by 2) (bind (:function (:number) :number) add (fn (:number n) (+ n by))) add)";
        for neighbor in [
            "",
            "(func (identity A) :args (:A value) :returns :A :body value)",
        ] {
            analyze(&format!("{neighbor} {factory} (func read :args () :returns :number :body (bind local (make-step)) (local 40)) (read)"))
                .expect("ordinary function retains the local factory result");
            for body in [
                "(func read :args () :returns :string :body (bind local (make-step)) (local 40))",
                "(func read :args () :returns :number :body (bind local (make-step)) (bind alias local) (? true 42 (alias \"bad\")))",
                "(? true 42 ((make-step) \"bad\"))",
                "(bind :string text ((make-step) 40))",
            ] {
                assert!(
                    analyze(&format!("{neighbor} {factory} {body}")).is_err(),
                    "{body}"
                );
            }
            for condition in ["true", "false"] {
                let body = format!(
                    "(func bad :args () :returns (:function (:number) :number) :body (? {condition} (fn (:number n) (+ n 2)) (fn (:number n) \"tea\")))"
                );
                assert!(analyze(&format!("{neighbor} {body}")).is_err(), "{body}");
            }
        }
        let capture =
            "(func (capture A) :args (:A value) :returns (:function () :A) :body (fn () value))";
        analyze(&format!("{capture} (bind first (capture 0)) (console:log 1) (bind second (capture false)) (first) (second)"))
            .expect("scalar capture survives unrelated effects");
        for body in [
            "(type (Parcel T) :constructors ((Wrap :T value))) (bind (:Parcel :number) packet (Parcel:Wrap 8)) (bind alias packet) (capture alias)",
            "(func (bad A) :args (:A value) :returns (:function () :A) :body (fn () (let (value 1) value)))",
            "(func (bad A B) :args (:A value :B other) :returns (:function () :A) :body (fn () other))",
            "(func adder :args (:number by) :returns (:function (:number) :number) :body (fn (:number n) (+ n by))) (adder 2)",
        ] {
            assert!(analyze(&format!("{capture} {body}")).is_err(), "{body}");
        }
    }

    #[test]
    fn returned_closure_rigid_lowering_restores_nominal_guards() {
        let unit = analyze(r#"
          (type A :constructors ((Wrap :number value)))
          (func (keep A) :args (:A fallback) :returns (:function (:A) :A) :body (fn (:A item) fallback))
          (func inspect :args (:A item) :returns :number :body 1)
          (bind once (keep 42)) (once 3)
        "#).expect("rigid and nominal annotations have separate scopes");
        let kernel = crate::emitter::emit(&unit, false).expect("emit scoped guards");
        let js = crate::codegen::emit_module_js(&kernel).expect("generate scoped guards");
        assert!(!js.contains("anonymous: arg 'item' expected A"), "{js}");
        assert!(js.contains("inspect: arg 'item' expected A"), "{js}");
    }

    #[test]
    fn higher_order_rigid_guards_invalidate_abstract_values() {
        for body in [
            "(if (change) held held)",
            "(cond ((change) held) (:else held))",
            "(if (change) (return held) (throw \"stop\"))",
            "(cond ((change) (return held)) (:else (throw \"stop\")))",
        ] {
            analyze(&format!(
                "(func (unsafe A) :args (:A held (:function () :boolean) change) :returns :A :body {body})"
            )).expect_err("opaque guards can mutate a captured alias of A");
            analyze(&format!(
                "(func safe :args (:number held (:function () :boolean) change) :returns :number :body {body})"
            )).expect("a numeric snapshot survives an opaque guard");
        }
    }

    #[test]
    fn higher_order_named_generic_callback_is_instantiated_once() {
        let identity = "(func (identity X) :args (:X value) :returns :X :body value)";
        analyze(&format!(
            "{RESULT_HELPERS} {identity} (bind (:Result :number :string) r (Result:Ok 1)) (bind (:Result :number :string) out (map-result r identity))"
        )).expect("named generic callback specializes at the input");
        analyze(&format!(
            "{RESULT_HELPERS} {identity} (bind (:Result :number :string) r (Result:Ok 1)) (bind (:Result :string :string) out (map-result r identity))"
        )).expect_err("one callback instance cannot have different input and output");
        analyze(&format!(
            "{RESULT_HELPERS} (bind (:Result :number :string) r (Result:Ok 1)) {identity} (bind (:function (:number) :number) saved identity) (bind (:Result :number :string) out (map-result r saved))"
        )).expect("a declaration does not invalidate a previously checked value");
        for source in [
            "(func (via A B) :args ((:function (:A) :B) change :A start) :returns :B :body (change start)) (via identity 5)",
            "(func (via A B) :args (:A start (:function (:A) :B) change) :returns :B :body (change start)) (via 5 identity)",
        ] {
            analyze(&format!("{identity} {source}"))
                .expect("named callback can use evidence from either argument order");
        }
    }

    #[test]
    fn higher_order_nested_nominal_callback_and_normal_joins() {
        analyze(&format!(
            "{RESULT_HELPERS} (type (Parcel T) :constructors ((Wrap :T item))) (bind (:Result (:Parcel :number) :string) r (Result:Ok (Parcel:Wrap 8))) (bind (:Result :number :string) out (map-result r (fn ((:Parcel :number) p) (match p ((Parcel:Wrap n) n)))))"
        )).expect("a typed callback may match its nested nominal input");
        for body in ["(if true \"warm\" 99)", "(cond (true \"warm\") (:else 99))"] {
            analyze(&format!(
                "{RESULT_HELPERS} (bind (:Result :number :string) r (Result:Ok 1)) (bind out (map-result r (fn (:number n) {body})))"
            )).expect_err("all normal callback alternatives must agree");
        }
    }

    #[test]
    fn higher_order_callback_effects_do_not_preserve_captured_aliases() {
        let source = r#"
          (func (unsafe-return A E)
            :args ((:Result :A :E) original :A value (:function (:A) :A) change)
            :returns (:Result :A :E)
            :body (do (change value) original))
        "#;
        analyze(&format!("{RESULT_HELPERS} {source}"))
            .expect_err("a callback can mutate an alias captured outside its arguments");
    }

    #[test]
    fn higher_order_opaque_callback_preserves_only_stable_snapshots() {
        for body in [
            "(do (visit value) held)",
            "(do (visit value) (if true held held))",
        ] {
            let source = format!(
                "(type (Parcel T) :constructors ((Wrap :T value))) \
                 (func (tap A B) :args (:A held (:function (:B) :B) visit :B value) :returns :A :body {body}) \
                 (bind (:Parcel :number) packet (Parcel:Wrap 8)) (bind alias packet) \
                 (bind (:Parcel :number) stale (tap packet (fn (:number n) (do (set! alias:value \"changed\") n)) 1))"
            );
            let failure =
                analyze(&source).expect_err("an abstract value may contain mutable references");
            assert!(
                !failure
                    .to_string()
                    .contains("argument to `visit` has no checked type evidence"),
                "{failure}"
            );
        }
        analyze(
            "(func tap :args (:number held (:function (:number) :number) visit :number value) \
             :returns :number :body (do (visit value) held)) (console:log (tap 4 (fn (:number n) n) 1))"
        ).expect("a primitive snapshot survives the callback");
    }

    #[test]
    fn higher_order_primitive_and_callable_arguments_survive_later_effects() {
        analyze(
            r#"
            (func (compose A B C)
              :args (:A start (:function (:A) :B) first (:function (:B) :C) second)
              :returns :C :body (second (first start)))
            (console:log
              (compose
                (do (console:log "input") 4)
                (do (console:log "first handler") (fn (:number n) (do (console:log "first") (String n))))
                (do (console:log "second handler") (fn (:string s) (do (console:log "second") (template s "!"))))))
            "#,
        )
        .expect("selected primitive and checked function values survive later effects");
    }

    #[test]
    fn higher_order_threaded_pipeline_checks_all_variants() {
        let source = format!(
            r#"{RESULT_HELPERS}
          (bind (:Result :number :number) reading (Result:Ok 42))
          (bind :string label
            (-> reading
              (map-error (fn (:number code) (template "scale fault " code)))
              (and-then-result
                (fn (:number grams)
                  (if (< grams 0) (Result:Err "negative weight") (Result:Ok grams))))
              (map-result (fn (:number grams) (template grams " g")))
              (fold-result (fn (:string text) text)
                           (fn (:string problem) (template "error: " problem)))))
        "#
        );
        for reading in ["(Result:Ok 42)", "(Result:Err 7)", "(Result:Ok -1)"] {
            let variant = source.replace("(Result:Ok 42)", reading);
            analyze(&variant).expect("threaded pipeline checks its expanded calls");
        }
        let invalid = source
            .replace(
                "(fn (:number grams) (template grams \" g\"))",
                "(fn (:string grams) (template grams \" g\"))",
            )
            .replace("(Result:Ok 42)", "(Result:Err 7)");
        analyze(&invalid).expect_err("skipped transform still checks its input");
    }

    #[test]
    fn rank_one_definitions_and_fresh_calls() {
        let identity = "(func (identity A) :args (:A value) :returns :A :body value)";
        let unit = analyze(&format!(
            "{identity} (bind :number n (identity 1)) (bind :string s (identity \"x\"))"
        ))
        .expect("identity admits independent instances");
        let kernel = crate::emitter::emit(&unit, false).expect("generic function emits");
        let js = crate::codegen::emit_module_js(&kernel).expect("JS emits");
        assert!(js.contains("identity"));
        assert!(!js.contains("instanceof A"));
        assert!(analyze("(func (identity A) :args (:A value) :returns :A :body 1)").is_err());
        assert!(analyze(&format!("{identity} (bind leaked identity)")).is_err());
        assert!(
            analyze(&format!(
                "{identity} (bind (:function (:number) :number) copy identity) (copy 1)"
            ))
            .is_ok()
        );
        assert!(
            analyze(&format!(
                "{identity} (bind (:function (:number) :number) copy identity) (copy \"x\")"
            ))
            .is_err()
        );
        assert!(analyze(&format!(
            "{identity} (bind (:function (:number) :number) copy identity) (bind alias copy) (func bad :args () :returns :number :body (alias \"x\"))"
        )).is_err());
    }

    #[test]
    fn rank_one_context_and_repeated_parameters() {
        let option = "(type (Option T) :constructors ((Some :T value) None))";
        let empty = "(func (empty A) :args () :returns (:Option :A) :body Option:None)";
        analyze(&format!(
            "{option} {empty} (bind (:Option :number) ready (empty))"
        ))
        .expect("context supplies empty instance");
        assert!(analyze(&format!("{option} {empty} (bind missing (empty))")).is_err());
        let same = "(func (same A) :args (:A x :A y) :returns :A :body x)";
        assert!(analyze(&format!("{same} (same 1 2)")).is_ok());
        assert!(analyze(&format!("{same} (same 1 \"x\")")).is_err());
    }

    #[test]
    fn rank_one_scopes_and_argument_effects() {
        let identity = "(func (identity A) :args (:A value) :returns :A :body value)";
        analyze(&format!(
            "{identity} (console:log (identity (if (do (console:log \"once\") true) 17 18)))"
        ))
        .expect("effectful condition with scalar result");
        let fixed = format!("{identity} (bind (:function (:number) :number) fixed identity)");
        analyze(&format!("{fixed} (func use :args () :returns :string :body (let (fixed (fn (:string x) x)) (fixed \"tea\")))")).expect("let shadows outer slot");
        assert!(
            analyze(&format!(
                "{identity} (func use :args () :returns :number :body (identity 1 2))"
            ))
            .is_err()
        );
        assert!(
            analyze(
                "(type (Option T) :constructors ((Some :T value) None))
            (func (first A B) :args (:A x :B y) :returns :A :body x)
            (bind (:Option :number) box (Option:Some 17))
            (bind (:Option :number) wrong (first box (do (set! box:value \"bad\") 1)))"
            )
            .is_err()
        );
    }

    #[test]
    fn constructor_and_callable_mismatch_diagnostic_wording() {
        let old = analyze("(type (Option T) :constructors ((Some :T value) None)) (bind (:Option :number) bad (Option:Some \"x\"))")
            .expect_err("incompatible constructor payload");
        assert!(
            old.to_string()
                .contains("constructor payload type :string does not match expected :number"),
            "{old}"
        );
        let callable = analyze("(func (bad A) :args (:A x) :returns :A :body 1)")
            .expect_err("rigid callable parameter");
        assert!(
            callable
                .to_string()
                .contains("value type :number does not match expected type parameter A of bad"),
            "{callable}"
        );
    }

    #[test]
    fn rank_one_relationship_diagnostic_origins() {
        let repeated =
            analyze("(func (choose A) :args (:A x :A y) :returns :A :body x) (choose 17 \"tea\")")
                .expect_err("repeated parameter conflict")
                .to_string();
        assert!(
            repeated.contains("type parameter `A` of `choose`")
                && repeated.contains("argument 1 at")
                && repeated.contains(":number")
                && repeated.contains("argument 2 at")
                && repeated.contains(":string"),
            "{repeated}"
        );
        let result = analyze("(func (identity A) :args (:A value) :returns :A :body value) (bind :string wrong (identity 17))").expect_err("result context conflict").to_string();
        assert!(
            result.contains("type parameter `A` of `identity`")
                && result.contains("result context at")
                && result.contains(":string")
                && result.contains("argument 1 at")
                && result.contains(":number"),
            "{result}"
        );
        let missing = analyze("(type (Option T) :constructors ((Some :T value) None)) (func (empty A) :args () :returns (:Option :A) :body Option:None) (bind waiting (empty))").expect_err("missing type evidence").to_string();
        assert!(
            missing.contains("cannot infer type parameter `A` of `empty`")
                && missing.contains("typed bind"),
            "{missing}"
        );
        let mutual = analyze("(func (first A) :args (:A x) :returns :A :body (second x)) (func (second B) :args (:B x) :returns :B :body (first x))").expect_err("mutual recursion").to_string();
        assert!(
            mutual.contains("mutually recursive parametric functions")
                && mutual.contains("first, second"),
            "{mutual}"
        );
    }

    fn analyze_with_frozen_owner(
        source: &str,
        owner: &str,
    ) -> Result<super::super::AnalyzedUnit, super::super::AnalysisFailure> {
        let parsed = crate::reader::read(source).expect("test source reads");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("test source classifies");
        super::super::analyze_strict_source_with_frozen_outer(forms, owner)
    }

    // The named profile freezes only its selected owner. Use this route for
    // the tests that specifically exercise writable producer invalidation.
    fn analyze_mutable(
        source: &str,
    ) -> Result<super::super::AnalyzedUnit, super::super::AnalysisFailure> {
        analyze_with_frozen_owner(
            &format!("{source} (type MutableControlMarker :constructors (MarkerCase))"),
            "MutableControlMarker",
        )
    }

    const OPTION: &str = "(type (Option T) :constructors ((Some :T value) None))\n";
    const RESULT: &str = "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n";

    #[test]
    fn test_recursive_match_sibling_bodies_do_not_invalidate_each_other() {
        let source = "(type (List T) :constructors (Nil (Cons :T head (:List :T) tail)))\n\
            (func use-number :args (:number value) :returns :number :body value)\n\
            (bind (:List :number) tail (List:Cons 2 List:Nil))\n\
            (bind (:List :number) values (List:Cons 1 tail))\n\
            (console:log (match values\n\
              (List:Nil 0)\n\
              ((List:Cons head List:Nil) (use-number head))\n\
              ((List:Cons head (List:Cons next rest)) (use-number next))))";
        analyze(source).expect("mutually exclusive bodies preserve the later nested proof");
        analyze_with_frozen_owner(source, "List")
            .expect("frozen recursive owners preserve the later nested proof");
    }

    #[test]
    fn test_match_effects_reach_fallthrough_and_outer_aliases() {
        let analyze = analyze_mutable;
        let prelude = "(type (Option T) :constructors ((Some :T value) None))\n\
            (type (Crate T) :constructors ((Packed (:Option :T) child)))\n\
            (func change-child :args (:any child) :returns :boolean :body\n\
              (Reflect:set child \"value\" \"changed\") false)\n\
            (func read-option :args ((:Option :number) item) :returns :number :body 0)\n\
            (bind (:Option :number) original (Option:Some 7))\n\
            (bind alias original)\n\
            (bind (:Crate :number) outer (Crate:Packed original))\n";
        for tail in [
            "(console:log (match outer\n\
              (_ :when (change-child alias) 0)\n\
              ((Crate:Packed child) (read-option child))))",
            "(console:log (match outer\n\
              ((Crate:Packed child) (change-child child))))\n\
              (console:log (read-option alias))",
        ] {
            let source = format!("{prelude}{tail}");
            for result in [
                analyze(&source),
                analyze_with_frozen_owner(&source, "Crate"),
            ] {
                let failure = result.expect_err("a changed child cannot retain its applied proof");
                let message = failure.to_string();
                assert!(
                    message.contains("no checked construction evidence")
                        || message.contains("no checked evidence"),
                    "{tail}: {message}"
                );
            }
        }
    }

    #[test]
    fn nominal_payloads_preserve_owner_and_fixed_fields() {
        let declarations = "(type Parcel :constructors ((Box :number mass) Unsent))\n\
            (type Decoy :constructors ((OtherBox :number mass) OtherUnsent))\n\
            (type (Pocket T) :constructors ((Packed :T item) Empty))\n\
            (type (Delivery T) :constructors ((Arrived (:Pocket :T) contents) Delayed))";
        let positive = "(bind boxed (Parcel:Box 7)) (bind alias boxed)\n\
            (bind (:Pocket :Parcel) wrapped (Pocket:Packed alias))\n\
            (bind (:Delivery :Parcel) arrived (Delivery:Arrived wrapped))";
        analyze(&format!("{declarations}\n{positive}")).expect("checked nominal payload");
        for negative in [
            "(bind (:Pocket :Parcel) value (Pocket:Packed (Decoy:OtherBox 7)))",
            "(bind (:Pocket :Parcel) value (Pocket:Packed (obj :tag \"Box\" :mass 7)))",
            "(bind (:Pocket :Parcel) value (Pocket:Packed (Parcel:Box \"bad\")))",
            "(bind (:Pocket :Parcel) value (Pocket:Packed (Parcel:Box 7 8)))",
            "(bind (:Delivery :Parcel) value (Delivery:Arrived (Pocket:Packed (Decoy:OtherBox 7))))",
        ] {
            assert!(
                analyze(&format!("{declarations}\n{negative}")).is_err(),
                "{negative}"
            );
        }
        let later_child = "(type Label :constructors ((Named :number first :any second)))\n\
            (type (Pocket T) :constructors ((Packed :T item) Empty))\n\
            (bind raw (JSON:parse \"7\"))\n\
            (bind wrapped (Label:Named raw (Pocket:Packed (JSON:parse \"7\"))))";
        assert!(analyze(later_child).is_err());
    }

    #[test]
    fn test_generic_some_infers_literal_payload_and_keeps_nominal_owner() {
        let unit = analyze(&format!("{OPTION}(bind some (Option:Some 42))"))
            .expect("Some's direct primitive payload supplies T");
        let kernel = crate::emitter::emit(&unit, false).expect("native source emits");
        let js = crate::codegen::emit_module_js(&kernel).expect("native JS emits");
        assert!(js.contains("Option"));
        assert!(js.contains("some"));
    }

    #[test]
    fn test_guarded_property_capture_proves_only_the_exact_number_constructor_branch() {
        let positive = format!(
            "{OPTION}\
             (bind raw (obj :grams 7))\
             (bind payload (get raw \"grams\"))\
             (bind (:Option :number) restored\
               (if (and (= (js:typeof payload) \"number\") (= payload payload))\
                 (Option:Some payload)\
                 Option:None))"
        );
        analyze(&positive).expect("the exact positive guard validates the captured payload");

        let missing_nan_guard = positive.replace("(= payload payload)", "true");
        let reread = positive.replace("(Option:Some payload)", "(Option:Some (get raw \"grams\"))");
        let wrong_capture = positive.replace("(js:typeof payload)", "(js:typeof raw:grams)");
        let false_branch = positive
            .replacen("(Option:Some payload)", "Option:None", 1)
            .replacen("Option:None))", "(Option:Some payload)))", 1);
        let shadowed_operator = positive.replace("(bind raw", "(bind and true) (bind raw");

        for (label, source) in [
            ("missing NaN guard", missing_nan_guard),
            ("host property reread", reread),
            ("different guard capture", wrong_capture),
            ("construction in false branch", false_branch),
            ("shadowed boolean operator", shadowed_operator),
        ] {
            let failure = analyze(&source).expect_err(label);
            assert!(
                failure
                    .to_string()
                    .contains("cannot establish the payload type"),
                "{label}: {failure}"
            );
        }
    }

    #[test]
    fn test_guarded_reconstruction_preserves_unrelated_and_supplied_applied_arguments() {
        let preserves_unrelated = format!(
            "{OPTION}\
             (func show-two :args ((:Option :number) rebuilt (:Option :number) untouched) :body\
               (console:log rebuilt:value untouched:value))\
             (bind host (obj :value 7))\
             (bind candidate host:value)\
             (bind (:Option :number) untouched (Option:Some 9))\
             (bind (:Option :number) rebuilt\
               (if (and (= (js:typeof candidate) \"number\") (= candidate candidate))\
                 (Option:Some candidate)\
                 Option:None))\
             (show-two rebuilt untouched)"
        );
        analyze(&preserves_unrelated)
            .expect("the pure exact guard preserves an unrelated applied bind fact");

        let supplied_other_argument = format!(
            "{OPTION}{RESULT}\
             (bind host (obj :value 7))\
             (bind candidate host:value)\
             (bind (:Result :number :string) rebuilt\
               (if (and (= (js:typeof candidate) \"number\") (= candidate candidate))\
                 (Result:Ok candidate)\
                 (Result:Err \"invalid\")))"
        );
        analyze(&supplied_other_argument)
            .expect("the typed applied context supplies Result's other parameter");

        let kebab_case_capture = format!(
            "{OPTION}\
             (bind my-host (obj :value 7))\
             (bind candidate my-host:value)\
             (bind (:Option :number) rebuilt\
               (if (and (= (js:typeof candidate) \"number\") (= candidate candidate))\
                 (Option:Some candidate)\
                 Option:None))"
        );
        analyze(&kebab_case_capture)
            .expect("kebab-case Source bindings remain eligible property receivers");
    }

    #[test]
    fn test_typed_bind_context_resolves_empty_case_and_erases_arguments() {
        let unit = analyze(&format!(
            "{OPTION}(bind (:Option :number) n Option:None)\n\
             (bind (:Option :string) s Option:None)\n\
             (console:log n s)"
        ))
        .expect("the same singleton can carry distinct static instances");
        let kernel = crate::emitter::emit(&unit, false).expect("native source emits");
        let js = crate::codegen::emit_module_js(&kernel).expect("native JS emits");
        assert_eq!(js.matches("const Option =").count(), 1, "{js}");
        assert!(js.contains("Option.None"));
        assert!(js.contains("console.log(n, s)"));
    }

    #[test]
    fn test_untyped_empty_case_rejects_unresolved_type_parameter() {
        let failure = analyze(&format!("{OPTION}(bind missing Option:None)"))
            .expect_err("None cannot infer T without context");
        assert!(failure.to_string().contains("Option.T"));
        assert!(failure.to_string().contains("typed bind"));
    }

    #[test]
    fn test_type_application_rejects_monomorphic_owner_without_generic_graph() {
        let failure = analyze(
            "(type Reading :constructors ((Sample :number value)))\n\
             (bind (:Reading :number) sample (Reading:Sample 42))",
        )
        .expect_err("applications are validated even without any generic declarations");
        assert!(
            failure
                .to_string()
                .contains("does not name a local parameterized owner")
        );
    }

    #[test]
    fn test_callable_return_and_parameter_contexts_check_both_adt_families() {
        analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (func none :args () :returns (:Option :number) :body Option:None)\n\
             (func ok :args () :returns (:Result :number :string) :body (Result:Ok 42))\n\
             (func accept-option :args ((:Option :number) value) :body (console:log value:tag))\n\
             (func accept-result :args ((:Result :number :string) value) :body (console:log value:tag))\n\
             (func accept-option-some :args ((:Option :number) value) :body (console:log value:value))\n\
             (func accept-result-ok :args ((:Result :number :string) value) :body (console:log value:value))\n\
             (func with-count :args (:number count (:Option :number) value) :body (console:log count value:tag))\n\
             (accept-option Option:None)\n\
             (accept-option-some (Option:Some 42))\n\
             (accept-result (Result:Err \"missing\"))\n\
             (accept-result-ok (Result:Ok 42))\n\
             (with-count 2 (Option:Some 3))\n\
             (console:log (none) (ok))",
        )
        .expect("fully applied callable boundaries check directly constructed cases");
    }

    #[test]
    fn test_callable_parameter_context_reaches_direct_call_inside_ordinary_expression() {
        analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (func f :args ((:Option :number) value) :body value)\n\
             (console:log (get (f Option:None) \"tag\"))",
        )
        .expect("a direct call's parameter context applies inside ordinary surrounding calls");
    }

    #[test]
    fn test_question_conditional_reports_payload_conflict_before_generic_evidence() {
        let failure = analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (bind (:Option :string) value (? (Boolean 1) Option:None (Option:Some 42)))",
        )
        .expect_err("both reachable branches must agree with the applied bind context");
        assert!(failure.to_string().contains("Option.T"));
        assert!(
            !failure
                .to_string()
                .contains("no checked construction evidence")
        );
    }

    #[test]
    fn test_callable_return_context_checks_join_and_abrupt_alternative() {
        analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (func make :args () :returns (:Option :number) :body\n\
               (if true (Option:Some 42) (throw (new Error \"stop\"))))",
        )
        .expect("return contexts check normal exits and ignore abrupt alternatives");

        let failure = analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (func make :args () :returns (:Option :number) :body\n\
             (if flag (Option:Some 42) (return (Option:Some \"wrong\"))))",
        )
        .expect_err("explicit return expressions inside branch bodies are checked");
        assert!(failure.to_string().contains("Option.T"));
    }

    #[test]
    fn test_callable_contexts_reject_wrong_payloads_and_do_not_infer_call_results() {
        let analyze = analyze_mutable;
        for source in [
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (func wrong :args () :returns (:Option :number) :body (Option:Some \"wrong\"))",
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (func accept :args ((:Option :number) value) :body value)\n\
             (accept (Option:Some \"wrong\"))",
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (func make :args () :returns (:Option :number) :body Option:None)\n\
             (bind (:Option :number) value (make))",
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (func foreign :args () :returns (:Option :number) :body external-value)",
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (func mutate :args ((:Option :number) value) :returns (:Option :number) :body\n\
               (do (Object:assign value (obj :value \"wrong\")) value))",
        ] {
            analyze(source)
                .expect_err("callable contexts reject mismatch and do not create result facts");
        }
    }

    #[test]
    fn test_applied_signature_alias_is_diagnosed_instead_of_skipped() {
        let failure = analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (func accept :args ((:Option :number) value) :body value)\n\
             (bind alias accept)\n\
             (accept Option:None)",
        )
        .expect_err("a callable alias cannot reuse a checked direct signature");
        assert!(
            failure
                .to_string()
                .contains("not a checked direct local callable")
        );
    }

    #[test]
    fn test_stable_direct_producer_selects_bind_at_checking() {
        let prefix = r#"
          (import "@lykn/fp" (>>=))
          (type (Option T) :constructors ((Some :T value) None)
            :implements ((>>= join-option)))
          (func (join-option A B)
            :args ((:Option :A) option (:function (:A) (:Option :B)) next)
            :returns (:Option :B)
            :body (match option ((Option:Some value) (next value)) (Option:None Option:None)))
          (bind (:function (:number) (:Option :string)) describe
            (fn (:number n) (Option:Some (String n))))
        "#;
        let producer =
            "(func stamp :args (:number n) :returns (:Option :number) :body (Option:Some n))";
        for neighbour in ["", "(func (identity A) :args (:A a) :returns :A :body a)"] {
            let unit = analyze(&format!(
                "{prefix}{producer}{neighbour}(bind value (>>= (stamp 0) describe))"
            ))
            .expect("a checked scalar producer supplies its own result");
            assert_eq!(unit.fp_calls.len(), 1);
        }
        for invalid in [
            "(func stamp :args () :returns (:Option :number) :body (Option:Some \"bad\")) (>>= (stamp) describe)",
            "(func stamp :args (:number n) :returns (:Option :number) :body (Option:Some n)) (>>= (stamp \"bad\") describe)",
            "(func stamp :args (:number n) :returns (:Option :number) :body (Option:Some n)) (>>= (stamp) describe)",
            "(type (Other T) :constructors ((Some :T value))) (func stamp :args () :returns (:Option :number) :body (Other:Some 0)) (>>= (stamp) describe)",
        ] {
            analyze(&format!("{prefix}{invalid}"))
                .expect_err("invalid producer cannot supply selection");
        }
    }

    #[test]
    fn test_applied_callable_with_generic_neighbor_and_fp_import() {
        analyze(
            "(import \"@lykn/fp\" ((alias >>= wrap-it)))\n\
             (type (Fault T) :constructors ((Bad :T value)))\n\
             (func wrapIt :args (:number n) :returns (:Fault :number) :body (Fault:Bad n))\n\
             (wrapIt -1)",
        )
        .expect("distinct source names do not shadow the compiler-only FP import");
        let producer = "(type (Fault T) :constructors ((Bad :T value)))\n\
            (func wrap :args (:number n) :returns (:Fault :number) :body (Fault:Bad n))\n\
            (console:log (JSON:stringify (wrap -1)))";
        let generic = "(func (identity A) :args (:A a) :returns :A :body a)\n";
        let import = "(import \"@lykn/fp\" (>>=))\n";
        for prefix in [
            String::new(),
            generic.into(),
            import.into(),
            format!("{import}{generic}"),
        ] {
            analyze(&format!("{prefix}{producer}"))
                .expect("unrelated declarations preserve the direct applied callable");
        }
    }

    #[test]
    fn test_fp_body_uses_definition_local_callable_facts() {
        let declaration = r#"
          (import "@lykn/fp" (>>=))
          (type (Option T) :constructors ((Some :T value) None)
            :implements ((>>= join-option)))
          (func (join-option A B)
            :args ((:Option :A) option (:function (:A) (:Option :B)) next)
            :returns (:Option :B)
            :body (match option ((Option:Some v) (next v)) (Option:None Option:None)))
        "#;
        let stages = r#"
          (bind (:function (:string) (:Option :number)) lookup
            (fn (:string key) (if (= key "zero") (Option:Some 0) Option:None)))
          (bind (:function (:number) (:Option :string)) describe
            (fn (:number n) (Option:Some (String n))))
        "#;
        let reader = r#"
          (func read :args (:string key) :returns (:Option :string)
            :body (>>= (lookup key) describe))
        "#;
        let unit = analyze(&format!("{declaration}{stages}{reader}"))
            .expect("a reader is checked without a later caller");
        assert_eq!(unit.fp_calls.len(), 1);
        let broad = reader.replace("(:Option :string)", ":object");
        let unit = analyze(&format!("{declaration}{stages}{broad}"))
            .expect("a broad return still selects its operation");
        assert_eq!(unit.fp_calls.len(), 1);
        let unit = analyze(&format!(
            "{declaration}{stages}(bind read (fn (:string key) (>>= (lookup key) describe)))"
        ))
        .expect("a typed closure selects its operation without a later caller");
        assert_eq!(unit.fp_calls.len(), 1);
        for source in [
            format!("{declaration}{reader}{stages}"),
            format!(
                "{declaration}{stages}{}",
                reader.replace(":string key", ":number key")
            ),
            format!(
                "{declaration}{stages}{}",
                reader.replace("(:Option :string)", "(:Option :number)")
            ),
            format!(
                "{declaration}{stages}{}",
                reader.replace("(:Option :string)", ":number")
            ),
            format!(
                "{declaration}{stages}{}",
                reader.replace("(lookup key)", "(let (lookup 1) (lookup key))")
            ),
            format!(
                "{declaration}{stages}{}",
                reader.replace(":string key", ":any key")
            ),
        ] {
            assert!(
                analyze(&source).is_err(),
                "unproved body accepted: {source}"
            );
        }
    }

    #[test]
    fn test_fp_body_rejects_unchecked_ordinary_call_edges_by_slot() {
        let prefix = r#"
          (import "@lykn/fp" (>>=))
          (type (Option T) :constructors ((Some :T value) None)
            :implements ((>>= join-option)))
          (func (join-option A B)
            :args ((:Option :A) option (:function (:A) (:Option :B)) next)
            :returns (:Option :B)
            :body (match option ((Option:Some v) (next v)) (Option:None Option:None)))
          (bind (:function (:string) (:Option :number)) lookup
            (fn (:string key) (if (= key "fast") (Option:Some 0) Option:None)))
          (bind (:function (:number) (:Option :string)) describe
            (fn (:number n) (Option:Some (String n))))
        "#;
        for (reader, good, correct_wrapper, bad) in [
            (
                "(func read :args ((:Option :number) input) :returns (:Option :string) :body (>>= input describe))",
                "(read (Option:Some 2))",
                "(invoke (Option:Some 2))",
                "(invoke (obj :tag \"Some\" :value \"bad\"))",
            ),
            (
                "(func read :args (:string key) :returns (:Option :string) :body (>>= (lookup key) describe))",
                "(read \"fast\")",
                "(invoke \"fast\")",
                "(invoke 7)",
            ),
        ] {
            analyze(&format!("{prefix}{reader}")).expect("declared-only reader");
            analyze(&format!("{prefix}{reader}{good}")).expect("checked direct call");
            let invoke = "(func invoke :args (:any raw) :returns :object :body (read raw))";
            for caller in ["", correct_wrapper, bad] {
                let failure = analyze(&format!("{prefix}{reader}{invoke}{caller}"))
                    .expect_err("an unchecked caller cannot supply the reader's proof");
                assert!(
                    failure.to_string().contains(
                        "composition operand uses an unproved formal at an unchecked call boundary"
                    ),
                    "{failure}"
                );
            }
        }
        analyze(&format!(
            r#"{prefix}
          (func read :args (:string key :any spare) :returns (:Option :string)
            :body (>>= (lookup key) describe))
          (func invoke :args (:any raw) :returns :object :body (read "fast" raw))
        "#
        ))
        .expect("an unrelated opaque slot does not taint a literal key");
        let reader = "(func read :args (:string key) :returns (:Option :string) :body (>>= (lookup key) describe))";
        let wrapper = "(func invoke :args (:string key) :returns :object :body (read key))";
        for caller in ["", "(invoke \"fast\")"] {
            analyze(&format!("{prefix}{reader}{wrapper}{caller}"))
                .expect("a fixed written scalar formal proves direct forwarding");
        }
        for wrapper in [
            "(func invoke :args (:any key) :returns :object :body (read key))",
            "(func invoke :args (:string key) :returns :object :body (let ((key 7)) (read key)))",
            "(func invoke :args (:string key) :returns :object :body ((fn (:number key) (read key)) 7))",
            "(func invoke :args (:string key) :returns :object :body (read))",
            "(func invoke :args (:string key) :returns :object :body (read ...key))",
            "(func invoke :args (:string key) :returns :object :body (read key 7))",
            "(func invoke :args ((rest :string key)) :returns :object :body (read key))",
            "(func invoke :args ((default :string key \"fast\")) :returns :object :body (read key))",
        ] {
            let failure = analyze(&format!("{prefix}{reader}{wrapper}"))
                .expect_err("unsupported forwarding cannot establish the reader's proof");
            assert!(
                failure
                    .to_string()
                    .contains("unproved formal at an unchecked call boundary"),
                "{wrapper}: {failure}"
            );
        }
        let wrong = analyze(&format!(
            "{prefix}{reader}(func invoke :args (:number key) :returns :object :body (read key))"
        ))
        .expect_err("a written number cannot prove a string");
        assert!(
            wrong.to_string().contains("contradictory written scalar"),
            "{wrong}"
        );
    }

    #[test]
    fn test_applied_callable_rejects_generic_body_escape_and_collisions() {
        let producer = "(type (Fault T) :constructors ((Bad :T value)))\n\
            (func wrap :args (:number n) :returns (:Fault :number) :body (Fault:Bad n))\n";
        for neighbor in [
            "(func (identity A) :args (:A a) :returns :A :body (do wrap a))",
            "(func (identity A) :args (:A wrap) :returns :A :body wrap)",
            "(func wrap :args (:number n) :returns (:Fault :number) :body (Fault:Bad n))",
            "(func (wrap A) :args (:A a) :returns :A :body a)",
            "(bind alias wrap)",
            "(import \"@lykn/fp\" ((alias >>= wrap)))",
        ] {
            let failure = analyze(&format!("{producer}{neighbor}"))
                .expect_err("a real escape or collision cannot retain a direct signature");
            assert!(
                failure
                    .to_string()
                    .contains("not a checked direct local callable"),
                "{neighbor}: {failure}"
            );
        }
    }

    #[test]
    fn test_applied_callable_keeps_contract_and_rejects_invalid_imports() {
        let prefix = "(type (Fault T) :constructors ((Bad :T value)))\n\
            (func wrap :args (:number n) :returns (:Fault :number) :body (Fault:Bad n))\n";
        for (call, reason) in [
            (
                "(wrap \"wrong\")",
                "constructor payload type :string does not match expected :number",
            ),
            (
                "(wrap)",
                "applied-signature function `wrap` expects 1 arguments, got 0",
            ),
            (
                "(wrap 1 2)",
                "applied-signature function `wrap` expects 1 arguments, got 2",
            ),
        ] {
            let failure = analyze(&format!("{prefix}{call}"))
                .expect_err("direct calls still check the argument contract");
            assert!(failure.to_string().contains(reason), "{call}: {failure}");
        }
        let wrong_result = analyze(
            "(type (Fault T) :constructors ((Bad :T value)))\n\
             (func wrap :args (:number n) :returns (:Fault :number) :body (Fault:Bad \"wrong\"))",
        )
        .expect_err("the declared result remains checked");
        assert!(
            wrong_result.to_string().contains("Fault.T"),
            "{wrong_result}"
        );
        for import in [
            "(import \"@lykn/fp\" (unknown))",
            "(import \"@lykn/fp\" (>>= >>=))",
            "(kernel:import \"@lykn/fp\" (>>=))",
        ] {
            let parsed = crate::reader::read(&format!("{import}\n{prefix}"))
                .expect("malformed import still reads");
            let resolved = crate::resolver::resolve(&parsed);
            match crate::classifier::classify_with_options(
                &resolved,
                crate::classifier::ClassifierOptions {
                    strict: true,
                    kernel_only: false,
                },
            ) {
                Err(diagnostics) => assert!(
                    diagnostics
                        .iter()
                        .any(|diagnostic| diagnostic.message.contains("import")
                            || diagnostic.message.contains("@lykn/fp")),
                    "{import}: {diagnostics:?}"
                ),
                Ok(forms) => {
                    let failure = super::super::analyze_strict_source(forms)
                        .expect_err("unsupported import cannot establish eligibility");
                    assert!(
                        failure
                            .to_string()
                            .contains("not a checked direct local callable"),
                        "{import}: {failure}"
                    );
                }
            }
        }
        let unknown = analyze(&format!("(kernel:debugger)\n{prefix}"))
            .expect_err("unrecognised passthrough remains conservative");
        assert!(
            unknown
                .to_string()
                .contains("not a checked direct local callable"),
            "{unknown}"
        );
    }

    #[test]
    fn test_result_ok_requires_error_context_but_typed_bind_supplies_it() {
        let ambiguous = analyze(&format!("{RESULT}(bind answer (Result:Ok 42))"))
            .expect_err("Ok cannot choose Result.E");
        assert!(ambiguous.to_string().contains("Result.E"));

        analyze(&format!(
            "{RESULT}(bind (:Result :number :string) answer (Result:Ok 42))"
        ))
        .expect("the complete typed bind supplies the absent error argument");
    }

    #[test]
    fn test_typed_bind_rejects_conflicting_payload_and_accepts_explicit_any() {
        let mismatch = analyze(&format!(
            "{OPTION}(bind (:Option :number) wrong (Option:Some \"tea\"))"
        ))
        .expect_err("typed context must reject the incompatible payload");
        assert!(mismatch.to_string().contains("Option.T"));

        analyze(&format!(
            "{OPTION}(bind (:Option :any) dynamic (Option:Some \"tea\"))"
        ))
        .expect("explicit any is a dynamic choice, not inferred recovery");
    }

    #[test]
    fn test_typed_bind_rejects_initializer_without_constructor_evidence() {
        let failure = analyze(&format!("{OPTION}(bind (:Option :number) wrong 42)"))
            .expect_err("a typed application does not make a primitive an Option");
        assert!(failure.to_string().contains("Option"));
    }

    #[test]
    fn test_applied_match_projects_arm_payload_and_checks_typed_sink() {
        analyze(
            "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (bind (:Result :number :string) result (Result:Ok 0))\n\
             (bind (:Result :string :number) text-result (Result:Err 7))\n\
             (bind :number grams\n\
               (match result\n\
                 ((Result:Ok value) value)\n\
                 ((Result:Err reason) 0)))\n\
             (bind :string failure\n\
               (match text-result\n\
                 ((Result:Ok value) value)\n\
                 ((Result:Err reason) \"failed\")))",
        )
        .expect("qualified arms expose the payload selected by the complete local instance");

        let failure = analyze(
            "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (bind (:Result :number :string) result (Result:Ok 0))\n\
             (bind :string wrong\n\
               (match result\n\
                 ((Result:Ok value) value)\n\
                 ((Result:Err reason) reason)))",
        )
        .expect_err("a number payload cannot initialize a string sink");
        assert!(failure.to_string().contains(":number"), "{failure}");

        let incomplete = analyze(
            "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (bind (:Result :number :string) result (Result:Ok 0))\n\
             (bind :number grams (match result ((Result:Ok value) value)))",
        )
        .expect_err("a proved applied subject still requires its full family");
        assert!(incomplete.to_string().contains("Err"), "{incomplete}");

        let arithmetic_payload = analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (bind (:Option :number) bad (Option:Some (/ 0 0)))\n\
             (match bad\n\
               ((Option:Some value) (bind :number n value) (console:log n))\n\
               (Option:None (console:log \"none\")))",
        )
        .expect_err("an arithmetic expression cannot establish a concrete Option payload");
        assert!(
            arithmetic_payload
                .to_string()
                .contains("cannot establish the payload type"),
            "{arithmetic_payload}"
        );

        analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (bind (:Option :number) first (Option:Some 1))\n\
             (bind (:Option :number) joined\n\
               (match first\n\
                 ((Option:Some _) (Option:Some 2))\n\
                 (Option:None Option:None)))",
        )
        .expect("a typed bind supplies the complete applied match result context");
    }

    #[test]
    fn test_contextual_applied_match_results() {
        let direct = "(type Choice :constructors (Good Bad))\n\
            (type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
            (bind first Choice:Good)\n\
            (bind (:Result :number :string) answer\n\
              (match first\n\
                (Choice:Good (Result:Ok 7))\n\
                (Choice:Bad (Result:Err \"missing\"))))";
        let prebuilt = "(type Choice :constructors ((Good :number value) (Bad :string reason)))\n\
            (type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
            (bind (:Result :number :string) ok (Result:Ok 7))\n\
            (bind (:Result :number :string) err (Result:Err \"missing\"))\n\
            (bind first (Choice:Good 7))\n\
            (bind (:Result :number :string) answer\n\
              (match first ((Choice:Good n) ok) ((Choice:Bad reason) err)))\n\
            (bind :number used (match answer ((Result:Ok n) n) ((Result:Err _) 0)))";
        let applied = "(type (Reading T) :constructors ((Recorded :T grams) Missing))\n\
            (type (Option T) :constructors ((Some :T value) None))\n\
            (bind (:Reading :number) reading (Reading:Recorded 7))\n\
            (bind (:Option :number) result\n\
              (match reading ((Reading:Recorded grams) (Option:Some grams))\n\
                (Reading:Missing Option:None)))\n\
            (bind :number used (match result ((Option:Some n) n) (Option:None 0)))";
        for source in [direct, prebuilt, applied] {
            let unit = analyze(source).expect("complete contextual results remain usable");
            for strip in [false, true] {
                let kernel = crate::emitter::emit(&unit, strip).expect("native source emits");
                crate::codegen::emit_module_js(&kernel).expect("native JS emits");
            }
        }
        let conflict = "(type Choice :constructors (Good Bad))\n\
            (type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
            (bind choice Choice:Good)\n\
            (bind (:Result :number :string) answer\n\
              (match choice\n\
                (Choice:Good (Result:Ok 7))\n\
                (Choice:Bad (Result:Err 9))))";
        let failure = analyze(conflict).expect_err("wrong error payload is rejected");
        let message = failure.to_string();
        assert!(
            message.contains(":number") && message.contains(":string"),
            "{message}"
        );
        assert_eq!(failure.diagnostics[0].span.start.line, 7, "{message}");
    }

    #[test]
    fn test_contextual_match_result_rejects_unproved_and_stale_arms() {
        let analyze = analyze_mutable;
        let prelude = "(type Choice :constructors ((Good :number value) Bad))\n\
            (type (Option T) :constructors ((Some :T value) None))\n\
            (type (Other T) :constructors ((Some :T value) None))\n\
            (bind choice (Choice:Good 1))\n\
            (bind (:Option :number) original (Option:Some 7))\n\
            (bind (:Option :string) text (Option:Some \"x\"))\n\
            (bind (:Other :number) other (Other:Some 1))\n";
        for (tail, anchor) in [
            (
                "(bind (:Option :number) result (match choice ((Choice:Good n) original) (Choice:Bad text)))",
                "Option<:string> does not match expected Option<:number>",
            ),
            (
                "(bind (:Option :number) result (match choice ((Choice:Good n) original) (Choice:Bad other)))",
                "Other<:number> does not match expected Option<:number>",
            ),
            (
                "(bind (:Option :number) result (match choice ((Choice:Good original) original) (Choice:Bad original)))",
                "no checked construction evidence",
            ),
            (
                "(bind (:Option :number) result (match choice ((Choice:Good n) (do (Reflect:set original \"value\" \"bad\") original)) (Choice:Bad original)))",
                "no checked construction evidence",
            ),
            (
                "(bind (:Option :number) result (match choice ((Choice:Good n) original)))",
                "non-exhaustive match: missing 'Bad'",
            ),
            (
                "(bind (:Option :number) result (match choice ((Choice:Good n) original) ((Other:Some n) original) (Choice:Bad original)))",
                "mixed constructor types in match",
            ),
            (
                "(bind result (match choice ((Choice:Good n) (Option:Some 1)) (Choice:Bad Option:None))) (bind (:Option :number) reused result)",
                "no checked construction evidence",
            ),
            (
                "(bind (:Option :number) result (match choice ((Choice:Good n) original) (Choice:Bad original))) (bind alias original) (Reflect:set alias \"value\" \"bad\") (bind (:Option :number) reused result)",
                "no checked construction evidence",
            ),
        ] {
            let source = format!("{prelude}{tail}");
            let failure = analyze(&source).expect_err(tail);
            assert!(
                failure.diagnostics.iter().any(|diagnostic| {
                    diagnostic.span.start.line == 8 && diagnostic.message.contains(anchor)
                }),
                "{tail}: {failure}"
            );
        }
        analyze(&format!(
            "{prelude}(bind (:Option :number) result (match choice ((Choice:Good n) (throw \"stop\")) (Choice:Bad original))) (bind (:Option :number) reused result)"
        ))
        .expect("throwing arms contribute no normal result");
    }

    #[test]
    fn test_contextual_match_throw_arm_emits_statement() {
        for arm in [
            "(throw (new Error \"stop\"))",
            "(do (console:log \"prefix\") (throw (new Error \"stop\")))",
        ] {
            let source = format!(
                "(type (Choice T) :constructors ((Left :T value) Right))\n\
                 (type (Option T) :constructors ((Some :T value) None))\n\
                 (bind (:Choice :number) choice (Choice:Left 7))\n\
                 (bind (:Option :number) answer (match choice\n\
                   ((Choice:Left n) (Option:Some n)) (Choice:Right {arm})))\n\
                 (console:log answer)"
            );
            let unit = analyze(&source).expect("typed match accepts abrupt arm");
            for strip in [false, true] {
                let kernel = crate::emitter::emit(&unit, strip).expect("native source emits");
                let js = crate::codegen::emit_module_js(&kernel).expect("native JS emits");
                assert!(js.contains("throw new Error("), "{js}");
                assert!(
                    !js.contains("return throw") && !js.contains("= throw"),
                    "{js}"
                );
            }
        }
    }

    #[test]
    fn test_applied_match_does_not_project_from_unproved_formal_or_after_write() {
        let analyze = analyze_mutable;
        let formal = analyze(
            "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (func read :args ((:Result :number :string) result) :returns :number :body\n\
               (match result\n\
                 ((Result:Ok value) value)\n\
                 ((Result:Err reason) 0)))",
        )
        .expect_err("a formal annotation alone does not prove a current erased payload");
        assert!(
            formal
                .to_string()
                .contains("no checked construction evidence"),
            "{formal}"
        );

        let changed = analyze(
            "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (bind (:Result :number :string) result (Result:Ok 0))\n\
             (bind :number value\n\
               (do\n\
                 (Reflect:set result \"value\" \"changed\")\n\
                 (match result\n\
                   ((Result:Ok payload) payload)\n\
                   ((Result:Err reason) 0))))",
        )
        .expect_err("an actual writable payload replacement invalidates concrete field proof");
        assert!(
            changed
                .to_string()
                .contains("no checked construction evidence"),
            "{changed}"
        );

        let stale_after_arm = analyze(
            "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (bind (:Result :number :string) result (Result:Ok 0))\n\
             (bind code\n\
               (match result\n\
                 ((Result:Ok payload) (do (Reflect:set result \"value\" \"changed\") 0))\n\
                 ((Result:Err reason) 0)))\n\
             (bind (:Result :number :string) reused result)",
        )
        .expect_err("an effect in any normal arm invalidates the outer instance fact");
        assert!(
            stale_after_arm
                .to_string()
                .contains("no checked construction evidence"),
            "{stale_after_arm}"
        );

        let unproved_fallback = analyze(
            "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (bind (:Result :number :string) result (Result:Ok 0))\n\
             (bind :number value\n\
               (match result\n\
                 ((Result:Ok payload) payload)\n\
                 ((Result:Err reason) 0)\n\
                 (_ 1)))",
        )
        .expect_err("a dynamic fallback cannot supply a proved result type");
        assert!(
            unproved_fallback
                .to_string()
                .contains("no checked construction evidence"),
            "{unproved_fallback}"
        );
    }

    #[test]
    fn test_checked_direct_call_admits_applied_formal_match_tail_and_explicit_return() {
        let analyze = analyze_mutable;
        for body in [
            "(match result\n\
               ((Result:Ok value) (* value 2))\n\
               ((Result:Err reason) 0))",
            "(do (return (match result\n\
               ((Result:Ok value) (* value 2))\n\
               ((Result:Err reason) 0))))",
        ] {
            analyze(&format!(
                "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
                 (func read :args ((:Result :number :string) result) :returns :number :body {body})\n\
                 (bind answer (read (Result:Ok 0)))"
            ))
            .expect("a checked direct local caller authenticates the applied formal");
        }

        let incomplete = analyze(
            "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (func read :args ((:Result :number :string) result) :returns :number :body\n\
               (match result ((Result:Ok value) value)))\n\
             (bind answer (read (Result:Ok 0)))",
        )
        .expect_err("a checked formal still requires the owner's complete family");
        assert!(incomplete.to_string().contains("Err"), "{incomplete}");

        let ordinary_forwarding = analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (func read :args ((:Option :number) item) :returns :number :body\n\
               (match item ((Option:Some value) value) (Option:None 0)))\n\
             (func forward :args (:any item) :body (read item))\n\
             (console:log (read (Option:Some 8)))\n\
             (bind (:Option :number) original (Option:Some 1))\n\
             (Reflect:set original \"value\" \"changed\")\n\
             (console:log (forward original))",
        )
        .expect_err("an unvalidated ordinary forwarding call prevents formal-entry proof");
        assert!(
            ordinary_forwarding
                .to_string()
                .contains("function return has no checked construction evidence"),
            "{ordinary_forwarding}"
        );

        let lambda_forwarding = analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (func read :args ((:Option :number) item) :returns :number :body\n\
               (match item ((Option:Some value) value) (Option:None 0)))\n\
             (bind (:Option :number) item (Option:Some 1))\n\
             (bind forward (fn (:any item) (read item)))\n\
             (console:log (read (Option:Some 8)))\n\
             (Reflect:set item \"value\" \"changed\")\n\
             (console:log (forward item))",
        )
        .expect_err("a deferred top-level lambda call blocks applied-formal inference");
        assert!(
            lambda_forwarding
                .to_string()
                .contains("function return has no checked construction evidence"),
            "{lambda_forwarding}"
        );

        let later_write = analyze(
            "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (func read :args ((:Result :number :string) item :any ignored) :returns :number :body\n\
               (match item ((Result:Ok amount) amount) ((Result:Err reason) 0)))\n\
             (bind (:Result :number :string) safe-item (Result:Ok 3))\n\
             (bind safe (read safe-item 0))\n\
             (bind (:Result :number :string) original (Result:Ok 7))\n\
             (console:log (read original (Reflect:set original \"value\" \"changed\")))",
        )
        .expect_err("a later argument write invalidates an earlier mutable applied actual");
        assert!(
            later_write
                .to_string()
                .contains("mutated by a later argument before callee entry"),
            "{later_write}"
        );

        let callable_source = "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (func read :args ((:Result :number :string) item :any ignored) :returns :number :body\n\
               (match item ((Result:Ok amount) amount) ((Result:Err reason) 0)))\n\
             (func wrapper :args ((:Result :number :string) source) :returns :number :body\n\
               (do\n\
                 (bind (:Result :number :string) local (Result:Ok 7))\n\
                 (read local (Reflect:set local \"value\" \"changed\"))\n\
                 0))\n\
             (bind (:Result :number :string) safe-item (Result:Ok 3))\n\
             (bind safe (read safe-item 0))\n\
             (bind (:Result :number :string) caller-input (Result:Ok 0))\n\
             (bind answer (wrapper caller-input))";
        let callable_later_write = analyze(callable_source)
            .expect_err("call-entry invalidation is enforced inside callable bodies too");
        assert!(
            callable_later_write
                .to_string()
                .contains("argument to `read` is mutated by a later argument before callee entry"),
            "{callable_later_write}"
        );
        assert!(
            callable_later_write.to_string().contains(
                "non-exhaustive match: an unproved generic subject requires an unguarded fallback"
            ),
            "{callable_later_write}"
        );
        let later_call = "(read local (Reflect:set local \"value\" \"changed\"))";
        assert_eq!(callable_source.matches(later_call).count(), 1);
        let clean_source = callable_source.replace(later_call, "(read local 0)");
        let clean_unproved = analyze(&clean_source)
            .expect_err("the mutable profile still requires an unguarded fallback");
        assert!(
            clean_unproved.to_string().contains(
                "non-exhaustive match: an unproved generic subject requires an unguarded fallback"
            ),
            "{clean_unproved}"
        );
        let match_body = "(match item ((Result:Ok amount) amount) ((Result:Err reason) 0))";
        assert_eq!(callable_source.matches(match_body).count(), 1);
        let total_match = "(match item ((Result:Ok amount) amount) ((Result:Err reason) 0) (_ 0))";
        analyze(&clean_source.replace(match_body, total_match))
            .expect("the matched clean wrapper admits a total fallback");
        let total_write = analyze(&callable_source.replace(match_body, total_match))
            .expect_err("a total fallback cannot repair a later argument write");
        assert!(
            total_write
                .to_string()
                .contains("argument to `read` is mutated by a later argument before callee entry"),
            "{total_write}"
        );

        analyze(
            "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (func read :args ((:Result :number :string) item :any ignored) :returns :number :body\n\
               (match item ((Result:Ok amount) amount) ((Result:Err reason) 0)))\n\
             (bind (:Result :number :string) original (Result:Ok 7))\n\
             (bind :number output (read original 0))",
        )
        .expect("an ordinary typed bind retains the call's runtime primitive check");

        analyze(
            "(func echo :args (:number value) :returns :number :body value)\n\
             (console:log (echo \"ordinary\"))",
        )
        .expect("ordinary primitive calls retain their prior runtime assertion path");

        let argument_order = analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (func read :args (:any ignored (:Option :number) item) :returns :number :body\n\
               (match item ((Option:Some amount) amount) (Option:None 0)))\n\
             (bind (:Option :number) original (Option:Some 7))\n\
             (console:log (read (Reflect:set original \"value\" \"changed\") original))",
        )
        .expect_err("earlier actual evaluation invalidates facts before later actuals");
        assert!(
            argument_order
                .to_string()
                .contains("no checked construction evidence"),
            "{argument_order}"
        );
    }

    #[test]
    fn test_primitive_call_consumers_check_projected_payload_without_return_inference() {
        analyze(
            "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (func number-sink :args (:number input) :returns :number :body input)\n\
             (bind (:Result :number :string) result (Result:Ok 0))\n\
             (bind :number answer\n\
               (match result\n\
                 ((Result:Ok value) (do (number-sink value) 0))\n\
                 ((Result:Err reason) 0)))",
        )
        .expect("a projected numeric payload satisfies a direct primitive consumer");

        let failure = analyze(
            "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (func number-sink :args (:number input) :returns :number :body input)\n\
             (bind (:Result :number :string) result (Result:Ok 0))\n\
             (bind :number answer\n\
               (match result\n\
                 ((Result:Ok value) (do (number-sink value) 0))\n\
                 ((Result:Err reason) (do (number-sink reason) 0))))",
        )
        .expect_err("an incompatible projected payload is rejected at the direct consumer");
        assert!(
            failure
                .to_string()
                .contains("does not match expected :number"),
            "{failure}"
        );
    }

    #[test]
    fn test_nested_applied_fields_project_through_authenticated_patterns() {
        analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (func show-grams :args (:number grams) :returns :string :body (template grams \" g\"))\n\
             (bind (:Result (:Option :number) :string) reading (Result:Ok (Option:Some 0)))\n\
             (console:log (match reading\n\
                 ((Result:Ok (Option:Some grams)) (show-grams grams))\n\
                 ((Result:Ok Option:None) \"no measurement\")\n\
                 ((Result:Err reason) reason)))",
        )
        .expect("nested Result<Option<number>, string> matches expose the selected number payload");

        let missing_inner = analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (bind (:Result (:Option :number) :string) reading (Result:Ok Option:None))\n\
             (console:log (match reading\n\
               ((Result:Ok (Option:Some grams)) grams)\n\
               ((Result:Err reason) reason)))",
        )
        .expect_err("the nested Option family still requires its empty case");
        assert!(
            missing_inner
                .to_string()
                .contains("missing nested case `Result:Ok -> Option:None`"),
            "{missing_inner}"
        );

        let wrong_sink = analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (func show-reason :args (:string reason) :returns :string :body reason)\n\
             (bind (:Result (:Option :number) :string) reading (Result:Ok (Option:Some 0)))\n\
             (console:log (match reading\n\
               ((Result:Ok (Option:Some grams)) (show-reason grams))\n\
               ((Result:Ok Option:None) \"no measurement\")\n\
               ((Result:Err reason) reason)))",
        )
        .expect_err("a nested numeric field cannot satisfy a string callable parameter");
        assert!(
            wrong_sink
                .to_string()
                .contains("does not match expected :string"),
            "{wrong_sink}"
        );
    }

    #[test]
    fn test_nested_coverage_is_product_aware_and_finite_for_regular_recursion() {
        analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (type (Pair A B) :constructors ((Pair :A left :B right)))\n\
             (bind (:Pair (:Option :number) (:Option :number)) pair\n\
               (Pair:Pair (Option:Some 1) Option:None))\n\
             (console:log (match pair\n\
               ((Pair:Pair (Option:Some left) (Option:Some right)) (+ left right))\n\
               ((Pair:Pair (Option:Some left) Option:None) left)\n\
               ((Pair:Pair Option:None (Option:Some right)) right)\n\
               ((Pair:Pair Option:None Option:None) 0)))",
        )
        .expect("the full nested product family is exhaustive");

        let diagonal = analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (type (Pair A B) :constructors ((Pair :A left :B right)))\n\
             (bind (:Pair (:Option :number) (:Option :number)) pair\n\
               (Pair:Pair (Option:Some 1) Option:None))\n\
             (console:log (match pair\n\
               ((Pair:Pair (Option:Some left) (Option:Some right)) (+ left right))\n\
               ((Pair:Pair Option:None Option:None) 0)))",
        )
        .expect_err("marginally covering both Options does not cover their product");
        assert!(
            diagonal.to_string().contains("Pair:Pair -> Option:None"),
            "{diagonal}"
        );

        analyze(
            "(type (List T) :constructors ((Nil) (Cons :T head (:List :T) tail)))\n\
             (func use-number :args (:number item) :returns :number :body item)\n\
             (bind (:List :number) values (List:Cons 1 (List:Cons 2 List:Nil)))\n\
             (console:log (match values\n\
               (List:Nil 0)\n\
               ((List:Cons head List:Nil) (use-number head))\n\
               ((List:Cons head (List:Cons second rest)) (use-number second))))",
        )
        .expect("finite nested frontier handles regular recursive applications");

        analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (bind (:Option :number) concrete (Option:Some 8))\n\
             (bind (:Result :any :string) reading (Result:Ok concrete))\n\
             (console:log (match reading\n\
               ((Result:Ok (Option:Some value)) \"some\")\n\
               ((Result:Ok Option:None) \"none\")\n\
               ((Result:Err reason) reason)\n\
               (_ \"outside\")))",
        )
        .expect("a dynamic Any field remains open with an explicit source fallback");

        let wrong_owner = analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (type (Other T) :constructors ((OtherSome :T value) OtherNone))\n\
             (type (Box T) :constructors ((Wrap :T item)))\n\
             (bind (:Box (:Option :number)) boxed (Box:Wrap (Option:Some 1)))\n\
             (console:log (match boxed\n\
               ((Box:Wrap (Other:OtherSome value)) value)))",
        )
        .expect_err("an authenticated nested constructor must match its declared field owner");
        assert!(
            wrong_owner
                .to_string()
                .contains("does not match field type Option<:number>"),
            "{wrong_owner}"
        );

        let literal_residual = analyze(
            "(type (Pair A B) :constructors ((Pair :A left :B right)))\n\
             (bind (:Pair :number :string) pair (Pair:Pair 1 \"x\"))\n\
             (console:log (match pair\n\
               ((Pair:Pair 0 \"x\") \"zero\")\n\
               ((Pair:Pair 1 \"y\") \"one\")))",
        )
        .expect_err("literal-constrained root rows do not cover other payload values");
        assert!(
            literal_residual.to_string().contains("non-exhaustive"),
            "{literal_residual}"
        );

        let monomorphic_literal_residual = analyze(
            "(type Reading :constructors ((Recorded :number grams) Missing))\n\
             (bind reading (Reading:Recorded 1))\n\
             (console:log (match reading\n\
               ((Reading:Recorded 0) \"zero\")\n\
               (Reading:Missing \"missing\")))",
        )
        .expect_err("the nested ADT extension preserves literal gaps on monomorphic subjects");
        assert!(
            monomorphic_literal_residual
                .to_string()
                .contains("non-exhaustive"),
            "{monomorphic_literal_residual}"
        );
    }

    #[test]
    fn test_nested_guard_effects_preserve_copied_scalars_and_invalidate_references() {
        let analyze = analyze_mutable;
        let pure_guard = "(type (Option T) :constructors ((Some :T value) None))\n\
             (type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (func show-grams :args (:number grams) :returns :string :body (template grams \" g\"))\n\
             (bind (:Result (:Option :number) :string) reading (Result:Ok (Option:Some 0)))\n\
             (console:log (match reading\n\
               ((Result:Ok (Option:Some grams)) :when (> grams 0) \"positive\")\n\
               ((Result:Ok (Option:Some grams)) (show-grams grams))\n\
               ((Result:Ok Option:None) \"missing\")\n\
               ((Result:Err problem) problem)))";
        analyze(pure_guard).expect("an effect-free guard leaves the nested payload proof intact");

        let stale_capture = "(type (Option T) :constructors ((Some :T value) None))\n\
             (type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (func show-grams :args (:number grams) :returns :string :body (template grams \" g\"))\n\
             (bind (:Result (:Option :number) :string) reading (Result:Ok (Option:Some 7)))\n\
             (console:log (match reading\n\
               ((Result:Ok capture) :when (do (Reflect:set capture \"value\" \"changed\") true)\n\
                 (match capture ((Option:Some grams) (show-grams grams)) (_ \"other\")))\n\
               (_ \"fallback\")))";
        let failure = analyze(stale_capture)
            .expect_err("a guard write to a captured child invalidates its nested payload proof");
        assert!(
            failure
                .to_string()
                .contains("no checked construction evidence")
                || failure.to_string().contains("no checked evidence"),
            "{failure}"
        );

        let copied_scalar = "(type (Option T) :constructors ((Some :T value) None))\n\
             (func use-number :args (:number value) :returns :number :body value)\n\
             (bind (:Option :number) original (Option:Some 7))\n\
             (console:log (match original\n\
               ((Option:Some captured) :when (do (Reflect:set original \"value\" \"changed\") true)\n\
                 (use-number captured))\n\
               ((Option:Some later) later)\n\
               (Option:None 0)))";
        analyze(copied_scalar)
            .expect("the primitive captured before a guard write remains a valid scalar");

        let opaque_failed_guard = "(type (Option T) :constructors ((Some :T value) None))\n\
             (func change-and-fail :args (:any target) :returns :boolean :body\n\
               (do (Reflect:set target \"value\" \"changed\") false))\n\
             (func use-number :args (:number value) :returns :number :body value)\n\
             (bind (:Option :number) original (Option:Some 7))\n\
             (console:log (match original\n\
               ((Option:Some captured) :when (change-and-fail original) captured)\n\
               ((Option:Some later) (use-number later))\n\
               (Option:None 0)))";
        let failure = analyze(opaque_failed_guard)
            .expect_err("an opaque guard call invalidates the match root before fallthrough");
        assert!(
            failure
                .to_string()
                .contains("no checked construction evidence")
                || failure.to_string().contains("no checked evidence"),
            "{failure}"
        );
        analyze_with_frozen_owner(opaque_failed_guard, "Option")
            .expect("an opaque failed guard preserves a selected frozen scalar owner");

        let frozen_stale_sink = "(type (Option T) :constructors ((Some :T value) None))\n\
             (func use-number :args (:number value) :returns :number :body value)\n\
             (bind (:Option :number) original (Option:Some 7))\n\
             (console:log (match original\n\
               ((Option:Some captured) :when (do (Reflect:set original \"value\" \"changed\") false) captured)\n\
               ((Option:Some later) (use-number later))\n\
               (Option:None 0)))";
        analyze_with_frozen_owner(frozen_stale_sink, "Option")
            .expect("the selected frozen owner retains its own scalar payload proof");
    }

    #[test]
    fn test_nested_child_write_before_match_cannot_recreate_payload_proof() {
        let source = "(type (Option T) :constructors ((Some :T value) None))\n\
             (type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (func show-grams :args (:number grams) :returns :string :body (template grams \" g\"))\n\
             (bind (:Option :number) child (Option:Some 7))\n\
             (bind (:Result (:Option :number) :string) reading (Result:Ok child))\n\
             (Reflect:set child \"value\" \"changed\")\n\
             (console:log (match reading\n\
               ((Result:Ok (Option:Some grams)) (show-grams grams))\n\
               (_ \"fallback\")))";
        let parsed = crate::reader::read(source).expect("test source reads");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("test source classifies");
        let failure = super::super::analyze_strict_source_with_frozen_outer(forms, "Result")
            .expect_err("a frozen outer cannot stabilize a separately writable nested child");
        assert!(
            failure
                .to_string()
                .contains("no checked construction evidence")
                || failure.to_string().contains("no checked evidence"),
            "{failure}"
        );
    }

    #[test]
    fn frozen_owner_coverage_survives_nested_payload_loss() {
        let source = r#"
          (type (Box T) :constructors ((Packed :T value) Empty))
          (type (Receipt T) :constructors ((Issued :T value) Pending))
          (bind (:Box :number) child (Box:Packed 7))
          (bind (:Receipt (:Box :number)) receipt (Receipt:Issued child))
          (Reflect:set child "value" "changed")
          (console:log (match receipt ((Receipt:Issued _) "issued")))
        "#;
        let failure = analyze_with_frozen_owner(source, "Receipt")
            .expect_err("the frozen outer owner still requires its complete family");
        let message = failure.to_string();
        assert!(message.contains("missing 'Pending'"), "{message}");
        assert!(
            !message.contains(super::UNPROVED_GENERIC_FALLBACK),
            "{message}"
        );
    }

    #[test]
    fn test_frozen_outer_primitive_slot_keeps_payload_proof_after_opaque_write() {
        let source = "(type (Reading T) :constructors ((Recorded :T grams) Missing))\n\
             (func read-weight :args ((:Reading :number) reading) :returns :number :body\n\
               (do (Reflect:set reading \"grams\" \"changed\")\n\
                 (return (match reading\n\
                   ((Reading:Recorded grams) grams)\n\
                   (Reading:Missing 0)))))\n\
             (bind answer (read-weight (Reading:Recorded 7)))";
        let parsed = crate::reader::read(source).expect("test source reads");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("test source classifies");
        super::super::analyze_strict_source_with_frozen_outer(forms, "Reading")
            .expect("a frozen scalar outer slot keeps its payload type proof");

        let alias_source = source.replace(
            "(do (Reflect:set reading",
            "(do (bind other reading) (Reflect:set other",
        );
        let parsed = crate::reader::read(&alias_source).expect("aliased write source reads");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("aliased write source classifies");
        super::super::analyze_strict_source_with_frozen_outer(forms, "Reading")
            .expect("an immutable alias preserves the trusted frozen scalar slot");

        let call_source = "(type (Reading T) :constructors ((Recorded :T grams) Missing))\n\
             (func read-weight :args ((:Reading :number) reading :any ignored) :returns :number :body\n\
               (match reading ((Reading:Recorded grams) grams) (Reading:Missing 0)))\n\
             (bind (:Reading :number) safe-item (Reading:Recorded 3))\n\
             (bind safe (read-weight safe-item 0))\n\
             (bind (:Reading :number) original (Reading:Recorded 7))\n\
             (bind changed (read-weight original (Reflect:set original \"grams\" \"changed\")))";
        let parsed = crate::reader::read(call_source).expect("frozen call source reads");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("frozen call source classifies");
        super::super::analyze_strict_source_with_frozen_outer(forms, "Reading")
            .expect("a later argument write retains only the frozen scalar applied witness");
    }

    #[test]
    fn test_late_ordinary_alias_checks_typed_uses_without_new_evidence() {
        let prelude = "(type (Option T) :constructors ((Some :T value) None))\n\
            (type (Crate T) :constructors ((Packed (:Option :T) child :T count)))\n\
            (func mutate :args (:any child) :returns :boolean :body\n\
              (Reflect:set child \"value\" \"changed\") false)\n\
            (func use-number :args (:number n) :returns :number :body n)\n\
            (func take-child :args ((:Option :number) item) :returns :number :body\n\
              (match item ((Option:Some value) value) (Option:None 0)))\n\
            (bind (:Option :number) seed (Option:Some 0))\n\
            (bind safe (take-child seed))\n\
            (bind (:Option :number) original (Option:Some 7))\n\
            (bind (:Crate :number) outer (Crate:Packed original 7))\n";
        for tail in [
            "(mutate original) (bind alias outer) (console:log (match alias ((Crate:Packed child _) (take-child child)) (_ 0)))",
            "(mutate original) (bind alias outer) (bind next alias) (console:log (match next ((Crate:Packed child _) :when (take-child child) 0) (_ 0)))",
            "(mutate original) (bind alias outer) (console:log (match alias ((Crate:Packed (Option:Some value) _) (take-child (Option:Some value))) (_ 0)))",
        ] {
            let source = format!("{prelude}{tail}");
            let failure = analyze(&source).expect_err("stale applied use must be checked");
            let message = failure.to_string();
            assert!(
                message.contains("checked construction evidence")
                    || message.contains("cannot establish the payload type"),
                "{tail}: {failure}"
            );
        }
        for tail in [
            "(bind alias outer) (bind next alias) (console:log (match next ((Crate:Packed child _) (take-child child)) (_ 0)))",
            "(bind (:Option :number) fresh (Option:Some 0)) (console:log (take-child fresh))",
            // An unproved scalar remains on the existing dynamic primitive boundary.
            "(mutate original) (bind alias outer) (console:log (match alias ((Crate:Packed _ count) (use-number count)) (_ 0)))",
        ] {
            analyze(&format!("{prelude}{tail}")).expect("valid applied use");
        }
    }

    #[test]
    fn test_unproved_match_scoped_let_shadows_without_leaking_evidence() {
        let prelude = "(type (Option T) :constructors ((Some :T value) None))\n\
            (type (Crate T) :constructors ((Packed (:Option :T) child)))\n\
            (func mutate :args (:any child) :returns :boolean :body\n\
              (Reflect:set child \"value\" \"changed\") false)\n\
            (func read-child :args ((:Option :number) item) :returns :number :body\n\
              (match item ((Option:Some value) value) (Option:None 0)))\n\
            (bind (:Option :number) seed (Option:Some 0))\n\
            (bind safe (read-child seed))\n\
            (bind (:Option :number) original (Option:Some 7))\n\
            (bind (:Crate :number) outer (Crate:Packed original))\n\
            (mutate original) (bind alias outer) (bind fresh (Option:Some 23))\n";
        for body in [
            "(let (child fresh) (read-child child))",
            "(let (saved fresh child saved) (read-child child))",
            "(do (bind saved 0 child fresh) (read-child child))",
        ] {
            let source =
                format!("{prelude}(console:log (match alias ((Crate:Packed child) {body}) (_ 0)))");
            analyze(&source).expect("fresh scoped shadow has its own evidence");
            analyze_with_frozen_owner(&source, "Crate").expect("fresh frozen scoped shadow");
        }
        for body in [
            "(let (fresh child) (read-child fresh))",
            "(let (saved child fresh saved) (read-child fresh))",
            "(do (let (child fresh) (get child \"value\")) (read-child child))",
            "(do (bind saved 0 fresh child) (read-child fresh))",
            "(do (bind (:Option :number) fresh child) (read-child fresh))",
        ] {
            let source =
                format!("{prelude}(console:log (match alias ((Crate:Packed child) {body}) (_ 0)))");
            for result in [
                analyze(&source),
                analyze_with_frozen_owner(&source, "Crate"),
            ] {
                let failure =
                    result.expect_err("stale binding must not inherit or escape shadow evidence");
                assert!(
                    failure
                        .to_string()
                        .contains("checked construction evidence"),
                    "{body}: {failure}"
                );
            }
        }
    }

    #[test]
    fn test_frozen_wrapper_does_not_stabilize_mutable_child() {
        let analyze = analyze_mutable;
        let prelude = "(type (Option T) :constructors ((Some :T value) None))\n\
            (type (Crate T) :constructors ((Packed (:Option :T) child :T count)))\n\
            (func change-child :args (:any child) :returns :boolean :body\n\
              (Reflect:set child \"value\" \"changed\") false)\n\
            (func read-number :args (:number n) :returns :number :body n)\n\
            (bind (:Option :number) original (Option:Some 7))\n\
            (bind (:Crate :number) outer (Crate:Packed original 11))\n";
        let stale = format!(
            "{prelude}\n\
            (console:log (match outer\n\
              ((Crate:Packed first _) :when (change-child first) 0)\n\
              ((Crate:Packed (Option:Some later) _) (read-number later))\n\
              (_ \"fallback\")))"
        );
        analyze(&stale).expect_err("ordinary writable producer rejects stale payload");
        analyze_with_frozen_owner(&stale, "Crate")
            .expect_err("a frozen outer does not freeze the selected child");

        let scalar = format!(
            "{prelude}\n\
            (console:log (match outer\n\
              ((Crate:Packed first _) :when (change-child first) 0)\n\
              ((Crate:Packed _ later) (read-number later))\n\
              (_ \"fallback\")))"
        );
        analyze(&scalar).expect_err("ordinary producer cannot retain the scalar slot");
        let unit = analyze_with_frozen_owner(&scalar, "Crate")
            .expect("the frozen own scalar slot remains valid");
        for strip in [false, true] {
            let kernel = crate::emitter::emit(&unit, strip).expect("native source emits");
            let js = crate::codegen::emit_module_js(&kernel).expect("native JS emits");
            assert!(js.contains("Object.freeze"));
        }

        let untouched = format!(
            "{prelude}\n\
            (console:log (match outer\n\
              ((Crate:Packed (Option:Some value) _) (read-number value))\n\
              (_ 0)))"
        );
        analyze_with_frozen_owner(&untouched, "Crate")
            .expect("untouched mutable child has construction evidence");
    }

    #[test]
    fn test_frozen_wrapper_alias_and_later_argument_invalidate_child_evidence() {
        let prelude = "(type (Option T) :constructors ((Some :T value) None))\n\
            (type (Crate T) :constructors ((Packed (:Option :T) child)))\n\
            (func change-child :args (:any child) :returns :boolean :body\n\
              (Reflect:set child \"value\" \"changed\") false)\n\
            (func read-crate :args ((:Crate :number) box :any ignored) :returns :number :body\n\
              0)\n\
            (bind (:Option :number) original (Option:Some 7))\n\
            (bind alias original)\n\
            (bind (:Crate :number) outer (Crate:Packed original))\n\
            (bind outer-alias outer)\n";
        for tail in [
            "(change-child alias) (console:log (read-crate outer-alias 0))",
            "(console:log (read-crate outer-alias (change-child alias)))",
            "(change-child alias) (bind (:Crate :number) reused outer-alias)",
            "(change-child alias) (bind (:Crate :number) reused (Crate:Packed original))",
            "(change-child alias) (bind reused (Option:Some outer-alias))",
            "(change-child alias) (bind after outer-alias) (bind reused (Option:Some after))",
        ] {
            let source = format!("{prelude}{tail}");
            let failure = analyze_with_frozen_owner(&source, "Crate")
                .expect_err("stale child evidence cannot enter a typed wrapper");
            let message = failure.to_string();
            assert!(
                message.contains("no checked construction evidence")
                    || message.contains("cannot establish the payload type")
                    || message.contains("does not satisfy its declared field type")
                    || message.contains("mutated by a later argument"),
                "{tail}: {message}"
            );
        }
        let source = format!("{prelude}(console:log (read-crate outer-alias 0))");
        analyze_with_frozen_owner(&source, "Crate")
            .expect("an untouched wrapper remains a valid typed argument");
    }

    #[test]
    fn test_failed_guard_invalidates_other_bindings_before_later_arms() {
        let analyze = analyze_mutable;
        let prelude = "(type (Option T) :constructors ((Some :T value) None))\n\
            (type (Crate T) :constructors ((Packed (:Option :T) child)))\n\
            (func change-child :args (:any child) :returns :boolean :body\n\
              (Reflect:set child \"value\" \"changed\") false)\n\
            (func take-crate :args ((:Crate :number) item) :returns :number :body 0)\n\
            (func read-option :args ((:Option :number) item) :returns :number :body 0)\n\
            (bind (:Option :number) original (Option:Some 7))\n\
            (bind alias original)\n\
            (bind (:Crate :number) outer (Crate:Packed original))\n\
            (bind outer-alias outer)\n";
        for sink in [
            "(take-crate outer)",
            "(take-crate outer-alias)",
            "(read-option alias)",
        ] {
            let source = format!(
                "{prelude}\n\
                (console:log (match outer\n\
                  ((Crate:Packed first) :when (change-child first) 0)\n\
                  ((Crate:Packed later) {sink})\n\
                  (_ 0)))"
            );
            for result in [
                analyze(&source),
                analyze_with_frozen_owner(&source, "Crate"),
            ] {
                assert!(result.is_err(), "accepted stale sink {sink}");
                let failure = result.unwrap_err();
                let message = failure.to_string();
                assert!(
                    message.contains("no checked construction evidence")
                        || message.contains("no checked evidence"),
                    "{sink}: {message}"
                );
            }
        }
        let untouched = format!(
            "{prelude}\n\
             (console:log (match outer\n\
               ((Crate:Packed first) :when false 0)\n\
               ((Crate:Packed later) (take-crate outer-alias))\n\
               (_ 0)))"
        );
        analyze(&untouched).expect("a pure guard preserves the ordinary wrapper");
        analyze_with_frozen_owner(&untouched, "Crate")
            .expect("a pure guard preserves the frozen wrapper");
    }

    #[test]
    fn test_frozen_wrapper_case_specific_scalar_survives_reference_at_same_position() {
        let analyze = analyze_mutable;
        let source = "(type (Option T) :constructors ((Some :T value) None))\n\
            (type (Crate T) :constructors ((Packed (:Option :T) child) (Count :T count)))\n\
            (func change-count :args (:any box) :returns :boolean :body\n\
              (Reflect:set box \"count\" \"changed\") false)\n\
            (func read-number :args (:number n) :returns :number :body n)\n\
            (bind (:Crate :number) outer (Crate:Count 13))\n\
            (console:log (match outer\n\
              ((Crate:Count first) :when (change-count outer) first)\n\
              ((Crate:Count later) (read-number later))\n\
              ((Crate:Packed _) 0)))";
        analyze(source).expect_err("ordinary writable case loses scalar evidence");
        analyze_with_frozen_owner(source, "Crate")
            .expect("the selected frozen case retains its scalar slot");
    }

    #[test]
    fn test_generic_owner_and_dynamic_constructor_aliases_are_rejected() {
        for source in [
            format!("{OPTION}(bind owner Option)"),
            format!("{OPTION}(bind make (get Option \"Some\"))"),
            format!("{OPTION}(bind make Option:Some) (console:log (make \"unchecked\"))"),
        ] {
            let failure =
                analyze(&source).expect_err("generic owner/case cannot escape as dynamic code");
            assert!(
                failure.to_string().contains("cannot escape")
                    || failure.to_string().contains("unresolved"),
                "unexpected diagnostic for `{source}`: {failure}"
            );
        }
    }

    #[test]
    fn test_nested_generic_substitution_and_direct_binding_facts() {
        analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (type (Envelope T) :constructors ((Value :T value) (Nested (:Option :T) item)))\n\
             (bind number 42)\n\
             (bind (:Envelope :number) wrapped (Envelope:Nested (Option:Some number)))\n\
             (bind (:Option (:Option :number)) nested (Option:Some (Option:Some number)))",
        )
        .expect("nested type arguments substitute through direct constructor fields");
    }

    #[test]
    fn test_recursive_generic_substitution_preserves_ordered_instance() {
        analyze(
            "(type (List T) :constructors ((Nil) (Cons :T head (:List :T) tail)))\n\
             (bind (:List :number) values (List:Cons 1 List:Nil))",
        )
        .expect("regular recursion substitutes the exact outer type argument");

        let failure = analyze(
            "(type (List T) :constructors ((Nil) (Cons :T head (:List :T) tail)))\n\
             (bind (:List :number) values (List:Cons 1 (List:Cons \"bad\" List:Nil)))",
        )
        .expect_err("a nested recursive payload keeps the outer instance invariant");
        assert!(failure.to_string().contains("List.T"));
    }

    #[test]
    fn test_exact_normal_branch_join_and_unreachable_branch() {
        analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (bind flag true)\n\
             (bind same (if flag (Option:Some 1) (Option:Some 2)))\n\
             (bind one (if flag (Option:Some 1) (throw (new Error \"stop\"))))",
        )
        .expect("matching normal branch instances join, and throwing paths contribute no type");

        let failure = analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (bind flag true)\n\
             (bind mixed (if flag (Option:Some 1) (Option:Some \"two\")))",
        )
        .expect_err("normal branches with different instances cannot join");
        assert!(
            failure
                .to_string()
                .contains("incompatible constructor instances")
        );
    }

    #[test]
    fn test_partial_result_join_unifies_disjoint_constructor_facts() {
        analyze(
            "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (bind flag true)\n\
             (bind result (if flag (Result:Ok 42) (Result:Err \"offline\")))",
        )
        .expect("the normal branches jointly determine Result.T and Result.E");

        analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (bind value (if false (Option:Some \"dead\") Option:None))",
        )
        .expect_err("a dead Some branch cannot supply the type for a live None branch");

        let failure = analyze(
            "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (bind result (cond (false (Result:Err \"dead\")) (:else (Result:Ok 42))))",
        )
        .expect_err("a keyword :else is complete and dead clauses do not contribute");
        assert!(failure.to_string().contains("Result.E"));
    }

    #[test]
    fn test_literal_boolean_if_ignores_dead_branch_evidence_and_mismatch() {
        analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (bind selected (if true (Option:Some 42) (Option:Some \"dead\")))",
        )
        .expect("literal true selects only its reachable construction branch");
        analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (bind selected (if false (Option:Some 42) (Option:Some \"live\")))",
        )
        .expect("literal false selects only its reachable construction branch");

        let failure = analyze(
            "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
             (bind selected (if true (Result:Ok 42) (Result:Err \"dead\")))",
        )
        .expect_err("an unreachable error branch cannot resolve Result.E");
        assert!(failure.to_string().contains("Result.E"));
    }

    #[test]
    fn test_ordinary_conditional_keeps_legacy_expression_handling() {
        analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (bind flag (= 1 1))\n\
             (bind value (if flag 42 \"forty two\"))\n\
             (console:log value)",
        )
        .expect("unrelated ordinary branch types stay on the existing dynamic expression path");
    }

    #[test]
    fn test_existing_instance_cannot_widen_or_survive_opaque_initializer() {
        let analyze = analyze_mutable;
        for source in [
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (bind source (Option:Some 42))\n\
             (bind (:Option :any) widened source)",
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (bind source (Option:Some 42))\n\
             (bind ignored (Object:assign source (obj :value \"wrong\")))\n\
             (bind (:Option :number) reused source)",
        ] {
            analyze(source)
                .expect_err("generic instances are invariant and opaque calls invalidate facts");
        }
    }

    #[test]
    fn test_opaque_expression_is_a_conservative_binding_fact_barrier() {
        let analyze = analyze_mutable;
        let failure = analyze(
            "(type (Option T) :constructors ((Some :T value) None))\n\
             (bind (:Option :number) original (Option:Some 1))\n\
             (Object:assign original (obj :value \"bad\"))\n\
             (bind copied (Option:Some original))",
        )
        .expect_err("an opaque call invalidates reusable constructor payload facts");
        assert!(
            failure
                .to_string()
                .contains("cannot establish the payload type")
        );
    }

    #[test]
    fn test_ordered_return_rejects_grouped_pattern_shadow() {
        for body in [
            "(do (bind k 3 (array by) (array \"tea\")) (return (+ n by)))",
            "(let ((array by) (array \"tea\")) (return (+ n by)))",
        ] {
            let source = format!(
                "(bind by 2) (bind (:function (:number) :number) step (fn (:number n) {body}))"
            );
            let failure =
                analyze_mutable(&source).expect_err("pattern shadow cannot prove numeric return");
            assert!(
                failure
                    .to_string()
                    .contains("checked construction evidence"),
                "{body}: {failure}"
            );
        }
    }

    #[test]
    fn test_ordered_return_restores_outer_group_siblings() {
        for inner in ["(bind (array k) (array 3) by VALUE)", "(bind k 3 by VALUE)"] {
            let positive = inner.replace("VALUE", "\"tea\"");
            let source = format!(
                "(bind by 2) (bind (:function (:number) :number) step \
                 (fn (:number n) (do (do {positive} by) (return (+ n by)))))"
            );
            analyze_mutable(&source).unwrap_or_else(|failure| panic!("{source}: {failure}"));

            let negative = inner.replace("VALUE", "2");
            let source = format!(
                "(bind by \"tea\") (bind (:function (:number) :number) step \
                 (fn (:number n) (do (do {negative} by) (return (+ n by)))))"
            );
            let failure = analyze_mutable(&source).expect_err("the outer binding is not numeric");
            assert!(
                failure
                    .to_string()
                    .contains("checked construction evidence"),
                "{failure}"
            );
        }
    }

    #[test]
    fn test_local_stored_signature_rejects_wrong_argument() {
        let source = "(func answer :args () :body \
            (bind (:function (:number) :number) step (fn (:number n) (+ n 2))) \
            (bind again step) (again \"tea\"))";
        let failure = analyze(source).expect_err("the local alias requires a number");
        assert!(
            failure
                .to_string()
                .contains(":string does not match expected :number"),
            "{failure}"
        );
    }

    #[test]
    fn test_local_stored_closure_parameter_masks_outer_signature() {
        analyze(
            "(func answer :args () :body \
            (bind (:function (:number) :number) step (fn (:number n) (+ n 2))) \
            (bind run (fn (:function step) (step \"tea\"))) \
            (run (fn (:string text) text)))",
        )
        .expect("the closure parameter shadows the numeric callable");
        let failure = analyze(
            "(func answer :args () :body \
            (bind (:function (:number) :number) step (fn (:number n) (+ n 2))) \
            (bind run (fn () (step \"tea\"))) 42)",
        )
        .expect_err("an unused closure still checks its captured exact callable");
        assert!(
            failure
                .to_string()
                .contains(":string does not match expected :number"),
            "{failure}"
        );
    }

    #[test]
    fn test_local_stored_group_and_let_signatures() {
        for binding in [
            "(bind (:function (:number) :number) step (fn (:number n) (+ n 2)) next-step step) (next-step \"tea\")",
            "(let ((:function (:number) :number) step (fn (:number n) (+ n 2))) (step \"tea\"))",
        ] {
            let source = format!("(func answer :args () :body {binding})");
            let failure = analyze(&source).expect_err("the local callable requires a number");
            assert!(
                failure
                    .to_string()
                    .contains(":string does not match expected :number"),
                "{failure}"
            );
        }
        analyze("(func answer :args () :body (bind x 2 (:function (:number) :number) step (fn (:number n) (+ n x))) (step 40))")
            .expect("the grouped initializer sees the preceding literal");
    }

    #[test]
    fn test_local_stored_let_generic_specialization() {
        let prefix = "(func (identity A) :args (:A value) :returns :A :body value) ";
        let body = "(func compute :args () :body (let ((:function (:number) :number) step identity) (step VALUE)))";
        analyze(&format!("{prefix}{}", body.replace("VALUE", "42")))
            .expect("the exact let specializes the named generic");
        let failure = analyze(&format!("{prefix}{}", body.replace("VALUE", "\"tea\"")))
            .expect_err("the specialized callable requires a number");
        assert!(
            failure
                .to_string()
                .contains(":string does not match expected :number"),
            "{failure}"
        );
        let shadow = format!(
            "{prefix}(func compute :args () :body (bind identity 2) \
            (let ((:function (:number) :number) step identity) (step 42)))"
        );
        let failure = analyze(&shadow).expect_err("a shadowed generic cannot be specialized");
        assert!(
            failure
                .to_string()
                .contains("no checked construction evidence")
                || failure.to_string().contains("does not match"),
            "{failure}"
        );
    }

    #[test]
    fn test_frozen_shadow_scope_does_not_restore_mutable_child() {
        let prelude = r#"
            (type (Option T) :constructors ((Some :T value) None))
            (type (Crate T) :constructors ((Packed (:Option :T) child :T count)))
            (func change-child :args (:any child) :returns :boolean :body
              (Reflect:set child "value" "changed") false)
            (func read-number :args (:number n) :returns :number :body n)
            (bind (:Option :number) original (Option:Some 7))
            (bind (:Crate :number) outer (Crate:Packed original 11))
        "#;
        let child = format!(
            "{prelude} (console:log (do (do (bind (array outer) (array \"tea\")) (change-child original)) \
            (match outer ((Crate:Packed (Option:Some later) _) (read-number later)) (_ 0))))"
        );
        let failure = analyze_with_frozen_owner(&child, "Crate")
            .expect_err("a frozen outer cannot restore a mutated child");
        assert!(
            failure
                .to_string()
                .contains("selected match value has no checked evidence"),
            "{failure}"
        );
        for tail in [
            "(console:log (do (do (bind (array outer) (array \"tea\")) (change-child original)) \
             (match outer ((Crate:Packed _ later) (read-number later)) (_ 0))))",
            "(console:log (do (do (bind (array outer) (array \"tea\")) outer) \
             (match outer ((Crate:Packed (Option:Some later) _) (read-number later)) (_ 0))))",
        ] {
            let source = format!("{prelude} {tail}");
            analyze_with_frozen_owner(&source, "Crate")
                .unwrap_or_else(|failure| panic!("{tail}: {failure}"));
        }
    }

    #[test]
    fn test_frozen_formal_survives_shadow_and_opaque_effect() {
        let prelude = "(type (Parcel T) :constructors ((Wrap :T item)))\n\
            (func (apply A B) :args (:A start (:function (:A) :B) callback)\n\
              :returns :B :body (callback start))\n\
            (bind (:Parcel :number) packet (Parcel:Wrap 8))\n";
        for body in [
            "(do (do (bind (array current) (array \"tea\")) (console:log \"effect\")) (match current ((Parcel:Wrap n) n)))",
            "(do (do (bind (array current) (array \"tea\")) (console:log \"effect\")) (return (match current ((Parcel:Wrap n) n))))",
            "(do (let ((array current) (array \"tea\")) (console:log \"effect\")) (match current ((Parcel:Wrap n) n)))",
            "(do (do (bind (array other) (array \"tea\")) (console:log \"effect\")) (match current ((Parcel:Wrap n) n)))",
        ] {
            let source = format!(
                "{prelude} (bind :number answer (apply packet (fn ((:Parcel :number) current) {body})))"
            );
            analyze_with_frozen_owner(&source, "Parcel")
                .unwrap_or_else(|failure| panic!("{body}: {failure}"));
        }
    }

    #[test]
    fn test_mutable_formal_trust_restored_after_pattern_scopes() {
        let prelude = "(type (Parcel T) :constructors ((Wrap :T item)))\n\
            (func (apply A B) :args (:A start (:function (:A) :B) callback)\n\
              :returns :B :body (callback start))\n\
            (bind (:Parcel :number) packet (Parcel:Wrap 8))\n";
        for body in [
            "(do (do (bind (array current) (array \"tea\")) current) (match current ((Parcel:Wrap n) n)))",
            "(do (let ((object (alias :value current)) (obj :value \"tea\")) current) (match current ((Parcel:Wrap n) n)))",
            "(do (do (bind (array current) (array \"tea\")) current) (return (match current ((Parcel:Wrap n) n))))",
            "(do (do (bind (array other) (array \"tea\")) other) (match current ((Parcel:Wrap n) n)))",
        ] {
            let source = format!(
                "{prelude} (bind :number answer (apply packet (fn ((:Parcel :number) current) {body})))"
            );
            analyze_mutable(&source).unwrap_or_else(|failure| panic!("{body}: {failure}"));
        }
    }

    #[test]
    fn test_pattern_scope_does_not_restore_mutated_formal_payload() {
        let prelude = "(type (Parcel T) :constructors ((Wrap :T item)))\n\
            (func (apply A B) :args (:A start (:function (:A) :B) callback)\n\
              :returns :B :body (callback start))\n\
            (func mutate :args (:any value) :returns :boolean :body\n\
              (Reflect:set value \"item\" \"tea\") false)\n\
            (bind (:Parcel :number) packet (Parcel:Wrap 8))\n";
        for scope in [
            "(do (bind (array current) (array \"tea\")) (mutate packet))",
            "(let ((object (alias :value current)) (obj :value \"tea\")) (mutate packet))",
            "(do (bind _ (mutate packet)) 0)",
        ] {
            let source = format!(
                "{prelude} (bind :number answer (apply packet (fn ((:Parcel :number) current) \
                 (do {scope} (match current ((Parcel:Wrap n) n))))))"
            );
            let failure =
                analyze_mutable(&source).expect_err("opaque mutation invalidates payload proof");
            assert!(
                failure
                    .to_string()
                    .contains("checked construction evidence")
                    || failure.to_string().contains("unproved generic subject"),
                "{scope}: {failure}"
            );
        }
    }

    #[test]
    fn test_callback_pattern_bindings_shadow_finite_captures() {
        for binding in [
            "(bind (array by) (array \"tea\"))",
            "(bind (object (alias :value by)) (obj :value \"tea\"))",
            "(bind (object (alias :items (array by))) (obj :items (array \"tea\")))",
            "(bind (array _ (rest by)) (array 2 \"tea\"))",
            "(bind (array by) (array \"tea\") k 3)",
            "(bind k 3 (array by) (array \"tea\"))",
        ] {
            let source = format!(
                "(bind by 2) (bind (:function (:number) :number) step \
                 (fn (:number n) (do {binding} (+ n by))))"
            );
            let failure = analyze(&source).expect_err(&source).to_string();
            assert!(
                failure.contains("no checked construction evidence"),
                "{source}: {failure}"
            );
        }
    }

    #[test]
    fn test_callback_pattern_bindings_preserve_outer_and_incoming_facts() {
        for body in [
            "(do (bind (array _ other) (array \"tea\" 3)) (+ n by))",
            "(do (bind (object (alias :by other)) (obj :by \"tea\")) (+ n by))",
            "(do (bind (array by) (array by)) n)",
            "(do (do (bind (array by) (array \"tea\")) by) (+ n by))",
            "(do (do (bind (array by) (array \"tea\")) (console:log \"effect\")) (+ n by))",
        ] {
            let source = format!(
                "(bind by 2) (bind (:function (:number) :number) step (fn (:number n) {body}))"
            );
            analyze(&source).unwrap_or_else(|failure| panic!("{source}: {failure}"));
        }
    }

    #[test]
    fn test_pattern_shadow_does_not_revive_mutated_selected_payload() {
        let source = r#"
            (type (Option T) :constructors ((Some :T value) None))
            (type (Crate T) :constructors ((Packed (:Option :T) child)))
            (func mutate :args (:any child) :returns :boolean :body
              (Reflect:set child "value" "changed") false)
            (func read-child :args ((:Option :number) item) :returns :number :body
              (match item ((Option:Some value) value) (Option:None 0)))
            (bind (:Option :number) original (Option:Some 7))
            (bind (:Crate :number) outer (Crate:Packed original))
            (console:log (match outer
              ((Crate:Packed child)
                (do (do (bind (array child) (array "tea")) (mutate original))
                    (read-child child)))
              (_ 0)))
        "#;
        let failure = analyze(source).expect_err("the selected child was mutated");
        assert!(
            failure
                .to_string()
                .contains("checked construction evidence"),
            "{failure}"
        );
    }

    #[test]
    fn test_exact_function_bind_requires_checked_initializer_evidence() {
        analyze("(bind (:function (:number) :number) step (fn (:number n) n))")
            .expect("a typed lambda proves the exact stored signature");

        analyze(
            "(bind by-two 2)\n\
             (bind (:function (:number) :number) add-two (fn (:number n) (+ n by-two)))\n\
             (bind (:function (:number) :string) describe\n\
               (fn (:number n) (template (add-two n) \" g\")))\n\
             (describe 40)",
        )
        .expect("a checked stored number function can feed a number-to-text callback");

        let missing = analyze("(bind (:function (:number) :number) step (opaque-call))")
            .expect_err("an opaque result cannot prove a stored signature")
            .to_string();
        assert!(
            missing.contains("no checked construction evidence")
                && missing.contains("typed lambda"),
            "{missing}"
        );

        analyze("(bind (:function (:number) :number) step (fn (:number n) (if true n \"bad\")))")
            .expect_err("the checked callback result rejects an incompatible branch");
    }

    #[test]
    fn test_exact_callback_can_capture_only_its_finite_literal_offset() {
        analyze(
            "(bind offset 2)\n\
             (bind (:function (:number) :number) step (fn (:number n) (+ n offset)))",
        )
        .expect("an immutable finite literal remains proof through callback capture");

        analyze(
            "(bind :number offset 2)\n\
             (bind (:function (:number) :number) step (fn (:number n) (+ n offset)))",
        )
        .expect(":number with a direct finite literal retains exact initializer provenance");

        analyze(
            "(bind one 1 offset 2)\n\
             (bind (:function (:number) :number) step (fn (:number n) (+ n offset)))",
        )
        .expect("each grouped direct literal keeps its own finite provenance");

        analyze(
            "(bind by-two 2)\n\
             (bind box (obj :value 1))\n\
             (Object:assign box (obj :value \"changed\"))\n\
             (bind (:function (:number) :number) step (fn (:number n) (+ n by-two)))",
        )
        .expect("an unrelated property write does not mutate an immutable numeric binding");

        analyze(
            "(bind offset 2)\n\
             (bind (:function (:number :number) :number) step\n\
               (fn (:number n :number offset) (+ n offset)))",
        )
        .expect_err("a callback parameter shadow does not inherit the outer literal");

        analyze(
            "(bind offset 2)\n\
             (bind (:function (:number) :number) step\n\
               (fn (:number n) (do (bind local 2) (+ n local))))",
        )
        .expect("a nested direct literal establishes its local finite provenance");

        analyze(
            "(bind offset 2)\n\
             (bind (:function (:number) :number) step\n\
               (fn (:number n) (do (bind offset \"tea\") (+ n offset))))",
        )
        .expect_err("a same-spelled nested shadow replaces finite provenance");

        analyze(
            "(bind offset 2)\n\
             (bind (:function (:number) :number) step\n\
               (fn (:number n) (do (bind first 1 offset \"tea\") (+ n offset))))",
        )
        .expect_err("a grouped nested shadow replaces finite provenance");

        analyze(
            "(type (Box T) :constructors ((Wrap :T value)))\n\
             (bind offset 2)\n\
             (bind (:function (:number) :number) step\n\
               (fn (:number n) (match (Box:Wrap \"tea\") ((Box:Wrap offset) (+ n offset)))))",
        )
        .expect_err("a match binding shadows the outer finite literal");

        analyze(
            "(bind :any erased 2)\n\
             (bind (:function (:number) :number) step (fn (:number n) (+ n erased)))",
        )
        .expect_err("explicit any erasure does not retain literal provenance");

        analyze(
            "(bind text \"two\")\n\
             (bind (:function (:number) :number) step (fn (:number n) (+ n text)))",
        )
        .expect_err("a captured string cannot prove finite numeric arithmetic");

        analyze(
            "(bind :number unknown (opaque-call))\n\
             (bind (:function (:number) :number) step (fn (:number n) (+ n unknown)))",
        )
        .expect_err("an opaque numeric initializer cannot prove finite provenance");
    }
}
