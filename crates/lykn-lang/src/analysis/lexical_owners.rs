use std::collections::{HashMap, HashSet};

use crate::{
    ast::{
        sexpr::{AnnotationOccurrenceId, QualifiedCallId, SExpr},
        surface::{
            ArrayParamElement, DestructuredField, ParamShape, SurfaceForm, TypeAnnotation,
            TypeReference,
        },
    },
    binding::{BindingKind, binding_names_in_pattern, binding_occurrences, kernel_param_names},
    classifier,
    codegen::names::direct_member_call_parts,
    diagnostics::{Diagnostic, Severity},
    reader::source_loc::Span,
    resolver,
};

use super::{
    BuiltinDtsType,
    local_types::{CaseRef, LocalTypes, OwnerRef},
};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(super) struct FieldLocator {
    pub(super) source_ordinal: usize,
    pub(super) constructor_index: usize,
    pub(super) field_index: usize,
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(super) struct ModuleBindingLocator {
    pub(super) source_ordinal: usize,
    pub(super) pair: usize,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub(super) struct FunctionLocator {
    source_ordinal: usize,
    path: Vec<FunctionPathStep>,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
enum FunctionPathStep {
    Body {
        clause: usize,
        expression: usize,
    },
    ParameterDefault {
        clause: usize,
        parameter: usize,
        nested: Vec<usize>,
    },
    ParameterComputedKey {
        clause: usize,
        parameter: usize,
        nested: Vec<usize>,
    },
    Precondition {
        clause: usize,
    },
    Postcondition {
        clause: usize,
    },
    ModuleBindPattern {
        pair: usize,
        nested: Vec<usize>,
    },
    ModuleBindInitializer {
        pair: usize,
    },
    BindInitializer {
        pair: usize,
    },
    DoBody {
        expression: usize,
    },
    MatchSubject,
    MatchGuard {
        clause: usize,
    },
    MatchBody {
        clause: usize,
        expression: usize,
    },
    ClassMember {
        member: usize,
    },
    RawPath(Vec<usize>),
    Child(usize),
}

struct ClassifiedClause<'a> {
    args: &'a [ParamShape],
    pre: Option<&'a SExpr>,
    body: &'a [SExpr],
    post: Option<&'a SExpr>,
}

#[derive(Debug)]
pub(super) struct LexicalOwners {
    fields: HashMap<FieldLocator, OwnerRef>,
    module_bindings: HashMap<ModuleBindingLocator, OwnerRef>,
    module_binding_types: HashMap<ModuleBindingLocator, HashMap<String, OwnerRef>>,
    annotation_owners: HashMap<AnnotationOccurrenceId, OwnerRef>,
    function_headers: HashMap<FunctionLocator, HashMap<String, OwnerRef>>,
    forward_owners: HashMap<String, OwnerRef>,
    import_owners: HashMap<String, OwnerRef>,
    visible: HashMap<String, Option<OwnerRef>>,
    root_bindings: HashMap<String, RootBindingFact>,
    capture_qualified_calls: bool,
    nested_function_diagnostics: Vec<Diagnostic>,
    nested_declaration_diagnostics: Vec<Diagnostic>,
    qualified_calls: Vec<QualifiedCall>,
    qualified_call_cases: HashMap<QualifiedCallId, CaseRef>,
    qualified_values: Vec<QualifiedValue>,
    qualified_value_cases: HashMap<QualifiedCallId, CaseRef>,
    qualified_emission_cases: HashMap<QualifiedCallId, CaseRef>,
    qualified_patterns: Vec<QualifiedPatternUse>,
    resolved_pattern_cases: HashMap<u64, CaseRef>,
    qualified_pattern_producers: HashMap<u64, (OwnerRef, String)>,
    resolved_pattern_producers: HashMap<u64, CaseRef>,
    observed_qualified_calls: HashSet<FunctionLocator>,
    observed_qualified_values: HashSet<FunctionLocator>,
}

#[derive(Debug)]
struct QualifiedCall {
    occurrence: Option<QualifiedCallId>,
    owner: OwnerRef,
    case_spelling: String,
    argument_count: usize,
    has_spread: bool,
    span: Span,
}

#[derive(Debug)]
struct QualifiedValue {
    occurrence: Option<QualifiedCallId>,
    owner: OwnerRef,
    case_spelling: String,
    span: Span,
}

#[derive(Debug)]
struct QualifiedPatternUse {
    id: u64,
    owner: Option<OwnerRef>,
    owner_spelling: String,
    case_spelling: String,
    arity: usize,
    span: Span,
    root_match: Option<FunctionLocator>,
    parent: Option<(u64, usize)>,
}

#[derive(Debug, Clone)]
struct RootBindingFact {
    span: Span,
    source_ordinal: usize,
    alias_owner: Option<OwnerRef>,
}

#[derive(Debug, Default)]
pub(super) struct OwnerFacts {
    root_bindings: HashMap<String, RootBindingFact>,
    fields: HashMap<FieldLocator, OwnerRef>,
    module_bindings: HashMap<ModuleBindingLocator, OwnerRef>,
    module_binding_types: HashMap<ModuleBindingLocator, HashMap<String, OwnerRef>>,
    annotation_owners: HashMap<AnnotationOccurrenceId, OwnerRef>,
    function_headers: HashMap<FunctionLocator, HashMap<String, OwnerRef>>,
    qualified_patterns: HashMap<u64, CaseRef>,
    qualified_emission_cases: HashMap<QualifiedCallId, CaseRef>,
}

impl LexicalOwners {
    pub(super) fn annotation_owners(
        &self,
    ) -> impl Iterator<Item = (AnnotationOccurrenceId, &OwnerRef)> {
        self.annotation_owners
            .iter()
            .map(|(id, owner)| (*id, owner))
    }
    pub(super) fn new(
        forward_owners: HashMap<String, OwnerRef>,
        capture_qualified_calls: bool,
    ) -> Self {
        Self {
            fields: HashMap::new(),
            module_bindings: HashMap::new(),
            module_binding_types: HashMap::new(),
            annotation_owners: HashMap::new(),
            function_headers: HashMap::new(),
            forward_owners,
            import_owners: HashMap::new(),
            visible: HashMap::new(),
            root_bindings: HashMap::new(),
            capture_qualified_calls,
            nested_function_diagnostics: Vec::new(),
            nested_declaration_diagnostics: Vec::new(),
            qualified_calls: Vec::new(),
            qualified_call_cases: HashMap::new(),
            qualified_values: Vec::new(),
            qualified_value_cases: HashMap::new(),
            qualified_emission_cases: HashMap::new(),
            qualified_patterns: Vec::new(),
            resolved_pattern_cases: HashMap::new(),
            qualified_pattern_producers: HashMap::new(),
            resolved_pattern_producers: HashMap::new(),
            observed_qualified_calls: HashSet::new(),
            observed_qualified_values: HashSet::new(),
        }
    }
    pub(super) fn set_import_owners(&mut self, owners: HashMap<String, OwnerRef>) {
        self.import_owners = owners;
    }

    pub(super) fn qualified_pattern_case(&self, id: u64) -> Option<&CaseRef> {
        self.resolved_pattern_cases.get(&id)
    }
    pub(super) fn field_owner(&self, locator: FieldLocator) -> Option<&OwnerRef> {
        self.fields.get(&locator)
    }

    pub(super) fn qualified_pattern_producer(&self, id: u64) -> Option<&CaseRef> {
        self.resolved_pattern_producers.get(&id)
    }

    pub(super) fn qualified_call_case(&self, id: QualifiedCallId) -> Option<&CaseRef> {
        self.qualified_call_cases.get(&id)
    }

    pub(super) fn qualified_value_case(&self, id: QualifiedCallId) -> Option<&CaseRef> {
        self.qualified_value_cases.get(&id)
    }

    /// Resolved case identity for a qualified expression, including fielded
    /// references. Callers distinguish reference and invocation by syntax.
    pub(super) fn qualified_reference_case(&self, id: QualifiedCallId) -> Option<&CaseRef> {
        self.qualified_emission_cases.get(&id)
    }

    pub(super) fn take_nested_function_diagnostics(&mut self) -> Vec<Diagnostic> {
        std::mem::take(&mut self.nested_function_diagnostics)
    }

    pub(super) fn take_nested_declaration_diagnostics(&mut self) -> Vec<Diagnostic> {
        std::mem::take(&mut self.nested_declaration_diagnostics)
    }

    /// Returns the exact module-scope source binding occurrence and, for a
    /// direct namespace alias, its independently resolved ADT owner.
    pub(super) fn root_binding(&self, name: &str) -> Option<(usize, Span, Option<&OwnerRef>)> {
        let fact = self.root_bindings.get(name)?;
        Some((fact.source_ordinal, fact.span, fact.alias_owner.as_ref()))
    }

    pub(super) fn root_binding_names(&self) -> impl Iterator<Item = (&str, Span)> {
        self.root_bindings
            .iter()
            .map(|(name, fact)| (name.as_str(), fact.span))
    }

    pub(super) fn validate_qualified_calls(
        &mut self,
        local_types: &LocalTypes,
        forms: &[SurfaceForm],
    ) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        for call in &self.qualified_calls {
            let Some(owner_name) = local_types.owner_name(&call.owner, forms) else {
                continue;
            };
            let Some(case) = local_types.case_for_owner(&call.owner, &call.case_spelling, forms)
            else {
                diagnostics.push(qualified_call_diagnostic(
                    format!(
                        "unknown case '{}' for type '{owner_name}'",
                        call.case_spelling
                    ),
                    call.span,
                ));
                continue;
            };
            let Some(field_count) = local_types.case_field_count(case, forms) else {
                continue;
            };
            if field_count == 0 {
                diagnostics.push(qualified_call_diagnostic(
                    format!(
                        "zero-field case '{owner_name}:{}' is a value and cannot be called",
                        call.case_spelling
                    ),
                    call.span,
                ));
            } else if !call.has_spread && call.argument_count != field_count {
                diagnostics.push(qualified_call_diagnostic(
                    format!(
                        "case '{owner_name}:{}' expects {field_count} argument(s), got {}",
                        call.case_spelling, call.argument_count
                    ),
                    call.span,
                ));
            } else if !call.has_spread
                && let Some(occurrence) = call.occurrence
            {
                self.qualified_call_cases.insert(occurrence, case.clone());
                self.qualified_emission_cases
                    .insert(occurrence, case.clone());
            }
        }
        for value in &self.qualified_values {
            let Some(owner_name) = local_types.owner_name(&value.owner, forms) else {
                continue;
            };
            let Some(case) = local_types.case_for_owner(&value.owner, &value.case_spelling, forms)
            else {
                diagnostics.push(qualified_call_diagnostic(
                    format!(
                        "unknown case '{}' for type '{owner_name}'",
                        value.case_spelling
                    ),
                    value.span,
                ));
                continue;
            };
            if local_types.case_field_count(case, forms) == Some(0)
                && let Some(occurrence) = value.occurrence
            {
                self.qualified_value_cases.insert(occurrence, case.clone());
            }
            if let Some(occurrence) = value.occurrence {
                self.qualified_emission_cases
                    .insert(occurrence, case.clone());
            }
        }
        diagnostics
    }

    pub(super) fn validate_qualified_patterns(
        &mut self,
        local_types: &LocalTypes,
        forms: &[SurfaceForm],
    ) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        let mut resolved_roots = HashMap::<FunctionLocator, OwnerRef>::new();
        let mut by_id = HashMap::<u64, &QualifiedPatternUse>::new();
        for usage in &self.qualified_patterns {
            by_id.insert(usage.id, usage);
            let Some(owner) = &usage.owner else {
                diagnostics.push(qualified_call_diagnostic(
                    format!(
                        "unknown owner '{}' in qualified pattern",
                        usage.owner_spelling
                    ),
                    usage.span,
                ));
                continue;
            };
            let Some(owner_name) = local_types.owner_name(owner, forms) else {
                continue;
            };
            if local_types.owner_is_inline_export(owner, forms) && !local_types.has_graph() {
                diagnostics.push(qualified_call_diagnostic(
                    format!("qualified patterns for inline/export type owner '{owner_name}' are not supported yet"),
                    usage.span,
                ));
                continue;
            }
            let Some(case) = local_types.case_for_owner(owner, &usage.case_spelling, forms) else {
                diagnostics.push(qualified_call_diagnostic(
                    format!(
                        "unknown case '{}' for type '{owner_name}'",
                        usage.case_spelling
                    ),
                    usage.span,
                ));
                continue;
            };
            let field_count = local_types
                .case_field_count(case, forms)
                .unwrap_or_default();
            if usage.arity != field_count {
                diagnostics.push(qualified_call_diagnostic(
                    format!(
                        "case '{owner_name}:{}' expects {field_count} pattern field(s), got {}",
                        usage.case_spelling, usage.arity
                    ),
                    usage.span,
                ));
            }
            if let Some(root_match) = &usage.root_match {
                if let Some(expected) = resolved_roots.get(root_match) {
                    if expected != owner {
                        let expected_name = local_types.owner_name(expected, forms).unwrap_or("?");
                        diagnostics.push(qualified_call_diagnostic(
                            format!(
                                "mixed constructor types in match: expected '{expected_name}', found '{owner_name}'"
                            ),
                            usage.span,
                        ));
                    }
                } else {
                    resolved_roots.insert(root_match.clone(), owner.clone());
                }
            }
            let expected_field_owner = usage.parent.and_then(|(parent_id, field_index)| {
                let parent = by_id.get(&parent_id)?;
                let parent_owner = parent.owner.as_ref()?;
                let parent_case =
                    local_types.case_for_owner(parent_owner, &parent.case_spelling, forms)?;
                let ordinal = local_types.owner_source_ordinal(&parent_case.owner)?;
                self.fields
                    .get(&FieldLocator {
                        source_ordinal: ordinal,
                        constructor_index: parent_case.constructor_index,
                        field_index,
                    })
                    .or_else(|| {
                        local_types.external_field_owner(
                            ordinal,
                            parent_case.constructor_index,
                            field_index,
                        )
                    })
            });
            if let Some(expected) = expected_field_owner
                && expected != owner
            {
                let expected_name = local_types.owner_name(expected, forms).unwrap_or("?");
                diagnostics.push(qualified_call_diagnostic(
                    format!(
                        "nested constructor type mismatch: expected '{expected_name}', found '{owner_name}'"
                    ),
                    usage.span,
                ));
            }
            self.resolved_pattern_cases.insert(usage.id, case.clone());
        }
        for (id, (owner, case_spelling)) in &self.qualified_pattern_producers {
            if let Some(case) = local_types.case_for_owner(owner, case_spelling, forms) {
                self.resolved_pattern_producers.insert(*id, case.clone());
            }
        }
        diagnostics
    }

    pub(super) fn activate_qualified_private_owners(
        &self,
        local_types: &mut LocalTypes,
        forms: &[SurfaceForm],
    ) {
        for (owner, spelling) in self
            .qualified_calls
            .iter()
            .map(|usage| (&usage.owner, usage.case_spelling.as_str()))
            .chain(
                self.qualified_values
                    .iter()
                    .map(|usage| (&usage.owner, usage.case_spelling.as_str())),
            )
        {
            if local_types.case_for_owner(owner, spelling, forms).is_some() {
                local_types.activate_private_owner(owner, forms);
            }
        }
        for usage in &self.qualified_patterns {
            if let Some(owner) = &usage.owner
                && local_types
                    .case_for_owner(owner, &usage.case_spelling, forms)
                    .is_some()
            {
                local_types.activate_private_owner(owner, forms);
            }
        }
    }

    fn observe_qualified_pattern(
        &mut self,
        pattern: &crate::ast::surface::Pattern,
        scope: &HashMap<String, Option<OwnerRef>>,
        root_match: Option<&FunctionLocator>,
        parent: Option<(u64, usize)>,
    ) {
        if !self.capture_qualified_calls {
            return;
        }
        use crate::ast::surface::Pattern;
        match pattern {
            Pattern::QualifiedConstructor {
                qualifier,
                case_name,
                occurrence: Some(id),
                bindings,
                span,
            } => {
                let owner_spelling = qualifier.as_atom().unwrap_or_default().to_string();
                let owner = lookup_owner(&owner_spelling, scope, &self.forward_owners);
                self.qualified_patterns.push(QualifiedPatternUse {
                    id: *id,
                    owner,
                    owner_spelling,
                    case_spelling: case_name.clone(),
                    arity: bindings.len(),
                    span: *span,
                    root_match: root_match.cloned(),
                    parent,
                });
                for (index, binding) in bindings.iter().enumerate() {
                    self.observe_qualified_pattern(binding, scope, None, Some((*id, index)));
                }
            }
            Pattern::Constructor { bindings, .. } => {
                for binding in bindings {
                    self.observe_qualified_pattern(binding, scope, None, None);
                }
            }
            Pattern::Obj { pairs, .. } => {
                for (_, child) in pairs {
                    self.observe_qualified_pattern(child, scope, None, None);
                }
            }
            Pattern::QualifiedConstructor { bindings, .. } => {
                for binding in bindings {
                    self.observe_qualified_pattern(binding, scope, None, None);
                }
            }
            Pattern::Wildcard(_) | Pattern::Literal(_) | Pattern::Binding { .. } => {}
        }
    }

    fn associate_qualified_pattern_producer(
        &mut self,
        target: &SExpr,
        patterns: &[crate::ast::surface::Pattern],
        scope: &HashMap<String, Option<OwnerRef>>,
    ) {
        if !self.capture_qualified_calls {
            return;
        }
        let Some((owner_spelling, case_spelling)) = target
            .as_list()
            .and_then(|values| values.first())
            .and_then(direct_member_call_parts)
        else {
            return;
        };
        let Some(owner) = lookup_owner(owner_spelling, scope, &self.forward_owners) else {
            return;
        };
        for pattern in patterns {
            if let crate::ast::surface::Pattern::QualifiedConstructor {
                occurrence: Some(id),
                ..
            } = pattern
            {
                self.qualified_pattern_producers
                    .insert(*id, (owner.clone(), case_spelling.to_owned()));
            }
        }
    }

    fn observe_qualified_call(
        &mut self,
        head: &SExpr,
        args: &[SExpr],
        span: Span,
        scope: &HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        if !self.capture_qualified_calls {
            return;
        }
        let Some((owner_name, case_spelling)) = direct_member_call_parts(head) else {
            return;
        };
        let Some(owner) = lookup_owner(owner_name, scope, &self.forward_owners) else {
            return;
        };
        if !self.observed_qualified_calls.insert(locator.clone()) {
            return;
        }
        self.qualified_calls.push(QualifiedCall {
            occurrence: head.qualified_call_id(),
            owner,
            case_spelling: case_spelling.to_owned(),
            argument_count: args.len(),
            has_spread: args.iter().any(is_spread_argument),
            span,
        });
    }

    fn observe_qualified_value(
        &mut self,
        expression: &SExpr,
        scope: &HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        if !self.capture_qualified_calls {
            return;
        }
        // A direct call is recorded at its parent occurrence. Its callee is
        // visited as a value child for scope traversal, but must not produce a
        // second unknown-case diagnostic.
        if matches!(locator.path.last(), Some(FunctionPathStep::Child(0)))
            && locator
                .parent()
                .is_some_and(|parent| self.observed_qualified_calls.contains(&parent))
        {
            return;
        }
        let Some((owner_name, case_spelling)) = direct_member_call_parts(expression) else {
            return;
        };
        let Some(owner) = lookup_owner(owner_name, scope, &self.forward_owners) else {
            return;
        };
        if !self.observed_qualified_values.insert(locator.clone()) {
            return;
        }
        self.qualified_values.push(QualifiedValue {
            occurrence: expression.qualified_call_id(),
            owner,
            case_spelling: case_spelling.to_owned(),
            span: expression.span(),
        });
    }

    pub(super) fn observe_form(
        &mut self,
        forms: &[SurfaceForm],
        source_ordinal: usize,
        form: &SurfaceForm,
        local_types: &LocalTypes,
    ) {
        if self.forward_owners.is_empty() && !self.capture_qualified_calls {
            return;
        }
        if let Some(declaration) = local_types.declaration_at_forms(forms, source_ordinal) {
            if declaration.parameters.is_empty() {
                for (constructor_index, constructor) in declaration.constructors.iter().enumerate()
                {
                    for (field_index, field) in constructor.fields.iter().enumerate() {
                        if BuiltinDtsType::parse(&field.type_ann.name).is_some() {
                            continue;
                        }
                        if let Some(owner) =
                            lookup_owner(&field.type_ann.name, &self.visible, &self.forward_owners)
                        {
                            if self.capture_qualified_calls
                                && let Some(occurrence) = field.type_ann.occurrence
                            {
                                self.annotation_owners.insert(occurrence, owner.clone());
                            }
                            self.fields.insert(
                                FieldLocator {
                                    source_ordinal,
                                    constructor_index,
                                    field_index,
                                },
                                owner,
                            );
                        }
                    }
                }
            }
            if let Some(owner) = self.forward_owners.get(declaration.name).cloned() {
                self.visible
                    .insert(declaration.name.to_string(), Some(owner));
            }
        } else {
            if !self.observe_top_level_bindings(form, source_ordinal) {
                self.observe_top_level_function(form, source_ordinal);
                if function_payload(form).is_none() {
                    let visible = std::mem::take(&mut self.visible);
                    self.observe_surface_children(
                        form,
                        &visible,
                        &FunctionLocator::root(source_ordinal),
                    );
                    self.visible = visible;
                }
                collect_visible_bindings(
                    form,
                    source_ordinal,
                    true,
                    &self.forward_owners,
                    &mut self.visible,
                    &mut self.root_bindings,
                );
                if let SurfaceForm::KernelPassthrough { raw, .. } = form
                    && let Some(parts) = raw.as_list()
                    && parts.first().and_then(SExpr::as_form_head) == Some("import")
                    && let Some(specs) = parts
                        .get(2)
                        .and_then(SExpr::as_list)
                        .or_else(|| parts.get(3).and_then(SExpr::as_list))
                {
                    for spec in specs {
                        let local = spec
                            .as_list()
                            .and_then(|alias| alias.get(2))
                            .unwrap_or(spec)
                            .as_atom();
                        if let Some(local) = local
                            && let Some(owner) = self.import_owners.get(local)
                        {
                            self.visible.insert(local.to_owned(), Some(owner.clone()));
                        }
                    }
                }
            }
        }
    }

    fn observe_top_level_bindings(&mut self, form: &SurfaceForm, source_ordinal: usize) -> bool {
        let locator = FunctionLocator::root(source_ordinal);
        match form {
            SurfaceForm::Bind {
                name,
                type_ann,
                value,
                ..
            } => {
                self.observe_binding_pair(
                    name,
                    type_ann.as_ref(),
                    value,
                    source_ordinal,
                    0,
                    &locator,
                );
                true
            }
            SurfaceForm::BindGroup { bindings, .. } => {
                for (pair, binding) in bindings.iter().enumerate() {
                    self.observe_binding_pair(
                        &binding.name,
                        binding.type_ann.as_ref(),
                        &binding.value,
                        source_ordinal,
                        pair,
                        &locator,
                    );
                }
                true
            }
            SurfaceForm::Export { inner, .. } => match inner.as_ref() {
                SurfaceForm::Bind {
                    name,
                    type_ann,
                    value,
                    ..
                } => {
                    let inline = locator.nested(FunctionPathStep::Child(1));
                    self.observe_binding_pair(
                        name,
                        type_ann.as_ref(),
                        value,
                        source_ordinal,
                        0,
                        &inline,
                    );
                    true
                }
                SurfaceForm::BindGroup { bindings, .. } => {
                    let inline = locator.nested(FunctionPathStep::Child(1));
                    for (pair, binding) in bindings.iter().enumerate() {
                        self.observe_binding_pair(
                            &binding.name,
                            binding.type_ann.as_ref(),
                            &binding.value,
                            source_ordinal,
                            pair,
                            &inline,
                        );
                    }
                    true
                }
                _ => false,
            },
            _ => false,
        }
    }

    fn observe_binding_pair(
        &mut self,
        pattern: &SExpr,
        type_ann: Option<&TypeAnnotation>,
        value: &SExpr,
        source_ordinal: usize,
        pair: usize,
        locator: &FunctionLocator,
    ) {
        if self.capture_qualified_calls
            && pattern.as_atom().is_some_and(|name| name != "_")
            && let Some(application) = type_ann.and_then(|ann| ann.application.as_deref())
        {
            let mut owners = HashMap::new();
            capture_type_reference_owners(
                application,
                &self.visible,
                &self.forward_owners,
                &mut owners,
            );
            self.module_binding_types.insert(
                ModuleBindingLocator {
                    source_ordinal,
                    pair,
                },
                owners,
            );
        }
        if let Some(type_ann) = type_ann
            && pattern.as_atom().is_some_and(|name| name != "_")
            && BuiltinDtsType::parse(&type_ann.name).is_none()
            && let Some(owner) = lookup_owner(&type_ann.name, &self.visible, &self.forward_owners)
        {
            if self.capture_qualified_calls
                && let Some(occurrence) = type_ann.occurrence
            {
                self.annotation_owners.insert(occurrence, owner.clone());
            }
            self.module_bindings.insert(
                ModuleBindingLocator {
                    source_ordinal,
                    pair,
                },
                owner,
            );
        }
        let visible = std::mem::take(&mut self.visible);
        self.observe_expr(
            value,
            &visible,
            &locator.nested(FunctionPathStep::ModuleBindInitializer { pair }),
        );
        for slot in crate::lexical_regions::raw_pattern_paths(pattern) {
            if let Some(value) = crate::lexical_regions::at_path(pattern, &slot.path) {
                self.observe_expr(
                    value,
                    &visible,
                    &locator.nested(FunctionPathStep::ModuleBindPattern {
                        pair,
                        nested: slot.path.0,
                    }),
                );
            }
        }
        self.visible = visible;
        let owner = alias_owner(pattern, value, &self.visible, &self.forward_owners);
        record_root_pattern(
            pattern,
            owner.clone(),
            source_ordinal,
            &mut self.root_bindings,
        );
        introduce_pattern(pattern, owner, &mut self.visible);
    }

    fn observe_top_level_function(&mut self, form: &SurfaceForm, source_ordinal: usize) {
        let Some(function) = function_payload(form) else {
            return;
        };
        let locator = FunctionLocator::root(source_ordinal);
        let incoming = self.visible.clone();
        self.observe_surface_function(function, &incoming, &locator);
    }

    fn observe_classified_clause(
        &mut self,
        clause: ClassifiedClause<'_>,
        clause_index: usize,
        header_scope: &HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        let mut clause_scope = header_scope.clone();
        for shape in clause.args {
            introduce_shape_bindings(shape, &mut clause_scope);
        }
        for (parameter_index, shape) in clause.args.iter().enumerate() {
            self.observe_shape_defaults(
                shape,
                clause_index,
                parameter_index,
                &mut clause_scope,
                locator,
                &mut Vec::new(),
            );
        }
        if let Some(pre) = clause.pre {
            self.observe_expr(
                pre,
                &clause_scope,
                &locator.nested(FunctionPathStep::Precondition {
                    clause: clause_index,
                }),
            );
        }
        self.observe_sequence(
            clause.body.iter().enumerate().map(|(index, expression)| {
                (
                    expression,
                    locator.nested(FunctionPathStep::Body {
                        clause: clause_index,
                        expression: index,
                    }),
                )
            }),
            &mut clause_scope,
        );
        if let Some(post) = clause.post {
            self.observe_expr(
                post,
                &clause_scope,
                &locator.nested(FunctionPathStep::Postcondition {
                    clause: clause_index,
                }),
            );
        }
    }

    fn observe_shape_defaults(
        &mut self,
        shape: &ParamShape,
        clause: usize,
        parameter: usize,
        scope: &mut HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
        nested: &mut Vec<usize>,
    ) {
        match shape {
            ParamShape::Simple(parameter_shape) => {
                if let Some(value) = &parameter_shape.default_value {
                    self.observe_parameter_default(
                        value, clause, parameter, nested, scope, locator,
                    );
                }
            }
            ParamShape::DestructuredObject { fields, .. } => {
                for (index, field) in fields.iter().enumerate() {
                    nested.push(index);
                    match field {
                        DestructuredField::Simple(parameter_shape) => {
                            if let Some(value) = &parameter_shape.default_value {
                                self.observe_parameter_default(
                                    value, clause, parameter, nested, scope, locator,
                                );
                            }
                        }
                        DestructuredField::Nested { pattern, .. } => self.observe_shape_defaults(
                            pattern, clause, parameter, scope, locator, nested,
                        ),
                    }
                    nested.pop();
                }
            }
            ParamShape::DestructuredArray { elements, .. } => {
                for (index, element) in elements.iter().enumerate() {
                    nested.push(index);
                    match element {
                        ArrayParamElement::Typed(parameter_shape)
                        | ArrayParamElement::Rest(parameter_shape) => {
                            if let Some(value) = &parameter_shape.default_value {
                                self.observe_parameter_default(
                                    value, clause, parameter, nested, scope, locator,
                                );
                            }
                        }
                        ArrayParamElement::Nested { pattern, .. }
                        | ArrayParamElement::NestedWithAlias { pattern, .. } => {
                            self.observe_shape_defaults(
                                pattern, clause, parameter, scope, locator, nested,
                            );
                        }
                        ArrayParamElement::Skip(_) => {}
                    }
                    nested.pop();
                }
            }
        }
    }

    fn observe_parameter_default(
        &mut self,
        value: &SExpr,
        clause: usize,
        parameter: usize,
        nested: &[usize],
        scope: &mut HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        self.observe_expr(
            value,
            scope,
            &locator.nested(FunctionPathStep::ParameterDefault {
                clause,
                parameter,
                nested: nested.to_vec(),
            }),
        );
    }

    fn capture_header(
        &mut self,
        locator: &FunctionLocator,
        function: &SurfaceForm,
        scope: &HashMap<String, Option<OwnerRef>>,
    ) {
        let mut names = Vec::new();
        collect_header_annotations(function, &mut names);
        let mut captured = HashMap::new();
        for annotation in names {
            if self.capture_qualified_calls
                && let Some(application) = annotation.application.as_deref()
            {
                capture_type_reference_owners(
                    application,
                    scope,
                    &self.forward_owners,
                    &mut captured,
                );
            }
            if BuiltinDtsType::parse(&annotation.name).is_some() {
                continue;
            }
            if let Some(owner) = lookup_owner(&annotation.name, scope, &self.forward_owners) {
                if self.capture_qualified_calls
                    && let Some(occurrence) = annotation.occurrence
                {
                    self.annotation_owners.insert(occurrence, owner.clone());
                }
                captured.insert(annotation.name.to_string(), owner);
            }
        }
        if !captured.is_empty() {
            self.function_headers.insert(locator.clone(), captured);
        }
    }

    fn observe_sequence<'a>(
        &mut self,
        expressions: impl IntoIterator<Item = (&'a SExpr, FunctionLocator)>,
        scope: &mut HashMap<String, Option<OwnerRef>>,
    ) {
        for (expression, locator) in expressions {
            if is_binding_head(expression) {
                self.observe_binding_form(expression, scope, &locator);
                continue;
            }
            self.observe_expr(expression, scope, &locator);
            for site in resolver::enclosing_declaration_sites_if(expression, &|name| {
                has_ordinary_binding(scope, name)
            }) {
                scope.insert(site.name, None);
            }
        }
    }

    fn observe_binding_form(
        &mut self,
        expression: &SExpr,
        scope: &mut HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        let Some(values) = expression.as_list() else {
            return;
        };
        let slots = if let Some(slots) = resolver::grouped_bind_slots(values) {
            slots
        } else if values.len() == 3 {
            vec![resolver::BindGroupSlot {
                name_index: 1,
                value_index: 2,
            }]
        } else if values.len() == 4 && values[1].is_keyword() {
            vec![resolver::BindGroupSlot {
                name_index: 2,
                value_index: 3,
            }]
        } else {
            return;
        };
        for (pair, slot) in slots.iter().enumerate() {
            let (Some(pattern), Some(value)) =
                (values.get(slot.name_index), values.get(slot.value_index))
            else {
                continue;
            };
            if self.capture_qualified_calls
                && let Some(annotation) = slot
                    .name_index
                    .checked_sub(1)
                    .and_then(|index| values.get(index))
                    .filter(|expr| expr.is_keyword())
                && let Some(annotation_name) = annotation.as_keyword()
                && BuiltinDtsType::parse(annotation_name).is_none()
                && let Some(owner) = lookup_owner(annotation_name, scope, &self.forward_owners)
                && let Some(occurrence) = annotation.annotation_occurrence_id()
            {
                self.annotation_owners.insert(occurrence, owner);
            }
            self.observe_scoped_binding_value_and_pattern(
                pattern,
                value,
                scope,
                locator,
                pair,
                &[slot.name_index],
            );
        }
    }

    fn observe_scoped_binding_value_and_pattern(
        &mut self,
        pattern: &SExpr,
        value: &SExpr,
        scope: &mut HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
        pair: usize,
        pattern_prefix: &[usize],
    ) {
        self.observe_expr(
            value,
            scope,
            &locator.nested(FunctionPathStep::BindInitializer { pair }),
        );
        for expression_slot in crate::lexical_regions::raw_pattern_paths(pattern) {
            if let Some(value) = crate::lexical_regions::at_path(pattern, &expression_slot.path) {
                self.observe_expr(
                    value,
                    scope,
                    &locator.nested(FunctionPathStep::RawPath(
                        [pattern_prefix, &expression_slot.path.0].concat(),
                    )),
                );
            }
        }
        let owner = alias_owner(pattern, value, scope, &self.forward_owners);
        introduce_pattern(pattern, owner, scope);
    }

    fn observe_expr(
        &mut self,
        expression: &SExpr,
        scope: &HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        self.observe_qualified_value(expression, scope, locator);
        if let Some(classification) = classifier::classify_nested_statement_result(expression) {
            match classification {
                Ok(classified) => {
                    if self.capture_qualified_calls
                        && matches!(&classified, SurfaceForm::GenericFunc { .. })
                    {
                        self.nested_function_diagnostics.push(Diagnostic {
                            severity: Severity::Error,
                            message: "parametric functions are supported only as direct local top-level definitions".into(),
                            span: expression.span(),
                            suggestion: None,
                        });
                    }
                    if self.capture_qualified_calls
                        && let SurfaceForm::Func { clauses, .. } = &classified
                        && let Some(span) = clauses.iter().find_map(|clause| {
                            clause
                                .returns
                                .as_ref()
                                .and_then(|ann| ann.application.as_deref())
                                .map(|app| app.span)
                                .or_else(|| {
                                    clause
                                        .args
                                        .iter()
                                        .flat_map(|shape| shape.typed_params())
                                        .find_map(|parameter| {
                                            parameter
                                                .type_ann
                                                .application
                                                .as_deref()
                                                .map(|app| app.span)
                                        })
                                })
                        })
                    {
                        self.nested_function_diagnostics.push(Diagnostic {
                            severity: Severity::Error,
                            message: "applied :returns and :args are supported only on direct local functions".to_string(),
                            span,
                            suggestion: None,
                        });
                    }
                    if self.capture_qualified_calls
                        && matches!(
                            &classified,
                            SurfaceForm::Type { parameters, .. } if !parameters.is_empty()
                        )
                    {
                        self.nested_declaration_diagnostics.push(Diagnostic {
                            severity: Severity::Error,
                            message: "parametric type module: nested generic type declarations are not supported in L1".to_string(),
                            span: expression.span(),
                            suggestion: None,
                        });
                    }
                    if let SurfaceForm::KernelPassthrough { raw, .. } = &classified {
                        if is_marked_kernel_escape(raw) {
                            self.observe_raw_kernel_expression(raw, scope, locator);
                        } else {
                            self.observe_raw_expression(raw, scope, locator);
                        }
                        return;
                    }
                    if self.observe_classified(&classified, Some(expression), scope, locator) {
                        return;
                    }
                }
                Err(diagnostic) => {
                    let source_function_head = expression
                        .as_list()
                        .and_then(|values| values.first())
                        .and_then(SExpr::as_form_head)
                        .is_some_and(|head| matches!(head, "func" | "genfunc"));
                    if self.capture_qualified_calls
                        && source_function_head
                        && classifier::forms::is_nested_function_diagnostic(&diagnostic)
                    {
                        self.nested_function_diagnostics.push(diagnostic);
                    }
                }
            }
        }
        if expression
            .as_list()
            .and_then(|values| values.first())
            .and_then(SExpr::as_form_head)
            .is_some_and(|head| head.starts_with("kernel:"))
        {
            self.observe_raw_kernel_expression(expression, scope, locator);
            return;
        }
        self.observe_raw_expression(expression, scope, locator);
    }

    /// Visit the executable children retained by a classified module root or
    /// nested surface form. Grammar data stays in the classifier's records.
    fn observe_surface_children(
        &mut self,
        form: &SurfaceForm,
        scope: &HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        match form {
            SurfaceForm::Func { .. }
            | SurfaceForm::GenericFunc { .. }
            | SurfaceForm::Genfunc { .. }
            | SurfaceForm::Fn { .. }
            | SurfaceForm::Genfn { .. }
            | SurfaceForm::Lambda { .. } => {}
            SurfaceForm::KernelPassthrough { raw, .. } => {
                if is_marked_kernel_escape(raw) {
                    self.observe_raw_kernel_expression(raw, scope, locator);
                } else {
                    self.observe_raw_expression(raw, scope, locator);
                }
            }
            SurfaceForm::FunctionCall {
                head, args, span, ..
            } => {
                self.observe_qualified_call(head, args, *span, scope, locator);
                self.observe_expr(head, scope, &locator.nested(FunctionPathStep::Child(0)));
                for (index, argument) in args.iter().enumerate() {
                    self.observe_expr(
                        argument,
                        scope,
                        &locator.nested(FunctionPathStep::Child(index + 1)),
                    );
                }
            }
            SurfaceForm::Async { inner, .. } => {
                self.observe_surface_form_at(
                    inner,
                    scope,
                    &locator.nested(FunctionPathStep::Child(1)),
                );
            }
            SurfaceForm::Export { inner, .. } => {
                self.observe_surface_form_at(
                    inner,
                    scope,
                    &locator.nested(FunctionPathStep::Child(1)),
                );
            }
            SurfaceForm::Do { body, .. } => {
                let mut local_scope = scope.clone();
                self.observe_sequence(
                    body.iter().enumerate().map(|(index, expression)| {
                        (
                            expression,
                            locator.nested(FunctionPathStep::DoBody { expression: index }),
                        )
                    }),
                    &mut local_scope,
                );
            }
            SurfaceForm::Let { bindings, body, .. } => {
                let mut let_scope = scope.clone();
                let mut name_index = 0;
                for (pair, binding) in bindings.iter().enumerate() {
                    if let Some(type_ann) = &binding.type_ann {
                        if self.capture_qualified_calls
                            && BuiltinDtsType::parse(&type_ann.name).is_none()
                            && let Some(owner) =
                                lookup_owner(&type_ann.name, &let_scope, &self.forward_owners)
                            && let Some(occurrence) = type_ann.occurrence
                        {
                            self.annotation_owners.insert(occurrence, owner);
                        }
                        name_index += 1;
                    }

                    self.observe_scoped_binding_value_and_pattern(
                        &binding.name,
                        &binding.value,
                        &mut let_scope,
                        locator,
                        pair,
                        &[1, name_index],
                    );
                    name_index += 2;
                }
                self.observe_sequence(
                    body.iter().enumerate().map(|(index, expression)| {
                        (
                            expression,
                            locator.nested(FunctionPathStep::Child(index + 2)),
                        )
                    }),
                    &mut let_scope,
                );
            }
            SurfaceForm::Match {
                target, clauses, ..
            } => {
                self.associate_qualified_pattern_producer(
                    target,
                    &clauses
                        .iter()
                        .map(|clause| clause.pattern.clone())
                        .collect::<Vec<_>>(),
                    scope,
                );
                self.observe_expr(
                    target,
                    scope,
                    &locator.nested(FunctionPathStep::MatchSubject),
                );
                for (clause_index, clause) in clauses.iter().enumerate() {
                    self.observe_qualified_pattern(&clause.pattern, scope, Some(locator), None);
                    let mut clause_scope = scope.clone();
                    introduce_classified_pattern(&clause.pattern, &mut clause_scope);
                    if let Some(guard) = &clause.guard {
                        self.observe_expr(
                            guard,
                            &clause_scope,
                            &locator.nested(FunctionPathStep::MatchGuard {
                                clause: clause_index,
                            }),
                        );
                    }
                    self.observe_sequence(
                        clause.body.iter().enumerate().map(|(expression, value)| {
                            (
                                value,
                                locator.nested(FunctionPathStep::MatchBody {
                                    clause: clause_index,
                                    expression,
                                }),
                            )
                        }),
                        &mut clause_scope,
                    );
                }
            }
            SurfaceForm::Cond { clauses, .. } => {
                for (index, clause) in clauses.iter().enumerate() {
                    let branch_locator = locator.nested(FunctionPathStep::Child(index + 1));
                    if let Some(test) = &clause.test {
                        self.observe_expr(
                            test,
                            scope,
                            &branch_locator.nested(FunctionPathStep::Child(0)),
                        );
                    }
                    self.observe_expr(
                        &clause.result,
                        scope,
                        &branch_locator.nested(FunctionPathStep::Child(1)),
                    );
                }
            }
            SurfaceForm::IfLet {
                pattern,
                expr,
                then_body,
                else_body,
                ..
            } => {
                self.observe_qualified_pattern(pattern, scope, None, None);
                self.observe_expr(
                    expr,
                    scope,
                    &locator
                        .nested(FunctionPathStep::Child(1))
                        .nested(FunctionPathStep::Child(1)),
                );
                let mut then_scope = scope.clone();
                introduce_classified_pattern(pattern, &mut then_scope);
                self.observe_expr(
                    then_body,
                    &then_scope,
                    &locator.nested(FunctionPathStep::Child(2)),
                );
                if let Some(else_body) = else_body {
                    self.observe_expr(
                        else_body,
                        scope,
                        &locator.nested(FunctionPathStep::Child(3)),
                    );
                }
            }
            SurfaceForm::WhenLet {
                pattern,
                expr,
                body,
                ..
            } => {
                self.observe_qualified_pattern(pattern, scope, None, None);
                self.observe_expr(
                    expr,
                    scope,
                    &locator
                        .nested(FunctionPathStep::Child(1))
                        .nested(FunctionPathStep::Child(1)),
                );
                let mut body_scope = scope.clone();
                introduce_classified_pattern(pattern, &mut body_scope);
                self.observe_sequence(
                    body.iter().enumerate().map(|(index, expression)| {
                        (
                            expression,
                            locator.nested(FunctionPathStep::Child(index + 2)),
                        )
                    }),
                    &mut body_scope,
                );
            }
            SurfaceForm::Class {
                name,
                superclass,
                members,
                ..
            } => {
                self.observe_class_members(Some(name), superclass, members, None, scope, locator);
            }
            SurfaceForm::ClassExpr {
                superclass,
                members,
                ..
            } => {
                self.observe_class_members(None, superclass, members, None, scope, locator);
            }
            SurfaceForm::Cell { value, .. } => {
                self.observe_expr(value, scope, &locator.nested(FunctionPathStep::Child(1)));
            }
            SurfaceForm::Obj { pairs, .. } => {
                for (index, (_, value)) in pairs.iter().enumerate() {
                    self.observe_expr(
                        value,
                        scope,
                        &locator.nested(FunctionPathStep::Child(index + 1)),
                    );
                }
            }
            SurfaceForm::And { args, .. } | SurfaceForm::Or { args, .. } => {
                for (index, argument) in args.iter().enumerate() {
                    self.observe_expr(
                        argument,
                        scope,
                        &locator.nested(FunctionPathStep::Child(index + 1)),
                    );
                }
            }
            SurfaceForm::Not { operand, .. }
            | SurfaceForm::Express {
                target: operand, ..
            } => {
                self.observe_expr(operand, scope, &locator.nested(FunctionPathStep::Child(1)));
            }
            SurfaceForm::Conj { arr, value, .. } => {
                self.observe_expr(arr, scope, &locator.nested(FunctionPathStep::Child(1)));
                self.observe_expr(value, scope, &locator.nested(FunctionPathStep::Child(2)));
            }
            SurfaceForm::Assoc { obj, pairs, .. } => {
                self.observe_expr(obj, scope, &locator.nested(FunctionPathStep::Child(1)));
                for (index, (_, value)) in pairs.iter().enumerate() {
                    self.observe_expr(
                        value,
                        scope,
                        &locator.nested(FunctionPathStep::Child(index + 2)),
                    );
                }
            }
            SurfaceForm::Reset { target, value, .. } | SurfaceForm::Set { target, value, .. } => {
                self.observe_expr(target, scope, &locator.nested(FunctionPathStep::Child(1)));
                self.observe_expr(value, scope, &locator.nested(FunctionPathStep::Child(2)));
            }
            SurfaceForm::Swap {
                target,
                func,
                extra_args,
                ..
            } => {
                self.observe_expr(target, scope, &locator.nested(FunctionPathStep::Child(1)));
                self.observe_expr(func, scope, &locator.nested(FunctionPathStep::Child(2)));
                for (index, value) in extra_args.iter().enumerate() {
                    self.observe_expr(
                        value,
                        scope,
                        &locator.nested(FunctionPathStep::Child(index + 3)),
                    );
                }
            }
            SurfaceForm::MultiSet { clauses, .. } => {
                for (index, (target, value)) in clauses.iter().enumerate() {
                    self.observe_expr(
                        target,
                        scope,
                        &locator
                            .nested(FunctionPathStep::Child(1))
                            .nested(FunctionPathStep::Child(index + 1))
                            .nested(FunctionPathStep::Child(1)),
                    );
                    self.observe_expr(
                        value,
                        scope,
                        &locator
                            .nested(FunctionPathStep::Child(1))
                            .nested(FunctionPathStep::Child(index + 1))
                            .nested(FunctionPathStep::Child(2)),
                    );
                }
            }
            SurfaceForm::MultiSwap { clauses, .. } => {
                for (index, (target, func, extra_args)) in clauses.iter().enumerate() {
                    let clause = locator
                        .nested(FunctionPathStep::Child(1))
                        .nested(FunctionPathStep::Child(index + 1));
                    self.observe_expr(target, scope, &clause.nested(FunctionPathStep::Child(1)));
                    self.observe_expr(func, scope, &clause.nested(FunctionPathStep::Child(2)));
                    for (arg, value) in extra_args.iter().enumerate() {
                        self.observe_expr(
                            value,
                            scope,
                            &clause.nested(FunctionPathStep::Child(arg + 3)),
                        );
                    }
                }
            }
            SurfaceForm::Eq { args, .. } => {
                for (index, value) in args.iter().enumerate() {
                    self.observe_expr(
                        value,
                        scope,
                        &locator.nested(FunctionPathStep::Child(index + 1)),
                    );
                }
            }
            SurfaceForm::NotEq { left, right, .. } => {
                self.observe_expr(left, scope, &locator.nested(FunctionPathStep::Child(1)));
                self.observe_expr(right, scope, &locator.nested(FunctionPathStep::Child(2)));
            }
            SurfaceForm::Dissoc { obj, .. } => {
                self.observe_expr(obj, scope, &locator.nested(FunctionPathStep::Child(1)));
            }
            SurfaceForm::SetSymbol {
                obj, key, value, ..
            } => {
                self.observe_expr(obj, scope, &locator.nested(FunctionPathStep::Child(1)));
                self.observe_expr(key, scope, &locator.nested(FunctionPathStep::Child(2)));
                self.observe_expr(value, scope, &locator.nested(FunctionPathStep::Child(3)));
            }
            SurfaceForm::ThreadFirst { initial, steps, .. }
            | SurfaceForm::ThreadLast { initial, steps, .. }
            | SurfaceForm::SomeThreadFirst { initial, steps, .. }
            | SurfaceForm::SomeThreadLast { initial, steps, .. } => {
                self.observe_expr(initial, scope, &locator.nested(FunctionPathStep::Child(1)));
                for (step_index, step) in steps.iter().enumerate() {
                    if let crate::ast::surface::ThreadingStep::Call(values) = step {
                        for (argument_index, argument) in values.iter().enumerate() {
                            if argument_index == 0 && argument.is_keyword() {
                                continue;
                            }
                            self.observe_expr(
                                argument,
                                scope,
                                &locator
                                    .nested(FunctionPathStep::Child(step_index + 2))
                                    .nested(FunctionPathStep::Child(argument_index)),
                            );
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// Classify genuine nested surface heads first, then follow only the
    /// resolver and writer's actual raw expression roles.
    fn observe_raw_kernel_expression(
        &mut self,
        expression: &SExpr,
        scope: &HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        // Raw kernel/escape regions still need lexical scope observations, but
        // their calls are not authenticated Source applications. Keep the
        // role gate active across every recursive observation of this tree.
        let capture_qualified_calls = std::mem::replace(&mut self.capture_qualified_calls, false);
        self.observe_raw_expression(expression, scope, locator);
        self.capture_qualified_calls = capture_qualified_calls;
    }

    fn observe_raw_expression(
        &mut self,
        expression: &SExpr,
        scope: &HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        let Some(values) = expression.as_list() else {
            return;
        };
        let head = values.first().and_then(SExpr::as_form_head);
        if let Some(head) = head {
            if is_binding_head(expression) {
                let mut isolated_scope = scope.clone();
                self.observe_binding_form(expression, &mut isolated_scope, locator);
                return;
            }
            if head == "try" {
                self.observe_try(expression, scope, locator);
                return;
            }
            if head == "export" {
                let selected = match values.get(1).and_then(SExpr::as_atom) {
                    Some("default") => values.get(2).map(|value| (2, value)),
                    _ => match values.get(1) {
                        Some(SExpr::String { .. }) => None,
                        Some(SExpr::List { values: items, .. })
                            if items.first().and_then(SExpr::as_atom) == Some("names") =>
                        {
                            None
                        }
                        value => value.map(|value| (1, value)),
                    },
                };
                if let Some((index, payload)) = selected {
                    self.observe_expr(
                        payload,
                        scope,
                        &locator.nested(FunctionPathStep::Child(index)),
                    );
                }
                return;
            }
            if head == "async" {
                if let Some(payload) = values.get(1) {
                    self.observe_expr(payload, scope, &locator.nested(FunctionPathStep::Child(1)));
                }
                return;
            }
            if matches!(
                head,
                "quote"
                    | "quasiquote"
                    | "macro"
                    | "import-macros"
                    | "import"
                    | "exports"
                    | "type"
                    | "kernel:import"
            ) {
                return;
            }
            if head == "object" {
                for (index, property) in values.iter().enumerate().skip(1) {
                    self.observe_object_property(
                        property,
                        scope,
                        &locator.nested(FunctionPathStep::Child(index)),
                    );
                }
                return;
            }
            if head == "switch" {
                if let Some(discriminant) = values.get(1) {
                    self.observe_expr(
                        discriminant,
                        scope,
                        &locator.nested(FunctionPathStep::Child(1)),
                    );
                }
                let mut switch_scope = scope.clone();
                for (clause_index, clause) in values.iter().enumerate().skip(2) {
                    let Some(items) = clause.as_list() else {
                        continue;
                    };
                    if items.is_empty() {
                        continue;
                    }
                    if items[0].as_atom() != Some("default") {
                        self.observe_expr(
                            &items[0],
                            &switch_scope,
                            &locator
                                .nested(FunctionPathStep::Child(clause_index))
                                .nested(FunctionPathStep::Child(0)),
                        );
                    }
                    self.observe_sequence(
                        items.iter().enumerate().skip(1).map(|(index, body)| {
                            (
                                body,
                                locator
                                    .nested(FunctionPathStep::Child(clause_index))
                                    .nested(FunctionPathStep::Child(index)),
                            )
                        }),
                        &mut switch_scope,
                    );
                }
                return;
            }
            match head {
                "for" | "kernel:for" => {
                    let mut loop_scope = scope.clone();
                    if let Some(init) = values.get(1) {
                        self.observe_sequence(
                            std::iter::once((init, locator.nested(FunctionPathStep::Child(1)))),
                            &mut loop_scope,
                        );
                    }
                    for index in 2..=3 {
                        if let Some(header) = values.get(index) {
                            self.observe_expr(
                                header,
                                &loop_scope,
                                &locator.nested(FunctionPathStep::Child(index)),
                            );
                        }
                    }
                    self.observe_sequence(
                        values.iter().enumerate().skip(4).map(|(index, child)| {
                            (child, locator.nested(FunctionPathStep::Child(index)))
                        }),
                        &mut loop_scope,
                    );
                    return;
                }
                "while" => {
                    if let Some(condition) = values.get(1) {
                        self.observe_expr(
                            condition,
                            scope,
                            &locator.nested(FunctionPathStep::Child(1)),
                        );
                    }
                    self.observe_sequence(
                        values.iter().enumerate().skip(2).map(|(index, child)| {
                            (child, locator.nested(FunctionPathStep::Child(index)))
                        }),
                        &mut scope.clone(),
                    );
                    return;
                }
                "do-while" => {
                    if let Some(condition) = values.get(1) {
                        self.observe_expr(
                            condition,
                            scope,
                            &locator.nested(FunctionPathStep::Child(1)),
                        );
                    }
                    self.observe_sequence(
                        values.iter().enumerate().skip(2).map(|(index, child)| {
                            (child, locator.nested(FunctionPathStep::Child(index)))
                        }),
                        &mut scope.clone(),
                    );
                    return;
                }
                _ => {}
            }
        }
        match resolver::scope_plan_with_shadowed(expression, &|name| {
            has_ordinary_binding(scope, name)
        }) {
            resolver::ScopePlan::SourceFunction(Some(regions)) => {
                self.observe_raw_function(expression, &regions, scope, locator);
                return;
            }
            resolver::ScopePlan::Class(Some(_)) if matches!(head, Some("class" | "class-expr")) => {
                if let Some(classified) = classifier::classify_nested_statement(expression)
                    && self.observe_classified(&classified, Some(expression), scope, locator)
                {
                    return;
                }
                return;
            }
            resolver::ScopePlan::Match { .. } if head == Some("match") => {
                self.observe_match(expression, scope, locator);
                return;
            }
            resolver::ScopePlan::Conditional => {
                for (index, child) in values.iter().enumerate().skip(1) {
                    self.observe_expr(
                        child,
                        scope,
                        &locator.nested(FunctionPathStep::Child(index)),
                    );
                }
                return;
            }
            resolver::ScopePlan::Body { names, body_start } => {
                for (index, child) in values
                    .iter()
                    .enumerate()
                    .skip(1)
                    .take(body_start.saturating_sub(1))
                {
                    if index == 1 && resolver::has_body_pattern(values) {
                        for slot in crate::lexical_regions::raw_pattern_paths(child) {
                            if let Some(value) = crate::lexical_regions::at_path(child, &slot.path)
                            {
                                self.observe_expr(
                                    value,
                                    scope,
                                    &locator.nested(FunctionPathStep::RawPath(
                                        [vec![index], slot.path.0].concat(),
                                    )),
                                );
                            }
                        }
                        continue;
                    }
                    self.observe_expr(
                        child,
                        scope,
                        &locator.nested(FunctionPathStep::Child(index)),
                    );
                }
                let mut body_scope = scope.clone();
                for name in names {
                    body_scope.insert(name, None);
                }
                self.observe_sequence(
                    values
                        .iter()
                        .enumerate()
                        .skip(body_start)
                        .map(|(index, child)| {
                            (child, locator.nested(FunctionPathStep::Child(index)))
                        }),
                    &mut body_scope,
                );
                return;
            }
            resolver::ScopePlan::GroupedBind { .. } => {
                let mut isolated_scope = scope.clone();
                self.observe_binding_form(expression, &mut isolated_scope, locator);
                return;
            }
            resolver::ScopePlan::ScopedLet { slots } => {
                let Some(items) = values.get(1).and_then(SExpr::as_list) else {
                    return;
                };
                let mut let_scope = scope.clone();
                for (pair, slot) in slots.iter().enumerate() {
                    let (Some(pattern), Some(value)) =
                        (items.get(slot.name_index), items.get(slot.value_index))
                    else {
                        continue;
                    };
                    if self.capture_qualified_calls
                        && let Some(annotation) = slot
                            .name_index
                            .checked_sub(1)
                            .and_then(|index| items.get(index))
                            .filter(|expr| expr.is_keyword())
                        && let Some(annotation_name) = annotation.as_keyword()
                        && BuiltinDtsType::parse(annotation_name).is_none()
                        && let Some(owner) =
                            lookup_owner(annotation_name, &let_scope, &self.forward_owners)
                        && let Some(occurrence) = annotation.annotation_occurrence_id()
                    {
                        self.annotation_owners.insert(occurrence, owner);
                    }
                    self.observe_scoped_binding_value_and_pattern(
                        pattern,
                        value,
                        &mut let_scope,
                        locator,
                        pair,
                        &[1, slot.name_index],
                    );
                }
                self.observe_sequence(
                    values.iter().enumerate().skip(2).map(|(index, child)| {
                        (child, locator.nested(FunctionPathStep::Child(index)))
                    }),
                    &mut let_scope,
                );
                return;
            }
            resolver::ScopePlan::Sequence if head == Some("block") => {
                let mut local_scope = scope.clone();
                self.observe_sequence(
                    values.iter().enumerate().skip(1).map(|(index, child)| {
                        (child, locator.nested(FunctionPathStep::Child(index)))
                    }),
                    &mut local_scope,
                );
                return;
            }
            resolver::ScopePlan::Sequence => {
                if let Some(head) = values.first() {
                    self.observe_kernel_value_children(values, head, scope, locator);
                }
                return;
            }
            resolver::ScopePlan::Call => {
                if let Some(head) = values.first() {
                    self.observe_qualified_call(
                        head,
                        &values[1..],
                        expression.span(),
                        scope,
                        locator,
                    );
                }
            }
            resolver::ScopePlan::SourceFunction(None) | resolver::ScopePlan::Class(None) => return,
            resolver::ScopePlan::Class(Some(_)) => return,
            resolver::ScopePlan::Match { .. } => return,
        }
        if let Some(SExpr::List { .. }) = values.first() {
            self.observe_expr(
                &values[0],
                scope,
                &locator.nested(FunctionPathStep::Child(0)),
            );
        }
        for (index, child) in values.iter().enumerate().skip(1) {
            self.observe_expr(
                child,
                scope,
                &locator.nested(FunctionPathStep::Child(index)),
            );
        }
    }

    fn observe_kernel_value_children(
        &mut self,
        values: &[SExpr],
        head: &SExpr,
        scope: &HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        for (argument_index, child) in values
            .iter()
            .enumerate()
            .skip(1)
            .map(|(i, child)| (i - 1, child))
        {
            match crate::semantic_roles::normalized_child_role(head, argument_index) {
                crate::semantic_roles::ChildRole::Value
                | crate::semantic_roles::ChildRole::Inherit => {
                    self.observe_expr(
                        child,
                        scope,
                        &locator.nested(FunctionPathStep::Child(argument_index + 1)),
                    );
                }
                crate::semantic_roles::ChildRole::Statement => {}
                crate::semantic_roles::ChildRole::StatementSequence
                | crate::semantic_roles::ChildRole::InheritedSequence => {
                    self.observe_sequence(
                        values.iter().enumerate().skip(argument_index + 1).map(
                            |(index, expression)| {
                                (expression, locator.nested(FunctionPathStep::Child(index)))
                            },
                        ),
                        &mut scope.clone(),
                    );
                    break;
                }
            }
        }
    }

    fn observe_object_property(
        &mut self,
        property: &SExpr,
        scope: &HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        use crate::semantic_roles::ObjectPropertyRole;
        let Some(items) = property.as_list() else {
            return;
        };
        match crate::semantic_roles::object_property_role(property) {
            ObjectPropertyRole::Shorthand => {}
            ObjectPropertyRole::Value => self.observe_expr(property, scope, locator),
            ObjectPropertyRole::Pair => {
                if let Some(value) = items.get(1) {
                    self.observe_expr(value, scope, &locator.nested(FunctionPathStep::Child(1)));
                }
            }
            ObjectPropertyRole::Dynamic => {
                if let Some(key) = items.first() {
                    self.observe_expr(key, scope, &locator.nested(FunctionPathStep::Child(0)));
                }
                if let Some(value) = items.get(1) {
                    self.observe_expr(value, scope, &locator.nested(FunctionPathStep::Child(1)));
                }
            }
            ObjectPropertyRole::Computed => {
                if let Some(key) = items
                    .first()
                    .and_then(SExpr::as_list)
                    .and_then(|marker| marker.get(1))
                {
                    self.observe_expr(key, scope, &locator.nested(FunctionPathStep::Child(0)));
                }
                if let Some(value) = items.get(1) {
                    self.observe_expr(value, scope, &locator.nested(FunctionPathStep::Child(1)));
                }
            }
        }
    }

    fn observe_try(
        &mut self,
        expression: &SExpr,
        scope: &HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        let Some(values) = expression.as_list() else {
            return;
        };
        let mut catch = None;
        let mut finally = None;
        let mut body = Vec::new();
        for (index, child) in values.iter().enumerate().skip(1) {
            let marker = child
                .as_list()
                .and_then(|items| items.first())
                .and_then(SExpr::as_atom);
            match marker {
                Some("catch") => catch = Some((index, child)),
                Some("finally") => finally = Some((index, child)),
                _ => body.push((index, child)),
            }
        }
        let mut body_scope = scope.clone();
        self.observe_sequence(
            body.into_iter()
                .map(|(index, child)| (child, locator.nested(FunctionPathStep::Child(index)))),
            &mut body_scope,
        );
        if let Some((index, clause)) = catch {
            let Some(items) = clause.as_list() else {
                return;
            };
            let mut catch_scope = scope.clone();
            if let Some(pattern) = items.get(1) {
                for occurrence in binding_occurrences(clause) {
                    if occurrence.kind.shadows_values() {
                        let site = occurrence.project();
                        catch_scope.insert(site.name, None);
                    }
                }
                for slot in crate::lexical_regions::raw_pattern_paths(pattern) {
                    if let Some(value) = crate::lexical_regions::at_path(pattern, &slot.path) {
                        self.observe_expr(
                            value,
                            scope,
                            &locator.nested(FunctionPathStep::RawPath(
                                [vec![index, 1], slot.path.0].concat(),
                            )),
                        );
                    }
                }
            }
            self.observe_sequence(
                items
                    .iter()
                    .enumerate()
                    .skip(2)
                    .map(|(child_index, child)| {
                        (
                            child,
                            locator
                                .nested(FunctionPathStep::Child(index))
                                .nested(FunctionPathStep::Child(child_index)),
                        )
                    }),
                &mut catch_scope,
            );
        }
        if let Some((index, clause)) = finally
            && let Some(items) = clause.as_list()
        {
            let mut finally_scope = scope.clone();
            self.observe_sequence(
                items
                    .iter()
                    .enumerate()
                    .skip(1)
                    .map(|(child_index, child)| {
                        (
                            child,
                            locator
                                .nested(FunctionPathStep::Child(index))
                                .nested(FunctionPathStep::Child(child_index)),
                        )
                    }),
                &mut finally_scope,
            );
        }
    }

    fn observe_raw_function(
        &mut self,
        raw: &SExpr,
        regions: &crate::lexical_regions::FunctionRegions,
        scope: &HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        let mut callable_scope = scope.clone();
        if let Some(path) = &regions.name_path
            && let Some(name) = crate::lexical_regions::at_path(raw, path).and_then(SExpr::as_atom)
        {
            callable_scope.insert(name.to_string(), None);
        }
        for clause in &regions.clauses {
            let mut clause_scope = callable_scope.clone();
            if let Some(params_path) = &clause.params_path
                && let Some(params) = crate::lexical_regions::at_path(raw, params_path)
            {
                for occurrence in kernel_param_names(params) {
                    if occurrence.kind.shadows_values() {
                        let site = occurrence.project();
                        clause_scope.insert(site.name, None);
                    }
                }
                for default in crate::lexical_regions::raw_binding_pattern_paths(raw, params_path) {
                    if let Some(value) = crate::lexical_regions::at_path(raw, &default) {
                        self.observe_expr(
                            value,
                            &clause_scope,
                            &locator.nested(FunctionPathStep::RawPath(default.0.clone())),
                        );
                    }
                }
            }
            self.observe_sequence(
                clause.body_paths.iter().filter_map(|path| {
                    crate::lexical_regions::at_path(raw, path).map(|body| {
                        (
                            body,
                            locator.nested(FunctionPathStep::RawPath(path.0.clone())),
                        )
                    })
                }),
                &mut clause_scope,
            );
        }
    }

    fn observe_classified(
        &mut self,
        form: &SurfaceForm,
        raw: Option<&SExpr>,
        scope: &HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) -> bool {
        match form {
            SurfaceForm::Func { .. }
            | SurfaceForm::GenericFunc { .. }
            | SurfaceForm::Genfunc { .. }
            | SurfaceForm::Fn { .. }
            | SurfaceForm::Genfn { .. }
            | SurfaceForm::Lambda { .. } => {
                self.observe_surface_function(form, scope, locator);
                true
            }
            SurfaceForm::Async { inner, .. } | SurfaceForm::Export { inner, .. } => {
                self.observe_surface_form_at(
                    inner,
                    scope,
                    &locator.nested(FunctionPathStep::Child(1)),
                );
                true
            }
            SurfaceForm::Match { .. } => {
                self.observe_surface_children(form, scope, locator);
                true
            }
            SurfaceForm::Do { .. }
            | SurfaceForm::FunctionCall { .. }
            | SurfaceForm::Cond { .. }
            | SurfaceForm::IfLet { .. }
            | SurfaceForm::WhenLet { .. }
            | SurfaceForm::Cell { .. }
            | SurfaceForm::Obj { .. }
            | SurfaceForm::And { .. }
            | SurfaceForm::Or { .. }
            | SurfaceForm::Not { .. }
            | SurfaceForm::Express { .. }
            | SurfaceForm::Conj { .. }
            | SurfaceForm::Assoc { .. }
            | SurfaceForm::Reset { .. }
            | SurfaceForm::Set { .. }
            | SurfaceForm::Swap { .. }
            | SurfaceForm::MultiSet { .. }
            | SurfaceForm::MultiSwap { .. }
            | SurfaceForm::Eq { .. }
            | SurfaceForm::NotEq { .. }
            | SurfaceForm::Dissoc { .. }
            | SurfaceForm::SetSymbol { .. }
            | SurfaceForm::ThreadFirst { .. }
            | SurfaceForm::ThreadLast { .. }
            | SurfaceForm::SomeThreadFirst { .. }
            | SurfaceForm::SomeThreadLast { .. }
            | SurfaceForm::KernelPassthrough { .. } => {
                self.observe_surface_children(form, scope, locator);
                true
            }
            SurfaceForm::Class {
                name,
                superclass,
                members,
                ..
            } => {
                self.observe_class_members(Some(name), superclass, members, raw, scope, locator);
                true
            }
            SurfaceForm::ClassExpr {
                superclass,
                members,
                ..
            } => {
                self.observe_class_members(None, superclass, members, raw, scope, locator);
                true
            }
            _ => false,
        }
    }

    fn observe_surface_form_at(
        &mut self,
        form: &SurfaceForm,
        scope: &HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        if matches!(
            form,
            SurfaceForm::Func { .. }
                | SurfaceForm::GenericFunc { .. }
                | SurfaceForm::Genfunc { .. }
                | SurfaceForm::Fn { .. }
                | SurfaceForm::Genfn { .. }
                | SurfaceForm::Lambda { .. }
        ) {
            self.observe_surface_function(form, scope, locator);
        } else {
            self.observe_surface_children(form, scope, locator);
        }
    }

    fn observe_class_members(
        &mut self,
        name: Option<&SExpr>,
        superclass: &SExpr,
        members: &[crate::ast::surface::ClassMemberForm],
        raw: Option<&SExpr>,
        scope: &HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        let mut class_scope = scope.clone();
        if let Some(class_name) = name.and_then(SExpr::as_atom) {
            class_scope.insert(class_name.to_string(), None);
        }
        let regions = raw.and_then(crate::lexical_regions::class_regions);
        if let Some(path) = regions
            .as_ref()
            .and_then(|layout| layout.base_paths.first())
            && let Some(base) = raw.and_then(|form| crate::lexical_regions::at_path(form, path))
        {
            self.observe_expr(
                base,
                &class_scope,
                &locator.nested(FunctionPathStep::RawPath(path.0.clone())),
            );
        } else if let Some(base) = superclass.as_list().and_then(|items| items.first()) {
            self.observe_expr(
                base,
                &class_scope,
                &locator.nested(FunctionPathStep::Child(2)),
            );
        } else {
            self.observe_expr(
                superclass,
                &class_scope,
                &locator.nested(FunctionPathStep::Child(2)),
            );
        }
        for (member_index, member) in members.iter().enumerate() {
            let member_locator = locator.nested(FunctionPathStep::ClassMember {
                member: member_index,
            });
            let region = regions
                .as_ref()
                .and_then(|layout| layout.members.get(member_index))
                .and_then(class_member_leaf_region);
            match member {
                crate::ast::surface::ClassMemberForm::Field { init, .. } => {
                    if let Some(path) = region.and_then(|member| member.init_paths.first())
                        && let Some(init) =
                            raw.and_then(|form| crate::lexical_regions::at_path(form, path))
                    {
                        self.observe_expr(
                            init,
                            &class_scope,
                            &member_locator.nested(FunctionPathStep::RawPath(path.0.clone())),
                        );
                    } else if let Some(init) = init {
                        self.observe_expr(
                            init,
                            &class_scope,
                            &member_locator.nested(FunctionPathStep::Child(2)),
                        );
                    }
                }
                crate::ast::surface::ClassMemberForm::Method { prefix, body, .. } => {
                    let mut method_scope = class_scope.clone();
                    let params = region
                        .and_then(|member| member.params_path.as_ref())
                        .and_then(|path| {
                            raw.and_then(|form| crate::lexical_regions::at_path(form, path))
                        })
                        .or_else(|| prefix.last());
                    if let Some(params) = params {
                        let occurrences = kernel_param_names(params);
                        for occurrence in &occurrences {
                            if occurrence.kind.shadows_values() {
                                let site = occurrence.project();
                                method_scope.insert(site.name, None);
                            }
                        }
                        if let Some(region) = region {
                            for path in &region.pattern_paths {
                                if let Some(value) =
                                    raw.and_then(|form| crate::lexical_regions::at_path(form, path))
                                {
                                    self.observe_expr(
                                        value,
                                        &method_scope,
                                        &member_locator
                                            .nested(FunctionPathStep::RawPath(path.0.clone())),
                                    );
                                }
                            }
                        } else {
                            for (role, nested, value) in
                                crate::lexical_regions::binding_expression_values(params)
                            {
                                self.observe_expr(
                                    value,
                                    &method_scope,
                                    &member_locator.nested(match role {
                                        crate::lexical_regions::PatternRole::Default => {
                                            FunctionPathStep::ParameterDefault {
                                                clause: 0,
                                                parameter: nested.first().copied().unwrap_or(0),
                                                nested: nested.into_iter().skip(1).collect(),
                                            }
                                        }
                                        crate::lexical_regions::PatternRole::ComputedKey => {
                                            FunctionPathStep::ParameterComputedKey {
                                                clause: 0,
                                                parameter: nested.first().copied().unwrap_or(0),
                                                nested: nested.into_iter().skip(1).collect(),
                                            }
                                        }
                                    }),
                                );
                            }
                        }
                    }
                    if let Some(region) = region {
                        self.observe_sequence(
                            region.body_paths.iter().filter_map(|path| {
                                raw.and_then(|form| crate::lexical_regions::at_path(form, path))
                                    .map(|expression| {
                                        (
                                            expression,
                                            member_locator
                                                .nested(FunctionPathStep::RawPath(path.0.clone())),
                                        )
                                    })
                            }),
                            &mut method_scope,
                        );
                    } else {
                        self.observe_sequence(
                            body.iter().enumerate().map(|(index, expression)| {
                                (
                                    expression,
                                    member_locator.nested(FunctionPathStep::Body {
                                        clause: 0,
                                        expression: index,
                                    }),
                                )
                            }),
                            &mut method_scope,
                        );
                    }
                }
                // Raw members are retained by the native writer, but that
                // retention does not itself make their contents executable.
                // Only classified fields and methods above own expression slots.
                crate::ast::surface::ClassMemberForm::Raw(_) => {}
            }
        }
    }

    fn observe_surface_function(
        &mut self,
        function: &SurfaceForm,
        scope: &HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        let mut header_scope = scope.clone();
        if let Some(name) = function_name(function) {
            header_scope.insert(name.to_string(), None);
        }
        self.capture_header(locator, function, &header_scope);
        match function {
            SurfaceForm::Func { clauses, .. } | SurfaceForm::GenericFunc { clauses, .. } => {
                for (clause_index, clause) in clauses.iter().enumerate() {
                    self.observe_classified_clause(
                        ClassifiedClause {
                            args: &clause.args,
                            pre: clause.pre.as_ref(),
                            body: &clause.body,
                            post: clause.post.as_ref(),
                        },
                        clause_index,
                        &header_scope,
                        locator,
                    );
                }
            }
            SurfaceForm::Genfunc { clauses, .. } => {
                for (clause_index, clause) in clauses.iter().enumerate() {
                    self.observe_classified_clause(
                        ClassifiedClause {
                            args: &clause.args,
                            pre: clause.pre.as_ref(),
                            body: &clause.body,
                            post: None,
                        },
                        clause_index,
                        &header_scope,
                        locator,
                    );
                }
            }
            SurfaceForm::Fn { params, body, .. }
            | SurfaceForm::Lambda { params, body, .. }
            | SurfaceForm::Genfn { params, body, .. } => {
                self.observe_classified_clause(
                    ClassifiedClause {
                        args: params,
                        pre: None,
                        body,
                        post: None,
                    },
                    0,
                    &header_scope,
                    locator,
                );
            }
            _ => {}
        }
    }

    fn observe_match(
        &mut self,
        raw: &SExpr,
        scope: &HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        if let Some(SurfaceForm::Match { clauses, .. }) = classifier::classify_nested_statement(raw)
        {
            let target = raw.as_list().and_then(|values| values.get(1));
            if let Some(target) = target {
                self.associate_qualified_pattern_producer(
                    target,
                    &clauses
                        .iter()
                        .map(|clause| clause.pattern.clone())
                        .collect::<Vec<_>>(),
                    scope,
                );
            }
            for clause in &clauses {
                self.observe_qualified_pattern(&clause.pattern, scope, Some(locator), None);
            }
        }
        let Some(values) = raw.as_list() else {
            return;
        };
        if let Some(subject) = values.get(1) {
            self.observe_expr(
                subject,
                scope,
                &locator.nested(FunctionPathStep::MatchSubject),
            );
        }
        for (clause_index, clause) in crate::classifier::forms::match_clause_scopes(raw)
            .into_iter()
            .enumerate()
        {
            let Some(clause) = clause else {
                continue;
            };
            let mut clause_scope = scope.clone();
            for occurrence in &clause.occurrences {
                if occurrence.kind.shadows_values() {
                    let site = occurrence.project();
                    clause_scope.insert(site.name, None);
                }
            }
            if let Some((_, guard)) = clause.guard {
                self.observe_expr(
                    guard,
                    &clause_scope,
                    &locator.nested(FunctionPathStep::MatchGuard {
                        clause: clause_index,
                    }),
                );
            }
            self.observe_sequence(
                clause
                    .body
                    .iter()
                    .enumerate()
                    .map(|(expression_index, expression)| {
                        (
                            expression,
                            locator.nested(FunctionPathStep::MatchBody {
                                clause: clause_index,
                                expression: expression_index,
                            }),
                        )
                    }),
                &mut clause_scope,
            );
        }
    }

    pub(super) fn finish(self) -> OwnerFacts {
        OwnerFacts {
            root_bindings: self.root_bindings,
            fields: self.fields,
            module_bindings: self.module_bindings,
            module_binding_types: self.module_binding_types,
            annotation_owners: self.annotation_owners,
            function_headers: self.function_headers,
            qualified_patterns: self.resolved_pattern_cases,
            qualified_emission_cases: self.qualified_emission_cases,
        }
    }
}

impl OwnerFacts {
    pub(super) fn emission_cases(&self) -> impl Iterator<Item = (QualifiedCallId, &CaseRef)> {
        self.qualified_emission_cases
            .iter()
            .map(|(id, case)| (*id, case))
    }
    pub(super) fn root_binding(&self, name: &str) -> Option<(usize, Span, Option<&OwnerRef>)> {
        let fact = self.root_bindings.get(name)?;
        Some((fact.source_ordinal, fact.span, fact.alias_owner.as_ref()))
    }

    pub(super) fn annotation_owner(&self, occurrence: AnnotationOccurrenceId) -> Option<&OwnerRef> {
        self.annotation_owners.get(&occurrence)
    }

    pub(super) fn annotation_owners(
        &self,
    ) -> impl Iterator<Item = (AnnotationOccurrenceId, &OwnerRef)> {
        self.annotation_owners
            .iter()
            .map(|(occurrence, owner)| (*occurrence, owner))
    }

    pub(super) fn qualified_pattern_cases(&self) -> impl Iterator<Item = (u64, &CaseRef)> {
        self.qualified_patterns.iter().map(|(id, case)| (*id, case))
    }

    pub(super) fn module_binding_owner(&self, locator: ModuleBindingLocator) -> Option<&OwnerRef> {
        self.module_bindings.get(&locator)
    }

    pub(super) fn module_binding_type_owner(
        &self,
        locator: ModuleBindingLocator,
        name: &str,
    ) -> Option<&OwnerRef> {
        self.module_binding_types.get(&locator)?.get(name)
    }

    pub(super) fn field_owner(&self, locator: FieldLocator) -> Option<&OwnerRef> {
        self.fields.get(&locator)
    }

    pub(super) fn function_owner(
        &self,
        locator: &FunctionLocator,
        annotation: &str,
    ) -> Option<&OwnerRef> {
        self.function_headers.get(locator)?.get(annotation)
    }
}

impl FunctionLocator {
    pub(super) fn root(source_ordinal: usize) -> Self {
        Self {
            source_ordinal,
            path: Vec::new(),
        }
    }

    fn nested(&self, step: FunctionPathStep) -> Self {
        let mut path = self.path.clone();
        path.push(step);
        Self {
            source_ordinal: self.source_ordinal,
            path,
        }
    }

    fn parent(&self) -> Option<Self> {
        let mut parent = self.clone();
        parent.path.pop()?;
        Some(parent)
    }
}

fn is_spread_argument(argument: &SExpr) -> bool {
    argument
        .as_list()
        .and_then(|values| values.first())
        .and_then(SExpr::as_form_head)
        .is_some_and(|head| matches!(head, "spread" | "kernel:spread"))
}

fn is_marked_kernel_escape(expression: &SExpr) -> bool {
    expression
        .as_list()
        .and_then(|values| values.first())
        .is_some_and(SExpr::is_kernel_escape)
}

fn qualified_call_diagnostic(message: String, span: Span) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        message,
        span,
        suggestion: None,
    }
}

fn class_member_leaf_region(
    mut region: &crate::lexical_regions::ClassMemberRegions,
) -> Option<&crate::lexical_regions::ClassMemberRegions> {
    while region.grammar == crate::lexical_regions::ClassMemberGrammar::Wrapper {
        region = region.inner.as_deref()?;
    }
    Some(region)
}

fn introduce_classified_pattern(
    pattern: &crate::ast::surface::Pattern,
    scope: &mut HashMap<String, Option<OwnerRef>>,
) {
    use crate::ast::surface::Pattern;
    match pattern {
        Pattern::Binding { name, .. } if name != "_" => {
            scope.insert(name.clone(), None);
        }
        Pattern::Constructor { bindings, .. } | Pattern::QualifiedConstructor { bindings, .. } => {
            for binding in bindings {
                introduce_classified_pattern(binding, scope);
            }
        }
        Pattern::Obj { pairs, .. } => {
            for (_, value) in pairs {
                introduce_classified_pattern(value, scope);
            }
        }
        Pattern::Wildcard(_) | Pattern::Literal(_) | Pattern::Binding { .. } => {}
    }
}

fn function_payload(form: &SurfaceForm) -> Option<&SurfaceForm> {
    match form {
        SurfaceForm::Export { inner, .. } => function_payload(inner),
        SurfaceForm::Func { .. }
        | SurfaceForm::GenericFunc { .. }
        | SurfaceForm::Genfunc { .. }
        | SurfaceForm::Fn { .. }
        | SurfaceForm::Genfn { .. }
        | SurfaceForm::Lambda { .. } => Some(form),
        _ => None,
    }
}

fn function_name(function: &SurfaceForm) -> Option<&str> {
    match function {
        SurfaceForm::Func { name, .. }
        | SurfaceForm::GenericFunc { name, .. }
        | SurfaceForm::Genfunc { name, .. } => Some(name),
        _ => None,
    }
}

fn collect_header_annotations<'a>(
    function: &'a SurfaceForm,
    annotations: &mut Vec<&'a TypeAnnotation>,
) {
    match function {
        SurfaceForm::Func { clauses, .. } | SurfaceForm::GenericFunc { clauses, .. } => {
            for clause in clauses {
                collect_clause_annotations(
                    &clause.args,
                    clause.returns.as_ref(),
                    None,
                    annotations,
                );
            }
        }
        SurfaceForm::Genfunc { clauses, .. } => {
            for clause in clauses {
                collect_clause_annotations(
                    &clause.args,
                    clause.returns.as_ref(),
                    clause.yields.as_ref(),
                    annotations,
                );
            }
        }
        SurfaceForm::Fn { params, .. } | SurfaceForm::Lambda { params, .. } => {
            collect_param_annotations(params, annotations);
        }
        SurfaceForm::Genfn { params, yields, .. } => {
            collect_param_annotations(params, annotations);
            annotations.extend(yields.as_ref());
        }
        SurfaceForm::Export { inner, .. } => {
            collect_header_annotations(inner, annotations);
        }
        _ => {}
    }
}

fn collect_clause_annotations<'a>(
    args: &'a [ParamShape],
    returns: Option<&'a TypeAnnotation>,
    yields: Option<&'a TypeAnnotation>,
    annotations: &mut Vec<&'a TypeAnnotation>,
) {
    collect_param_annotations(args, annotations);
    annotations.extend(returns);
    annotations.extend(yields);
}

fn collect_param_annotations<'a>(
    args: &'a [ParamShape],
    annotations: &mut Vec<&'a TypeAnnotation>,
) {
    for shape in args {
        annotations.extend(
            shape
                .typed_params()
                .into_iter()
                .map(|parameter| &parameter.type_ann),
        );
        collect_destructured_alias_annotations(shape, annotations);
    }
}

fn collect_destructured_alias_annotations<'a>(
    shape: &'a ParamShape,
    annotations: &mut Vec<&'a TypeAnnotation>,
) {
    match shape {
        ParamShape::Simple(_) => {}
        ParamShape::DestructuredObject { fields, .. } => {
            for field in fields {
                if let DestructuredField::Nested {
                    type_ann, pattern, ..
                } = field
                {
                    annotations.push(type_ann);
                    collect_destructured_alias_annotations(pattern, annotations);
                }
            }
        }
        ParamShape::DestructuredArray { elements, .. } => {
            for element in elements {
                match element {
                    ArrayParamElement::Nested { pattern, .. } => {
                        collect_destructured_alias_annotations(pattern, annotations);
                    }
                    ArrayParamElement::NestedWithAlias {
                        type_ann, pattern, ..
                    } => {
                        annotations.push(type_ann);
                        collect_destructured_alias_annotations(pattern, annotations);
                    }
                    _ => {}
                }
            }
        }
    }
}

fn introduce_shape_bindings(shape: &ParamShape, visible: &mut HashMap<String, Option<OwnerRef>>) {
    for parameter in shape.typed_params() {
        if parameter.name != "_" {
            visible.insert(parameter.name.clone(), None);
        }
    }
}

fn is_binding_head(expression: &SExpr) -> bool {
    expression
        .as_list()
        .and_then(|values| values.first())
        .and_then(SExpr::as_form_head)
        == Some("bind")
}

fn lookup_owner(
    name: &str,
    visible: &HashMap<String, Option<OwnerRef>>,
    forward_owners: &HashMap<String, OwnerRef>,
) -> Option<OwnerRef> {
    match visible.get(name) {
        Some(owner) => owner.clone(),
        None => forward_owners.get(name).cloned(),
    }
}

fn capture_type_reference_owners(
    reference: &TypeReference,
    visible: &HashMap<String, Option<OwnerRef>>,
    forward: &HashMap<String, OwnerRef>,
    captured: &mut HashMap<String, OwnerRef>,
) {
    if BuiltinDtsType::parse(&reference.name).is_none()
        && let Some(owner) = lookup_owner(&reference.name, visible, forward)
    {
        captured.insert(reference.name.clone(), owner);
    }
    for argument in &reference.arguments {
        capture_type_reference_owners(argument, visible, forward, captured);
    }
}

fn collect_visible_bindings(
    form: &SurfaceForm,
    source_ordinal: usize,
    aliases_allowed: bool,
    forward_owners: &HashMap<String, OwnerRef>,
    visible: &mut HashMap<String, Option<OwnerRef>>,
    root_bindings: &mut HashMap<String, RootBindingFact>,
) {
    match form {
        SurfaceForm::Bind { name, value, .. } => {
            let owner = aliases_allowed
                .then(|| alias_owner(name, value, visible, forward_owners))
                .flatten();
            record_root_pattern(name, owner.clone(), source_ordinal, root_bindings);
            introduce_pattern(name, owner, visible);
        }
        SurfaceForm::BindGroup { bindings, .. } => {
            for binding in bindings {
                let owner = aliases_allowed
                    .then(|| alias_owner(&binding.name, &binding.value, visible, forward_owners))
                    .flatten();
                record_root_pattern(&binding.name, owner.clone(), source_ordinal, root_bindings);
                introduce_pattern(&binding.name, owner, visible);
            }
        }
        SurfaceForm::Func {
            name, name_span, ..
        }
        | SurfaceForm::GenericFunc {
            name, name_span, ..
        }
        | SurfaceForm::Genfunc {
            name, name_span, ..
        } => {
            root_bindings.insert(
                name.clone(),
                RootBindingFact {
                    span: *name_span,
                    source_ordinal,
                    alias_owner: None,
                },
            );
            visible.insert(name.clone(), None);
        }
        SurfaceForm::Class { name, .. } => {
            if let Some(source_name) = name.as_atom() {
                root_bindings.insert(
                    source_name.to_owned(),
                    RootBindingFact {
                        span: name.span(),
                        source_ordinal,
                        alias_owner: None,
                    },
                );
                visible.insert(source_name.to_string(), None);
            }
        }
        SurfaceForm::Async { inner, .. } => {
            collect_visible_bindings(
                inner,
                source_ordinal,
                false,
                forward_owners,
                visible,
                root_bindings,
            );
        }
        SurfaceForm::Export { inner, .. } => {
            let inline_bind = matches!(
                inner.as_ref(),
                SurfaceForm::Bind { .. } | SurfaceForm::BindGroup { .. }
            );
            collect_visible_bindings(
                inner,
                source_ordinal,
                aliases_allowed && inline_bind,
                forward_owners,
                visible,
                root_bindings,
            );
        }
        SurfaceForm::KernelPassthrough { raw, .. } => {
            let sites = if raw
                .as_list()
                .and_then(|values| values.first())
                .and_then(SExpr::as_form_head)
                == Some("let")
            {
                crate::binding::kernel_declaration_sites(raw)
            } else {
                resolver::enclosing_declaration_sites_if(raw, &|name| {
                    has_ordinary_binding(visible, name)
                })
            };
            for site in sites {
                root_bindings.insert(
                    site.name.clone(),
                    RootBindingFact {
                        span: site.span,
                        source_ordinal,
                        alias_owner: None,
                    },
                );
                visible.insert(site.name, None);
            }
        }
        _ => {}
    }
}

fn record_root_pattern(
    pattern: &SExpr,
    alias_owner: Option<OwnerRef>,
    source_ordinal: usize,
    root_bindings: &mut HashMap<String, RootBindingFact>,
) {
    let alias_owner = pattern.as_atom().and(alias_owner);
    for site in binding_names_in_pattern(pattern, BindingKind::Bind) {
        root_bindings.insert(
            site.name,
            RootBindingFact {
                span: site.span,
                source_ordinal,
                alias_owner: alias_owner.clone(),
            },
        );
    }
}

fn alias_owner(
    pattern: &SExpr,
    value: &SExpr,
    visible: &HashMap<String, Option<OwnerRef>>,
    forward_owners: &HashMap<String, OwnerRef>,
) -> Option<OwnerRef> {
    let name = pattern.as_atom()?;
    if name == "_" {
        return None;
    }
    let initializer = plain_identifier(value.as_atom()?)?;
    lookup_owner(initializer, visible, forward_owners)
}

fn has_ordinary_binding(scope: &HashMap<String, Option<OwnerRef>>, name: &str) -> bool {
    scope.get(name).is_some_and(Option::is_none)
}

fn plain_identifier(name: &str) -> Option<&str> {
    (!name.is_empty() && !name.contains([':', '.', '[', ']'])).then_some(name)
}

fn introduce_pattern(
    pattern: &SExpr,
    owner: Option<OwnerRef>,
    visible: &mut HashMap<String, Option<OwnerRef>>,
) {
    let sites = binding_names_in_pattern(pattern, BindingKind::Bind);
    if sites.len() == 1 && pattern.as_atom().is_some() {
        visible.insert(sites[0].name.clone(), owner);
    } else {
        for site in sites {
            visible.insert(site.name, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::analyze;

    fn analyzed(source: &str) -> crate::analysis::AnalyzedUnit {
        let parsed = crate::reader::read(source).expect("fixture parses");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify(&resolved).expect("fixture classifies");
        analyze(forms).expect("fixture analyzes")
    }

    fn owner_at(unit: &crate::analysis::AnalyzedUnit, ordinal: usize) -> OwnerRef {
        unit.local_types
            .owner_at(ordinal)
            .expect("declared owner is registered")
    }

    #[test]
    fn module_binding_annotations_capture_only_scalar_visible_owners() {
        let unit = analyzed(
            "(type Packet :constructors ((Packed :number size)))\n\
             (bind Alias Packet)\n\
             (bind first 1 :Alias grouped (Packed 42))\n\
             (bind :number builtin 7)\n\
             (export (bind :Alias inline (Packed 43)))\n\
             (bind Alias 0)\n\
             (bind :Alias after-shadow (Packed 44))\n\
             (bind :Packet Packet (Packed 45))\n\
             (bind :Packet after-owner-shadow (Packed 46))\n\
             (bind :packet raw-spelling-miss (Packed 47))\n\
             (bind :Later forward (LaterCase))\n\
             (bind :Later _ (make-object))\n\
             (type Later :constructors ((LaterCase)))",
        );

        assert_eq!(unit.captured_module_binding_type_name(2, 1), Some("Packet"));
        assert_eq!(unit.captured_module_binding_type_name(3, 0), None);
        assert_eq!(unit.captured_module_binding_type_name(4, 0), Some("Packet"));
        assert_eq!(unit.captured_module_binding_type_name(6, 0), None);
        assert_eq!(unit.captured_module_binding_type_name(7, 0), Some("Packet"));
        assert_eq!(unit.captured_module_binding_type_name(8, 0), None);
        assert_eq!(unit.captured_module_binding_type_name(9, 0), None);
        assert_eq!(unit.captured_module_binding_type_name(10, 0), Some("Later"));
        assert_eq!(unit.captured_module_binding_type_name(11, 0), None);
    }

    fn first_typed_annotation(raw: &SExpr) -> String {
        match classifier::classify_nested_statement(raw)
            .expect("real raw source function reclassifies")
        {
            SurfaceForm::Fn { params, .. }
            | SurfaceForm::Lambda { params, .. }
            | SurfaceForm::Genfn { params, .. } => {
                params[0].typed_params()[0].type_ann.name.clone()
            }
            SurfaceForm::Func { clauses, .. } => {
                clauses[0].args[0].typed_params()[0].type_ann.name.clone()
            }
            SurfaceForm::Genfunc { clauses, .. } => {
                clauses[0].args[0].typed_params()[0].type_ann.name.clone()
            }
            other => panic!("expected a typed source callable, got {other:?}"),
        }
    }

    #[test]
    fn scalar_alias_captures_the_same_unit_owner_used_by_dts() {
        let unit = analyzed(
            "(type Label :constructors (Missing))\n(bind Alias Label)\n(export (type Envelope :constructors ((Wrapped :Alias item) (Builtin :string text))))",
        );
        let locator = FieldLocator {
            source_ordinal: 2,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(
            unit.lexical_owners.field_owner(locator),
            Some(&owner_at(&unit, 0))
        );
        let declarations = crate::emitter::dts::emit_dts_module(&unit, "fixture.lykn").0;
        assert!(declarations.contains("item: Label"), "{declarations}");
        assert!(
            declarations.contains("Wrapped(item: Label)"),
            "{declarations}"
        );
        assert!(declarations.contains("text: string"), "{declarations}");
        assert!(
            declarations.contains("Builtin(text: string)"),
            "{declarations}"
        );
    }

    #[test]
    fn grouped_alias_can_capture_a_forward_owner_without_normalizing_spelling() {
        let unit = analyzed(
            "(bind direct Label chain direct)\n(export (type Envelope :constructors ((Wrapped :chain item) (Raw :Chain other))))\n(export (type Label :constructors ((Missing))))",
        );
        let chain = FieldLocator {
            source_ordinal: 1,
            constructor_index: 0,
            field_index: 0,
        };
        let case_mismatch = FieldLocator {
            source_ordinal: 1,
            constructor_index: 1,
            field_index: 0,
        };
        assert_eq!(
            unit.lexical_owners.field_owner(chain),
            Some(&owner_at(&unit, 2))
        );
        assert_eq!(unit.lexical_owners.field_owner(case_mismatch), None);
        let declarations = crate::emitter::dts::emit_dts_module(&unit, "fixture.lykn").0;
        assert!(declarations.contains("item: Label"), "{declarations}");
        assert!(declarations.contains("other: Chain"), "{declarations}");
    }

    #[test]
    fn ordinary_shadow_and_non_plain_initializers_keep_raw_field_names() {
        let unit = analyzed(
            "(bind alias Label)\n(export (type Early :constructors ((Before :alias item))))\n(bind alias (obj :value 5))\n(export (type Late :constructors ((After :alias item))))\n(type Label :constructors (Missing))\n(bind member Label:Missing index Label[0] dynamic (get Label \"Missing\"))\n(export (type Other :constructors ((Member :member a) (Index :index b) (Computed :dynamic c))))",
        );
        let early = FieldLocator {
            source_ordinal: 1,
            constructor_index: 0,
            field_index: 0,
        };
        let late = FieldLocator {
            source_ordinal: 3,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(
            unit.lexical_owners.field_owner(early),
            Some(&owner_at(&unit, 4))
        );
        assert_eq!(unit.lexical_owners.field_owner(late), None);
        for constructor_index in 0..3 {
            let locator = FieldLocator {
                source_ordinal: 6,
                constructor_index,
                field_index: 0,
            };
            assert_eq!(unit.lexical_owners.field_owner(locator), None);
        }
        let declarations = crate::emitter::dts::emit_dts_module(&unit, "fixture.lykn").0;
        assert!(declarations.contains("item: Label"), "{declarations}");
        assert!(declarations.contains("item: alias"), "{declarations}");
        assert!(declarations.contains("a: member"), "{declarations}");
        assert!(declarations.contains("b: index"), "{declarations}");
        assert!(declarations.contains("c: dynamic"), "{declarations}");
    }

    #[test]
    fn inline_export_aliases_capture_but_import_and_late_aliases_are_barriers() {
        let inline = analyzed(
            "(type Label :constructors (Missing))\n(export (bind Alias Label))\n(export (type Envelope :constructors ((Wrapped :Alias item))))",
        );
        let inline_field = FieldLocator {
            source_ordinal: 2,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(
            inline.lexical_owners.field_owner(inline_field),
            Some(&owner_at(&inline, 0))
        );

        let imported = analyzed(
            "(import \"./other.js\" (Label))\n(bind Alias Label)\n(export (type Envelope :constructors ((Wrapped :Alias item))))\n(type Label :constructors (Missing))",
        );
        let imported_field = FieldLocator {
            source_ordinal: 2,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(imported.lexical_owners.field_owner(imported_field), None);

        let raw = analyzed(
            "(const Alias Label)\n(export (type Envelope :constructors ((Wrapped :Alias item))))\n(type Label :constructors (Missing))",
        );
        let raw_field = FieldLocator {
            source_ordinal: 1,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(raw.lexical_owners.field_owner(raw_field), None);

        let ordinary = analyzed(
            "(bind Label (obj :value 5))\n(bind Alias Label)\n(export (type Envelope :constructors ((Wrapped :Alias item))))\n(type Label :constructors (Missing))",
        );
        let ordinary_field = FieldLocator {
            source_ordinal: 2,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(ordinary.lexical_owners.field_owner(ordinary_field), None);

        let late_alias = analyzed(
            "(bind Alias Later)\n(export (type Envelope :constructors ((Wrapped :Alias item))))\n(bind Later Label)\n(type Label :constructors (Missing))",
        );
        let late_field = FieldLocator {
            source_ordinal: 1,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(late_alias.lexical_owners.field_owner(late_field), None);
    }

    #[test]
    fn expanded_macro_bind_is_observed_as_a_direct_alias() {
        let source = "(macro make-alias (name target) `(bind ,name ,target))\n(type Label :constructors (Missing))\n(make-alias alias Label)\n(export (type Envelope :constructors ((Wrapped :alias item))))";
        let parsed = crate::reader::read(source).expect("macro fixture parses");
        let expanded = crate::expander::expand(parsed, None, None).expect("macro expands");
        assert_eq!(expanded.len(), 3);
        assert_eq!(
            expanded[1]
                .as_list()
                .and_then(|values| values.first())
                .and_then(SExpr::as_atom),
            Some("bind"),
            "macro output must be the direct source bind form"
        );
        let resolved = crate::resolver::resolve(&expanded);
        let forms = crate::classifier::classify(&resolved).expect("expanded source classifies");
        let unit = analyze(forms).expect("expanded source analyzes");
        let field = FieldLocator {
            source_ordinal: 2,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(
            unit.lexical_owners.field_owner(field),
            Some(&owner_at(&unit, 0))
        );
        let declarations = crate::emitter::dts::emit_dts_module(&unit, "macro.lykn").0;
        assert!(declarations.contains("item: Label"), "{declarations}");
        assert!(
            declarations.contains("Wrapped(item: Label)"),
            "{declarations}"
        );
    }

    #[test]
    fn function_headers_capture_exact_owner_names_in_module_dts() {
        let unit = analyzed(
            r#"
            (type Packet :constructors ((PacketCase :string value)))
            (type Other :constructors ((OtherCase :number value)))
            (bind PacketAlias Packet)
            (bind OtherAlias Other)
            (console:log PacketAlias OtherAlias)
            (exports named)
            (func named
              (:args (:PacketAlias first) :returns :PacketAlias :body first)
              (:args (:OtherAlias next) :returns :OtherAlias :body next))
            (export (func with-default :args ((default :PacketAlias second undefined)) :returns :PacketAlias :body second))
            (export (func inline :args ((object :PacketAlias field)) :returns :PacketAlias :body field))
            (export (func rest-value :args ((rest :PacketAlias values)) :returns :PacketAlias :body values))
            (export (func unresolved :args (:RawPacket value) :returns :RawPacket :body value))
            "#,
        );
        let (declarations, warnings) = crate::emitter::dts::emit_dts_module(&unit, "fixture.lykn");
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(declarations.matches("export function named(").count(), 2);
        assert!(declarations.contains("first: Packet"), "{declarations}");
        assert!(declarations.contains("second?: Packet"), "{declarations}");
        assert!(declarations.contains("): Packet;"), "{declarations}");
        assert!(declarations.contains("field: Packet"), "{declarations}");
        assert!(
            declarations.contains("...values: Packet[]"),
            "{declarations}"
        );
        assert!(declarations.contains("value: RawPacket"), "{declarations}");

        let standalone = crate::emitter::dts::emit_func_dts(
            "standalone",
            match unit.forms().get(6) {
                Some(SurfaceForm::Func { clauses, .. }) => clauses,
                other => panic!("expected named overload, got {other:?}"),
            },
            true,
            unit.type_registry(),
            "fixture.lykn",
            &mut Vec::new(),
        );
        assert!(standalone.contains("first: PacketAlias"), "{standalone}");
    }

    #[test]
    fn header_scope_includes_recursion_but_precedes_parameter_bindings() {
        let unit = analyzed(
            "(type Packet :constructors ((PacketCase :string value)))\n\
             (bind Alias Packet)\n\
             (func outer :args () :body\n\
             (func header :args (:Alias Alias) :returns :Alias :body\n\
               (func body-shadow :args (:Alias value) :returns :Alias :body value))\n\
               (func Alias :args (:Alias value) :returns :Alias :body value))",
        );
        let owner = owner_at(&unit, 0);
        let outer = FunctionLocator::root(2);
        let header = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 0,
        });
        let recursive = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 1,
        });
        let body_shadow = header.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 0,
        });
        assert_eq!(
            unit.lexical_owners.function_owner(&header, "Alias"),
            Some(&owner)
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&recursive, "Alias"),
            None
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&body_shadow, "Alias"),
            None
        );

        let outer_form = match &unit.forms()[2] {
            SurfaceForm::Func { clauses, .. } => &clauses[0],
            other => panic!("expected outer function, got {other:?}"),
        };
        assert!(matches!(
            classifier::classify_nested_statement(&outer_form.body[0]),
            Some(SurfaceForm::Func { .. })
        ));
        assert!(matches!(
            classifier::classify_nested_statement(&outer_form.body[1]),
            Some(SurfaceForm::Func { .. })
        ));
    }

    #[test]
    fn genfunc_post_is_outside_the_observed_runtime_scope() {
        let unit = analyzed(
            "(type Packet :constructors ((PacketCase)))\n\
             (bind Alias Packet)\n\
             (func outer :args () :body\n\
               (genfunc nested :args () :yields :Alias\n\
                 :post (fn (:Alias ignored) ignored)\n\
                 :body (yield 1)))",
        );
        let nested = FunctionLocator::root(2).nested(FunctionPathStep::Body {
            clause: 0,
            expression: 0,
        });
        assert!(
            unit.lexical_owners
                .function_owner(&nested, "Alias")
                .is_some()
        );
        let post = nested.nested(FunctionPathStep::Postcondition { clause: 0 });
        assert_eq!(unit.lexical_owners.function_owner(&post, "Alias"), None);

        let outer = match &unit.forms()[2] {
            SurfaceForm::Func { clauses, .. } => &clauses[0],
            other => panic!("expected outer function, got {other:?}"),
        };
        let generator = classifier::classify_nested_statement(&outer.body[0])
            .expect("actual generator reclassifies");
        match generator {
            SurfaceForm::Genfunc { clauses, .. } => {
                let post = clauses[0].post.as_ref().expect("fixture post expression");
                assert!(matches!(
                    classifier::classify_nested_statement(post),
                    Some(SurfaceForm::Fn { .. })
                ));
            }
            other => panic!("expected generator, got {other:?}"),
        }
    }

    #[test]
    fn nested_body_do_match_and_grouped_scopes_keep_path_identity() {
        let unit = analyzed(
            "(type Packet :constructors ((PacketCase :string value)))\n\
             (bind ownerAlias Packet)\n\
             (func outer :args () :body\n\
               (func before :args (:ownerAlias value) :returns :ownerAlias :body value)\n\
               (do\n\
             (bind localAlias ownerAlias)\n\
             (func in-do :args (:localAlias value) :returns :localAlias :body value))\n\
             (func after-do :args (:localAlias value) :returns :localAlias :body value)\n\
             (import \"./types.js\" localAlias)\n\
             (func import-shadow :args (:localAlias value) :returns :localAlias :body value)\n\
               (match subject\n\
                 (ownerAlias (func in-match :args (:ownerAlias value) :returns :ownerAlias :body value))\n\
                 (_ (func other-match :args (:ownerAlias value) :returns :ownerAlias :body value)))\n\
               (bind first ownerAlias second (fn (:first value) value)))",
        );
        let owner = owner_at(&unit, 0);
        let outer = FunctionLocator::root(2);
        let before = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 0,
        });
        let do_child = outer
            .nested(FunctionPathStep::Body {
                clause: 0,
                expression: 1,
            })
            .nested(FunctionPathStep::DoBody { expression: 1 });
        let after_do = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 2,
        });
        let import_shadow = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 4,
        });
        let match_root = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 5,
        });
        let in_match = match_root.nested(FunctionPathStep::MatchBody {
            clause: 0,
            expression: 0,
        });
        let other_match = match_root.nested(FunctionPathStep::MatchBody {
            clause: 1,
            expression: 0,
        });
        let grouped_fn = outer
            .nested(FunctionPathStep::Body {
                clause: 0,
                expression: 6,
            })
            .nested(FunctionPathStep::BindInitializer { pair: 1 });

        assert_eq!(
            unit.lexical_owners.function_owner(&before, "ownerAlias"),
            Some(&owner)
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&do_child, "localAlias"),
            Some(&owner)
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&after_do, "localAlias"),
            None
        );
        assert_eq!(
            unit.lexical_owners
                .function_owner(&import_shadow, "localAlias"),
            None
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&in_match, "ownerAlias"),
            None
        );
        assert_eq!(
            unit.lexical_owners
                .function_owner(&other_match, "ownerAlias"),
            Some(&owner)
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&grouped_fn, "first"),
            Some(&owner)
        );

        let outer_clause = match &unit.forms()[2] {
            SurfaceForm::Func { clauses, .. } => &clauses[0],
            other => panic!("expected outer function, got {other:?}"),
        };
        let do_raw = &outer_clause.body[1];
        assert!(matches!(
            classifier::classify_nested_statement(do_raw),
            Some(SurfaceForm::Do { .. })
        ));
        let match_raw = &outer_clause.body[5];
        let classified_match =
            classifier::classify_nested_statement(match_raw).expect("actual match reclassifies");
        let classified_clauses = match classified_match {
            SurfaceForm::Match { clauses, .. } => clauses,
            other => panic!("expected classified match, got {other:?}"),
        };
        for (clause_index, expected_capture) in [(0, false), (1, true)] {
            let raw_function = &classified_clauses[clause_index].body[0];
            let function = classifier::classify_nested_statement(raw_function)
                .expect("actual branch function reclassifies");
            let annotation = match function {
                SurfaceForm::Func { clauses, .. } => {
                    clauses[0].args[0].typed_params()[0].type_ann.name.clone()
                }
                other => panic!("expected branch function, got {other:?}"),
            };
            assert_eq!(annotation, "ownerAlias");
            assert_eq!(
                unit.lexical_owners.function_owner(
                    if clause_index == 0 {
                        &in_match
                    } else {
                        &other_match
                    },
                    &annotation,
                ),
                expected_capture.then_some(&owner),
            );
        }
        let grouped_raw = match &outer_clause.body[6] {
            SExpr::List { values, .. } => values.get(4).expect("second grouped RHS"),
            other => panic!("expected grouped binding, got {other:?}"),
        };
        assert!(matches!(
            classifier::classify_nested_statement(grouped_raw),
            Some(SurfaceForm::Fn { .. })
        ));
    }

    #[test]
    fn module_grouped_binding_initializers_advance_one_pair_at_a_time() {
        let unit = analyzed(
            "(type Packet :constructors ((PacketCase :string value)))\n\
             (bind first Packet second (fn (:first value) value))",
        );
        let owner = owner_at(&unit, 0);
        let second =
            FunctionLocator::root(1).nested(FunctionPathStep::ModuleBindInitializer { pair: 1 });
        assert_eq!(
            unit.lexical_owners.function_owner(&second, "first"),
            Some(&owner)
        );
        let forms = unit.forms();
        let raw = match &forms[1] {
            SurfaceForm::BindGroup { bindings, .. } => &bindings[1].value,
            other => panic!("expected grouped module bind, got {other:?}"),
        };
        let classified = classifier::classify_nested_statement(raw)
            .expect("actual grouped RHS function reclassifies");
        let annotation = match classified {
            SurfaceForm::Fn { params, .. } => params[0].typed_params()[0].type_ann.name.clone(),
            other => panic!("expected function expression, got {other:?}"),
        };
        assert_eq!(annotation, "first");
        assert_eq!(
            unit.lexical_owners.function_owner(&second, &annotation),
            Some(&owner)
        );

        let shadowed = analyzed(
            "(type Packet :constructors ((PacketCase)))\n\
             (bind Alias Packet)\n\
             (func outer :args () :body\n\
               (bind Alias (obj :value 1) nested (fn (:Alias value) value)))",
        );
        let nested = FunctionLocator::root(2)
            .nested(FunctionPathStep::Body {
                clause: 0,
                expression: 0,
            })
            .nested(FunctionPathStep::BindInitializer { pair: 1 });
        assert_eq!(
            shadowed.lexical_owners.function_owner(&nested, "Alias"),
            None
        );
    }

    #[test]
    fn raw_nested_declaration_named_like_an_owner_blocks_alias_capture() {
        let unit = analyzed(
            "(type let :constructors (LetCase))\n\
             (type Packet :constructors (PacketCase))\n\
             (bind Alias Packet)\n\
             (func outer :args () :returns :number\n\
               :body\n\
               (let Alias 1)\n\
               (func child :args (:Alias value) :returns :Alias :body value)\n\
               1)",
        );
        let child = FunctionLocator::root(3).nested(FunctionPathStep::Body {
            clause: 0,
            expression: 1,
        });
        assert_eq!(unit.lexical_owners.function_owner(&child, "Alias"), None);

        let outer = match &unit.forms()[3] {
            SurfaceForm::Func { clauses, .. } => &clauses[0],
            other => panic!("expected outer function, got {other:?}"),
        };
        assert!(matches!(
            &outer.body[0],
            SExpr::List { values, .. } if values[0].as_form_head() == Some("let")
        ));
    }

    #[test]
    fn raw_top_level_declaration_named_like_an_owner_blocks_header_fallback() {
        let unit = analyzed(
            "(type let :constructors (LetCase))\n\
             (kernel:let Packet 1)\n\
             (bind Alias Packet)\n\
             (console:log Alias)\n\
             (export (func later :args (:Alias value) :returns :Alias :body value))\n\
             (type Packet :constructors (PacketCase))",
        );
        assert_eq!(unit.captured_function_type_name(4, "Alias"), None);
        let declarations = crate::emitter::dts::emit_dts_module(&unit, "fixture.lykn").0;
        assert!(
            declarations.contains("export function later(value: Alias): Alias;"),
            "{declarations}"
        );
    }

    #[test]
    fn executable_calls_branches_cond_arms_keep_isolated_occurrence_scopes() {
        let unit = analyzed(
            "(type Packet :constructors (PacketCase))\n\
             (bind OwnerAlias Packet)\n\
             (func outer :args () :body\n\
               (consume (do (bind OwnerAlias 1) 1) (fn (:OwnerAlias call) call))\n\
               (if flag (do (bind OwnerAlias 2) (fn (:OwnerAlias then) then)) (fn (:OwnerAlias else) else))\n\
               (cond (flag (do (bind OwnerAlias 3) (fn (:OwnerAlias arm) arm))) (true (fn (:OwnerAlias fallback) fallback))))",
        );
        let owner = owner_at(&unit, 0);
        let outer = FunctionLocator::root(2);
        let call = outer
            .nested(FunctionPathStep::Body {
                clause: 0,
                expression: 0,
            })
            .nested(FunctionPathStep::Child(2));
        let then_branch = outer
            .nested(FunctionPathStep::Body {
                clause: 0,
                expression: 1,
            })
            .nested(FunctionPathStep::Child(2))
            .nested(FunctionPathStep::DoBody { expression: 1 });
        let else_branch = outer
            .nested(FunctionPathStep::Body {
                clause: 0,
                expression: 1,
            })
            .nested(FunctionPathStep::Child(3));
        let cond_arm = outer
            .nested(FunctionPathStep::Body {
                clause: 0,
                expression: 2,
            })
            .nested(FunctionPathStep::Child(1))
            .nested(FunctionPathStep::Child(1))
            .nested(FunctionPathStep::DoBody { expression: 1 });
        let cond_fallback = outer
            .nested(FunctionPathStep::Body {
                clause: 0,
                expression: 2,
            })
            .nested(FunctionPathStep::Child(2))
            .nested(FunctionPathStep::Child(1));
        assert_eq!(
            unit.lexical_owners.function_owner(&call, "OwnerAlias"),
            Some(&owner)
        );
        assert_eq!(
            unit.lexical_owners
                .function_owner(&then_branch, "OwnerAlias"),
            None
        );
        assert_eq!(
            unit.lexical_owners
                .function_owner(&else_branch, "OwnerAlias"),
            Some(&owner)
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&cond_arm, "OwnerAlias"),
            None
        );
        assert_eq!(
            unit.lexical_owners
                .function_owner(&cond_fallback, "OwnerAlias"),
            Some(&owner)
        );

        let outer_form = match &unit.forms()[2] {
            SurfaceForm::Func { clauses, .. } => &clauses[0],
            other => panic!("expected outer source function, got {other:?}"),
        };
        for raw in [
            outer_form.body[0].as_list().unwrap()[2].clone(),
            outer_form.body[1].as_list().unwrap()[2].clone(),
        ] {
            assert!(
                classifier::classify_nested_statement(&raw).is_some(),
                "raw source child must reclassify"
            );
        }
    }

    #[test]
    fn module_roots_follow_calls_async_selected_exports_and_classified_values() {
        let unit = analyzed(
            "(type Packet :constructors (PacketCase))\n\
             (bind ownerAlias Packet)\n\
             (consume (fn (:ownerAlias called) called))\n\
             (async (fn (:ownerAlias awaited) awaited))\n\
             (= (fn (:ownerAlias compared) compared) 1)\n\
             (export default 7 (fn (:ownerAlias ignored) ignored))\n\
             (export default (fn (:ownerAlias exported) exported))",
        );
        let owner = owner_at(&unit, 0);
        for locator in [
            FunctionLocator::root(2).nested(FunctionPathStep::Child(1)),
            FunctionLocator::root(3).nested(FunctionPathStep::Child(1)),
            FunctionLocator::root(4).nested(FunctionPathStep::Child(1)),
        ] {
            assert_eq!(
                unit.lexical_owners.function_owner(&locator, "ownerAlias"),
                Some(&owner)
            );
        }
        let ignored = FunctionLocator::root(5).nested(FunctionPathStep::Child(3));
        assert_eq!(
            unit.lexical_owners.function_owner(&ignored, "ownerAlias"),
            None
        );
        let exported = FunctionLocator::root(6).nested(FunctionPathStep::Child(2));
        assert_eq!(
            unit.lexical_owners.function_owner(&exported, "ownerAlias"),
            Some(&owner)
        );
        let raw_call = match &unit.forms()[2] {
            SurfaceForm::FunctionCall { args, .. } => &args[0],
            other => panic!("expected a module call root, got {other:?}"),
        };
        assert_eq!(first_typed_annotation(raw_call), "ownerAlias");
        let raw_async = match &unit.forms()[3] {
            SurfaceForm::Async { inner, .. } => match inner.as_ref() {
                SurfaceForm::Fn { params, .. } => params[0].typed_params()[0].type_ann.name.clone(),
                other => panic!("expected async source function, got {other:?}"),
            },
            other => panic!("expected module async, got {other:?}"),
        };
        assert_eq!(raw_async, "ownerAlias");
    }

    #[test]
    fn loops_iflet_and_try_use_their_selected_binding_regions() {
        let unit = analyzed(
            "(type Packet :constructors (PacketCase))\n\
             (bind ownerAlias Packet)\n\
             (func outer :args () :body\n\
               (for-of ownerAlias values (fn (:ownerAlias looped) looped))\n\
               (if-let (ownerAlias value) (fn (:ownerAlias then) then) (fn (:ownerAlias fallback) fallback))\n\
               (try (fn (:ownerAlias tried) tried) (catch ownerAlias (fn (:ownerAlias caught) caught)) (finally (fn (:ownerAlias cleaned) cleaned))))",
        );
        let owner = owner_at(&unit, 0);
        let outer = FunctionLocator::root(2);
        let loop_fn = outer
            .nested(FunctionPathStep::Body {
                clause: 0,
                expression: 0,
            })
            .nested(FunctionPathStep::Child(3));
        let iflet = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 1,
        });
        let then_fn = iflet.nested(FunctionPathStep::Child(2));
        let else_fn = iflet.nested(FunctionPathStep::Child(3));
        let try_root = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 2,
        });
        let try_fn = try_root.nested(FunctionPathStep::Child(1));
        let catch_fn = try_root
            .nested(FunctionPathStep::Child(2))
            .nested(FunctionPathStep::Child(2));
        let finally_fn = try_root
            .nested(FunctionPathStep::Child(3))
            .nested(FunctionPathStep::Child(1));
        assert_eq!(
            unit.lexical_owners.function_owner(&loop_fn, "ownerAlias"),
            None
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&then_fn, "ownerAlias"),
            None
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&else_fn, "ownerAlias"),
            Some(&owner)
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&try_fn, "ownerAlias"),
            Some(&owner)
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&catch_fn, "ownerAlias"),
            None
        );
        assert_eq!(
            unit.lexical_owners
                .function_owner(&finally_fn, "ownerAlias"),
            Some(&owner)
        );

        let outer_form = match &unit.forms()[2] {
            SurfaceForm::Func { clauses, .. } => &clauses[0],
            other => panic!("expected outer source function, got {other:?}"),
        };
        let raw_loop = &outer_form.body[0];
        assert_eq!(
            first_typed_annotation(&raw_loop.as_list().unwrap()[3]),
            "ownerAlias"
        );
        let raw_iflet = &outer_form.body[1];
        let classified =
            classifier::classify_nested_statement(raw_iflet).expect("actual if-let reclassifies");
        let SurfaceForm::IfLet {
            then_body,
            else_body,
            ..
        } = classified
        else {
            panic!("expected selected if-let slots")
        };
        assert_eq!(first_typed_annotation(&then_body), "ownerAlias");
        assert_eq!(
            first_typed_annotation(else_body.as_ref().expect("else arm")),
            "ownerAlias"
        );
    }

    #[test]
    fn class_member_parameters_shadow_only_their_method_and_fields_use_incoming_scope() {
        let unit = analyzed(
            "(type Packet :constructors (PacketCase))\n\
             (bind ownerAlias Packet)\n\
             (func outer :args () :body\n\
               (class-expr ()\n\
                 (static (async (method () (fn (:ownerAlias active) active))))\n\
                 (method (ownerAlias) (fn (:ownerAlias blocked) blocked))\n\
                 (field callback (fn (:ownerAlias field) field))))",
        );
        let owner = owner_at(&unit, 0);
        let class = FunctionLocator::root(2).nested(FunctionPathStep::Body {
            clause: 0,
            expression: 0,
        });
        let active = class
            .nested(FunctionPathStep::ClassMember { member: 0 })
            .nested(FunctionPathStep::RawPath(vec![2, 1, 1, 2]));
        let blocked = class
            .nested(FunctionPathStep::ClassMember { member: 1 })
            .nested(FunctionPathStep::RawPath(vec![3, 2]));
        let field = class
            .nested(FunctionPathStep::ClassMember { member: 2 })
            .nested(FunctionPathStep::RawPath(vec![4, 2]));
        assert_eq!(
            unit.lexical_owners.function_owner(&blocked, "ownerAlias"),
            None
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&active, "ownerAlias"),
            Some(&owner)
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&field, "ownerAlias"),
            Some(&owner)
        );

        let outer = match &unit.forms()[2] {
            SurfaceForm::Func { clauses, .. } => &clauses[0],
            other => panic!("expected outer source function, got {other:?}"),
        };
        let classified = classifier::classify_nested_statement(&outer.body[0])
            .expect("actual class-expr reclassifies");
        let SurfaceForm::ClassExpr { members, .. } = classified else {
            panic!("expected class-expr")
        };
        let crate::ast::surface::ClassMemberForm::Method { body, .. } = &members[0] else {
            panic!("expected wrapped method")
        };
        assert_eq!(first_typed_annotation(&body[0]), "ownerAlias");
    }

    #[test]
    fn raw_kernel_callable_defaults_and_values_follow_shared_parameter_paths() {
        let unit = analyzed(
            "(type Packet :constructors (PacketCase))\n\
             (bind ownerAlias Packet)\n\
             (kernel:=> ((spread (object (default value (fn (:ownerAlias defaulted) defaulted))))) (bind ownerAlias 1) (fn (:ownerAlias blocked) blocked))",
        );
        let owner = owner_at(&unit, 0);
        let raw_arrow = FunctionLocator::root(2);
        let default = raw_arrow.nested(FunctionPathStep::RawPath(vec![1, 0, 1, 1, 2]));
        let blocked = raw_arrow.nested(FunctionPathStep::RawPath(vec![3]));
        assert_eq!(
            unit.lexical_owners.function_owner(&default, "ownerAlias"),
            Some(&owner)
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&blocked, "ownerAlias"),
            None
        );
    }

    #[test]
    fn raw_switch_uses_clause_tests_and_ordered_statement_bodies() {
        let unit = analyzed(
            "(type Packet :constructors (PacketCase))\n\
             (bind OwnerAlias Packet)\n\
             (func outer :args () :body\n\
               (switch subject (1 (bind OwnerAlias 3) (fn (:OwnerAlias blocked) blocked)) (default (fn (:OwnerAlias fallback) fallback)))\n\
               (fn (:OwnerAlias restored) restored))",
        );
        let owner = owner_at(&unit, 0);
        let switch = FunctionLocator::root(2).nested(FunctionPathStep::Body {
            clause: 0,
            expression: 0,
        });
        let first_arm = switch
            .nested(FunctionPathStep::Child(2))
            .nested(FunctionPathStep::Child(2));
        let default_arm = switch
            .nested(FunctionPathStep::Child(3))
            .nested(FunctionPathStep::Child(1));
        let restored = FunctionLocator::root(2).nested(FunctionPathStep::Body {
            clause: 0,
            expression: 1,
        });
        assert_eq!(
            unit.lexical_owners.function_owner(&first_arm, "OwnerAlias"),
            None
        );
        assert_eq!(
            unit.lexical_owners
                .function_owner(&default_arm, "OwnerAlias"),
            None
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&restored, "OwnerAlias"),
            Some(&owner)
        );
    }

    #[test]
    fn kernel_numeric_for_initializer_alias_flows_through_loop_then_restores() {
        let unit = analyzed(
            "(type Packet :constructors (PacketCase))\n\
             (func outer :args () :body\n\
               (kernel:for (bind LoopAlias Packet) false undefined (bind callback (fn (:LoopAlias value) value)))\n\
               (fn (:LoopAlias restored) restored))",
        );
        let owner = owner_at(&unit, 0);
        let outer = FunctionLocator::root(1);
        let body_fn = outer
            .nested(FunctionPathStep::Body {
                clause: 0,
                expression: 0,
            })
            .nested(FunctionPathStep::Child(4))
            .nested(FunctionPathStep::BindInitializer { pair: 0 });
        let restored = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 1,
        });
        assert_eq!(
            unit.lexical_owners.function_owner(&body_fn, "LoopAlias"),
            Some(&owner)
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&restored, "LoopAlias"),
            None
        );

        let outer_form = match &unit.forms()[1] {
            SurfaceForm::Func { clauses, .. } => &clauses[0],
            other => panic!("expected outer function, got {other:?}"),
        };
        let raw_loop = &outer_form.body[0];
        assert_eq!(
            raw_loop
                .as_list()
                .and_then(|values| values[0].as_form_head()),
            Some("kernel:for"),
            "the owner witness comes from the explicit kernel form retained in the analyzed unit"
        );
        assert_eq!(
            first_typed_annotation(&raw_loop.as_list().unwrap()[4].as_list().unwrap()[2]),
            "LoopAlias"
        );
    }

    #[test]
    fn kernel_for_of_iterable_sees_incoming_owner_and_body_sees_binder_shadow() {
        let unit = analyzed(
            "(type Packet :constructors (PacketCase))\n\
             (bind Alias Packet)\n\
             (func outer :args () :body\n\
               (kernel:for-of Alias (fn (:Alias iterable) iterable) (fn (:Alias blocked) blocked)))",
        );
        let owner = owner_at(&unit, 0);
        let outer = FunctionLocator::root(2).nested(FunctionPathStep::Body {
            clause: 0,
            expression: 0,
        });
        let iterable = outer.nested(FunctionPathStep::Child(2));
        let body = outer.nested(FunctionPathStep::Child(3));
        assert_eq!(
            unit.lexical_owners.function_owner(&iterable, "Alias"),
            Some(&owner)
        );
        assert_eq!(unit.lexical_owners.function_owner(&body, "Alias"), None);

        let callable = match &unit.forms()[2] {
            SurfaceForm::Func { clauses, .. } => &clauses[0].body[0],
            other => panic!("expected outer function, got {other:?}"),
        };
        let raw = match callable {
            SExpr::List { values, .. } if values[0].as_form_head() == Some("kernel:for-of") => {
                values
            }
            other => panic!("expected the original kernel for-of raw form, got {other:?}"),
        };
        assert_eq!(first_typed_annotation(&raw[2]), "Alias");
        assert_eq!(first_typed_annotation(&raw[3]), "Alias");
    }

    #[test]
    fn ignored_raw_class_member_does_not_capture_its_nested_callable() {
        let unit = analyzed(
            "(type Packet :constructors (PacketCase))\n\
             (bind Alias Packet)\n\
             (func outer :args () :body\n\
               (class-expr () ((fn (:Alias marker) marker) ())))",
        );
        let raw_class = match &unit.forms()[2] {
            SurfaceForm::Func { clauses, .. } => &clauses[0].body[0],
            other => panic!("expected outer function, got {other:?}"),
        };
        let classified = classifier::classify_nested_statement(raw_class)
            .expect("actual raw class-expr reclassifies");
        let members = match classified {
            SurfaceForm::ClassExpr { members, .. } => members,
            other => panic!("expected class-expr, got {other:?}"),
        };
        let raw_member = match members.first() {
            Some(crate::ast::surface::ClassMemberForm::Raw(raw)) => raw,
            other => panic!("expected the original opaque class member, got {other:?}"),
        };
        let raw_children = raw_member
            .as_list()
            .expect("the opaque member is the original two-item list");
        assert_eq!(
            first_typed_annotation(&raw_children[0]),
            "Alias",
            "the ignored member really contains a typed callable under its raw head"
        );
        let member_function = FunctionLocator::root(2)
            .nested(FunctionPathStep::Body {
                clause: 0,
                expression: 0,
            })
            .nested(FunctionPathStep::ClassMember { member: 0 })
            .nested(FunctionPathStep::RawPath(vec![2]))
            .nested(FunctionPathStep::Child(0));
        assert_eq!(
            unit.lexical_owners
                .function_owner(&member_function, "Alias"),
            None
        );
    }

    #[test]
    fn escaped_kernel_let_pattern_blocks_owner_capture_after_prefix_stripping() {
        let unit = analyzed(
            "(type Packet :constructors (PacketCase))\n\
             (kernel:let (array Packet) (array 1))\n\
             (bind Alias Packet)\n\
             (export (func later :args (:Alias value) :returns :Alias :body value))",
        );
        assert_eq!(unit.captured_function_type_name(3, "Alias"), None);
    }

    #[test]
    fn scoped_let_initializers_and_body_follow_sequential_owner_shadowing() {
        let unit = analyzed(
            "(type Packet :constructors (PacketCase))\n\
             (bind Alias Packet)\n\
             (func outer :args () :body\n\
               (let (first (fn (:Alias initial) initial)\n\
                     Alias 1\n\
                     later (fn (:Alias blocked) blocked))\n\
                 (fn (:Alias body) body))\n\
               (fn (:Alias sibling) sibling))",
        );
        let owner = owner_at(&unit, 0);
        let outer = FunctionLocator::root(2).nested(FunctionPathStep::Body {
            clause: 0,
            expression: 0,
        });
        let first_initializer = outer.nested(FunctionPathStep::BindInitializer { pair: 0 });
        let later_initializer = outer.nested(FunctionPathStep::BindInitializer { pair: 2 });
        let let_body = outer.nested(FunctionPathStep::Child(2));
        let after_let = FunctionLocator::root(2).nested(FunctionPathStep::Body {
            clause: 0,
            expression: 1,
        });

        assert_eq!(
            unit.lexical_owners
                .function_owner(&first_initializer, "Alias"),
            Some(&owner)
        );
        assert_eq!(
            unit.lexical_owners
                .function_owner(&later_initializer, "Alias"),
            None
        );
        assert_eq!(unit.lexical_owners.function_owner(&let_body, "Alias"), None);
        assert_eq!(
            unit.lexical_owners.function_owner(&after_let, "Alias"),
            Some(&owner)
        );
    }

    #[test]
    fn bound_raw_head_remains_a_call_even_when_an_owner_shares_its_name() {
        let unit = analyzed(
            "(type let :constructors (LetCase))\n\
             (type Packet :constructors (PacketCase))\n\
             (bind Alias Packet)\n\
             (func outer :args (:any let) :body\n\
               (let Alias 1)\n\
               (func child :args (:Alias value) :returns :Alias :body value))",
        );
        let child = FunctionLocator::root(3).nested(FunctionPathStep::Body {
            clause: 0,
            expression: 1,
        });
        assert_eq!(
            unit.lexical_owners.function_owner(&child, "Alias"),
            Some(&owner_at(&unit, 1))
        );

        let outer = match &unit.forms()[3] {
            SurfaceForm::Func { clauses, .. } => &clauses[0],
            other => panic!("expected outer function, got {other:?}"),
        };
        let SExpr::List { values, .. } = &outer.body[0] else {
            panic!("expected bound raw call")
        };
        assert_eq!(values[0].as_form_head(), None);
    }

    #[test]
    fn cloned_same_span_headers_are_distinct_and_failed_preparation_is_fresh() {
        let parsed = crate::reader::read(
            "(type Packet :constructors ((PacketCase :string value)))\n\
             (bind OwnerAlias Packet)\n\
             (func outer :args () :body\n\
               (func child :args (:OwnerAlias value) :returns :OwnerAlias :body value)\n\
               (bind OwnerAlias 1)\n\
               (func later :args (:OwnerAlias value) :returns :OwnerAlias :body value))",
        )
        .expect("same-span source parses");
        let resolved = crate::resolver::resolve(&parsed);
        let mut forms = crate::classifier::classify(&resolved).expect("source classifies");
        if let SurfaceForm::Func { clauses, .. } = &mut forms[2] {
            let first = clauses[0].body[0].clone();
            clauses[0].body[2] = first;
            assert_eq!(clauses[0].body[0].span(), clauses[0].body[2].span());
        } else {
            panic!("expected outer function");
        }
        let unit = analyze(forms).expect("cloned source analyzes");
        let owner = owner_at(&unit, 0);
        let outer = FunctionLocator::root(2);
        let first = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 0,
        });
        let clone = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 2,
        });
        assert_eq!(
            unit.lexical_owners.function_owner(&first, "OwnerAlias"),
            Some(&owner)
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&clone, "OwnerAlias"),
            None
        );
        let body = match &unit.forms()[2] {
            SurfaceForm::Func { clauses, .. } => &clauses[0].body,
            other => panic!("expected outer function, got {other:?}"),
        };
        for raw in [&body[0], &body[2]] {
            assert!(matches!(
                classifier::classify_nested_statement(raw),
                Some(SurfaceForm::Func { .. })
            ));
        }

        let failed = crate::reader::read(
            "(type Packet :constructors ((PacketCase))) (type Packet :constructors ((OtherCase)))",
        )
        .expect("failure fixture parses");
        let failed = crate::resolver::resolve(&failed);
        let failed = crate::classifier::classify(&failed).expect("failure fixture classifies");
        assert!(analyze(failed).is_err(), "duplicate preparation must fail");
        let fresh = analyzed(
            "(type Packet :constructors ((PacketCase)))\n\
             (bind OwnerAlias Packet)\n\
             (export (func fresh :args (:OwnerAlias value) :returns :OwnerAlias :body value))",
        );
        assert_eq!(
            fresh.captured_function_type_name(2, "OwnerAlias"),
            Some("Packet")
        );
    }
}
