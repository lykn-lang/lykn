//! Unit-local identities for direct native type declarations.
//!
//! These handles deliberately describe only declarations in one analyzed
//! source unit. Their locators are resolved against that unit's own forms.

use std::{
    collections::{HashMap, HashSet},
    hash::{Hash, Hasher},
    sync::Arc,
};

use crate::{
    ast::surface::{Constructor, SurfaceForm, TypeParameter},
    codegen::names::to_js_identifier,
    diagnostics::{Diagnostic, Severity},
    reader::source_loc::Span,
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct DeclarationId(String);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct CaseKey(String);

#[derive(Debug, Clone)]
pub(crate) struct OwnerRef {
    unit: Arc<()>,
    pub(crate) declaration: DeclarationId,
}

impl PartialEq for OwnerRef {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.unit, &other.unit) && self.declaration == other.declaration
    }
}

impl Eq for OwnerRef {}

impl Hash for OwnerRef {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (Arc::as_ptr(&self.unit) as usize).hash(state);
        self.declaration.hash(state);
    }
}

#[derive(Debug, Clone)]
pub(super) struct CaseRef {
    pub(super) owner: OwnerRef,
    key: CaseKey,
    pub(super) constructor_index: usize,
}

impl PartialEq for CaseRef {
    fn eq(&self, other: &Self) -> bool {
        self.owner == other.owner && self.key == other.key
    }
}

impl Eq for CaseRef {}

impl Hash for CaseRef {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.owner.hash(state);
        self.key.hash(state);
    }
}

#[derive(Debug, Clone)]
struct LocalDeclaration {
    owner: OwnerRef,
    source_ordinal: usize,
    constructor_refs: Vec<CaseRef>,
}

#[derive(Clone, Copy)]
pub(crate) struct TypeDeclaration<'a> {
    pub(crate) name: &'a str,
    pub(crate) name_span: Span,
    pub(crate) parameters: &'a [TypeParameter],
    pub(crate) span: Span,
    pub(crate) constructors: &'a [Constructor],
    pub(crate) inline_export: bool,
}

#[derive(Debug)]
pub(super) struct LocalTypes {
    unit: Arc<()>,
    declarations: HashMap<DeclarationId, LocalDeclaration>,
    by_ordinal: HashMap<usize, DeclarationId>,
    active_declarations: HashSet<DeclarationId>,
    public_exports: HashSet<DeclarationId>,
    frozen_outer_declarations: HashSet<DeclarationId>,
    external_forms: HashMap<usize, SurfaceForm>,
    graph_owners: HashMap<crate::type_interfaces::OwnerRef, OwnerRef>,
    external_fields: HashMap<(usize, usize, usize), OwnerRef>,
    imported: Vec<ImportedOwner>,
    current_exports: Vec<crate::type_interfaces::Export>,
    pub(super) generic_graph: Option<GenericTypeGraph>,
}

impl Default for LocalTypes {
    fn default() -> Self {
        Self {
            unit: Arc::new(()),
            declarations: HashMap::new(),
            by_ordinal: HashMap::new(),
            active_declarations: HashSet::new(),
            public_exports: HashSet::new(),
            frozen_outer_declarations: HashSet::new(),
            external_forms: HashMap::new(),
            graph_owners: HashMap::new(),
            external_fields: HashMap::new(),
            imported: Vec::new(),
            current_exports: Vec::new(),
            generic_graph: None,
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct ImportedOwner {
    pub(super) local: String,
    pub(super) specifier: String,
    pub(super) export: crate::type_interfaces::Export,
    pub(super) owner: OwnerRef,
}

#[derive(Debug, Clone)]
pub(super) struct GenericTypeGraph {
    pub(super) owners: Vec<GenericTypeOwner>,
}

#[derive(Debug, Clone)]
pub(super) struct GenericTypeOwner {
    pub(super) owner: OwnerRef,
    #[allow(dead_code)] // Retained for the L2 application solver.
    pub(super) name: String,
    #[allow(dead_code)] // Ordered declaration-local binder identities.
    pub(super) parameter_names: Vec<String>,
    #[allow(dead_code)] // Resolved owner/slot graph consumed by later type checking.
    pub(super) fields: Vec<ResolvedGenericField>,
}

#[derive(Debug, Clone)]
pub(super) struct ResolvedGenericField {
    #[allow(dead_code)] // Retained as the exact case/field projection for L2.
    pub(super) constructor: String,
    #[allow(dead_code)]
    pub(super) field: String,
    #[allow(dead_code)]
    pub(super) span: Span,
    #[allow(dead_code)]
    pub(super) ty: ResolvedType,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ResolvedType {
    Builtin(super::type_names::BuiltinDtsType),
    MonomorphicOwner(DeclarationId),
    Parameter {
        owner: DeclarationId,
        slot: usize,
    },
    Application {
        owner: DeclarationId,
        arguments: Vec<ResolvedType>,
    },
}

/// Resolve generic declarations against the complete direct-owner set.
/// Returning the graph keeps declaration and binder identity available to
/// later type-checking slices without assigning runtime meaning to it.
pub(super) fn resolve_generic_types(
    forms: &[SurfaceForm],
    local_types: &mut LocalTypes,
    producer: bool,
) -> Vec<Diagnostic> {
    let declarations: Vec<_> = (0..forms.len())
        .filter_map(|ordinal| {
            local_types
                .declaration_at_forms(forms, ordinal)
                .map(|declaration| (ordinal, declaration))
        })
        .collect();
    let by_name: HashMap<String, (usize, DeclarationId, usize)> = declarations
        .iter()
        .filter_map(|(ordinal, declaration)| {
            let id = local_types.by_ordinal.get(ordinal)?.clone();
            Some((
                declaration.name.to_string(),
                (*ordinal, id, declaration.parameters.len()),
            ))
        })
        .collect();
    let mut diagnostics = Vec::new();
    let mut generic_declarations = Vec::new();
    for (ordinal, declaration) in &declarations {
        if declaration.parameters.is_empty() && !producer {
            continue;
        }
        for constructor in declaration.constructors {
            let mut field_keys = HashSet::new();
            for field in &constructor.fields {
                let field_key = to_js_identifier(&field.name);
                let message = if field_key == "tag" {
                    Some(format!(
                        "type '{}' case '{}' reserves field name 'tag'",
                        declaration.name, constructor.name
                    ))
                } else if !field_keys.insert(field_key) {
                    Some(format!(
                        "type '{}' case '{}' has duplicate or normalized-colliding field '{}'",
                        declaration.name, constructor.name, field.name
                    ))
                } else {
                    None
                };
                if let Some(message) = message {
                    diagnostics.push(parametric_diagnostic("field", message, field.name_span));
                }
            }
        }
        let _ = ordinal;
    }
    for (ordinal, declaration) in declarations {
        if declaration.parameters.is_empty() && !producer {
            continue;
        }
        let owner_id = local_types
            .by_ordinal
            .get(&ordinal)
            .expect("registered declaration has an owner id")
            .clone();
        let mut slots = HashMap::new();
        if super::type_names::BuiltinDtsType::parse(declaration.name).is_some()
            || declaration.name.contains([':', '/', '.'])
        {
            diagnostics.push(parametric_diagnostic(
                "head",
                format!("invalid generic owner name `{}`", declaration.name),
                declaration.name_span,
            ));
        }
        for (slot, parameter) in declaration.parameters.iter().enumerate() {
            let invalid = if parameter.name == "_" {
                Some("wildcards are not type parameters")
            } else if parameter.name.contains([':', '/', '.']) {
                Some("qualified names are not type parameters")
            } else if super::type_names::BuiltinDtsType::parse(&parameter.name).is_some() {
                Some("built-in type names cannot be parameters")
            } else if parameter.name == declaration.name {
                Some("the declaring owner cannot be a parameter")
            } else if slots.contains_key(parameter.name.as_str()) {
                Some("duplicate type parameter")
            } else {
                None
            };
            if let Some(reason) = invalid {
                diagnostics.push(parametric_diagnostic(
                    "head",
                    format!("invalid parameter `{}`: {reason}", parameter.name),
                    parameter.span,
                ));
            } else {
                slots.insert(parameter.name.as_str(), slot);
            }
        }
        generic_declarations.push((ordinal, owner_id, declaration, slots));
    }
    if generic_declarations.is_empty() {
        return diagnostics;
    }

    let mut graph_owners = Vec::with_capacity(generic_declarations.len());
    let mut generic_index = HashMap::new();
    for (index, (ordinal, owner_id, declaration, _)) in generic_declarations.iter().enumerate() {
        if !declaration.parameters.is_empty() {
            generic_index.insert(owner_id.clone(), index);
        }
        let owner = local_types
            .owner_at(*ordinal)
            .expect("generic declaration was registered");
        graph_owners.push(GenericTypeOwner {
            owner,
            name: declaration.name.to_string(),
            parameter_names: declaration
                .parameters
                .iter()
                .map(|parameter| parameter.name.clone())
                .collect(),
            fields: Vec::new(),
        });
    }

    let mut dependencies: Vec<Vec<(usize, Span)>> = vec![Vec::new(); graph_owners.len()];
    for (generic_index_value, (_, owner_id, declaration, slots)) in
        generic_declarations.iter().enumerate()
    {
        for constructor in declaration.constructors {
            if constructor.field_types.len() != constructor.fields.len() {
                diagnostics.push(parametric_diagnostic(
                    "field",
                    "constructor field type metadata does not match its declared fields",
                    constructor.span,
                ));
                continue;
            }
            for (field, type_ref) in constructor.fields.iter().zip(&constructor.field_types) {
                if let Some(ty) = resolve_field_type(
                    type_ref,
                    owner_id,
                    declaration,
                    slots,
                    &by_name,
                    &generic_index,
                    generic_index_value,
                    &mut dependencies,
                    &mut diagnostics,
                ) {
                    graph_owners[generic_index_value]
                        .fields
                        .push(ResolvedGenericField {
                            constructor: constructor.name.clone(),
                            field: field.name.clone(),
                            span: type_ref.span,
                            ty,
                        });
                }
            }
        }
    }

    // Co-declared monomorphic owners can name other monomorphic owners, but
    // L1 cannot lower an applied generic field without a runtime contract.
    for (_, declaration) in (0..forms.len()).filter_map(|ordinal| {
        local_types
            .declaration_at_forms(forms, ordinal)
            .filter(|declaration| declaration.parameters.is_empty())
            .map(|declaration| (ordinal, declaration))
    }) {
        if producer {
            break;
        }
        for type_ref in declaration
            .constructors
            .iter()
            .flat_map(|constructor| constructor.field_types.iter())
        {
            if type_ref.is_application {
                diagnostics.push(parametric_diagnostic(
                    "application",
                    format!(
                        "L1 does not lower type applications in monomorphic owner `{}`",
                        declaration.name
                    ),
                    type_ref.span,
                ));
            } else if by_name
                .get(&type_ref.name)
                .is_some_and(|(_, referenced, _)| generic_index.contains_key(referenced))
            {
                diagnostics.push(parametric_diagnostic(
                    "field",
                    format!(
                        "generic owner `{}` requires a fully applied type in `{}`",
                        type_ref.name, declaration.name
                    ),
                    type_ref.name_span,
                ));
            }
        }
    }

    diagnostics.extend(detect_generic_cycles(&dependencies, &generic_declarations));
    if diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity == Severity::Error)
    {
        return diagnostics;
    }
    let graph = GenericTypeGraph {
        owners: graph_owners,
    };
    local_types.generic_graph = Some(graph);
    diagnostics
}

#[allow(clippy::too_many_arguments)]
fn resolve_field_type(
    type_ref: &crate::ast::surface::TypeReference,
    current_owner: &DeclarationId,
    current_declaration: &TypeDeclaration<'_>,
    slots: &HashMap<&str, usize>,
    by_name: &HashMap<String, (usize, DeclarationId, usize)>,
    generic_index: &HashMap<DeclarationId, usize>,
    current_index: usize,
    dependencies: &mut [Vec<(usize, Span)>],
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<ResolvedType> {
    let parameter = slots.get(type_ref.name.as_str()).copied();
    if !type_ref.is_application {
        if let Some(slot) = parameter {
            return Some(ResolvedType::Parameter {
                owner: current_owner.clone(),
                slot,
            });
        }
        if let Some(builtin) = super::type_names::BuiltinDtsType::parse(&type_ref.name) {
            if builtin == super::type_names::BuiltinDtsType::Void {
                diagnostics.push(parametric_diagnostic(
                    "field",
                    "`:void` is not a supported ADT field type",
                    type_ref.name_span,
                ));
                return None;
            }
            return Some(ResolvedType::Builtin(builtin));
        }
        if let Some((_, owner, arity)) = by_name.get(&type_ref.name) {
            if generic_index.contains_key(owner) {
                diagnostics.push(parametric_diagnostic(
                    "field",
                    format!("generic owner `{}` must be fully applied", type_ref.name),
                    type_ref.name_span,
                ));
                return None;
            }
            debug_assert_eq!(*arity, 0);
            return Some(ResolvedType::MonomorphicOwner(owner.clone()));
        }
        diagnostics.push(parametric_diagnostic(
            "field",
            format!(
                "unknown type `{}` in generic owner `{}`; bind it in this head or declare an owner",
                type_ref.name, current_declaration.name
            ),
            type_ref.name_span,
        ));
        return None;
    }

    let Some((_, target_owner, target_arity)) = by_name.get(&type_ref.name) else {
        let category = if parameter.is_some()
            || super::type_names::BuiltinDtsType::parse(&type_ref.name).is_some()
        {
            "application"
        } else {
            "field"
        };
        diagnostics.push(parametric_diagnostic(
            category,
            format!(
                "`{}` does not name a parameterized type owner",
                type_ref.name
            ),
            type_ref.name_span,
        ));
        return None;
    };
    if parameter.is_some() || super::type_names::BuiltinDtsType::parse(&type_ref.name).is_some() {
        diagnostics.push(parametric_diagnostic(
            "application",
            format!(
                "`{}` has proper-type kind and cannot accept arguments",
                type_ref.name
            ),
            type_ref.name_span,
        ));
        return None;
    }
    if !generic_index.contains_key(target_owner) {
        diagnostics.push(parametric_diagnostic(
            "application",
            format!(
                "monomorphic owner `{}` cannot accept arguments",
                type_ref.name
            ),
            type_ref.name_span,
        ));
        return None;
    }
    if type_ref.arguments.len() != *target_arity {
        diagnostics.push(parametric_diagnostic(
            "application",
            format!(
                "`{}` expects {} type arguments, got {}",
                type_ref.name,
                target_arity,
                type_ref.arguments.len()
            ),
            type_ref.span,
        ));
        return None;
    }
    let mut arguments = Vec::with_capacity(type_ref.arguments.len());
    for argument in &type_ref.arguments {
        let resolved = resolve_field_type(
            argument,
            current_owner,
            current_declaration,
            slots,
            by_name,
            generic_index,
            current_index,
            dependencies,
            diagnostics,
        )?;
        arguments.push(resolved);
    }
    if target_owner == current_owner {
        let regular = arguments.iter().enumerate().all(|(slot, argument)| {
            *argument
                == (ResolvedType::Parameter {
                    owner: current_owner.clone(),
                    slot,
                })
        });
        if !regular {
            diagnostics.push(parametric_diagnostic(
                "recursion",
                format!(
                    "recursive `{}` must preserve its parameter order",
                    current_declaration.name
                ),
                type_ref.span,
            ));
            return None;
        }
    }
    if let Some(target_index) = generic_index.get(target_owner).copied()
        && target_owner != current_owner
    {
        dependencies[current_index].push((target_index, type_ref.span));
    }
    Some(ResolvedType::Application {
        owner: target_owner.clone(),
        arguments,
    })
}

fn detect_generic_cycles(
    dependencies: &[Vec<(usize, Span)>],
    declarations: &[(
        usize,
        DeclarationId,
        TypeDeclaration<'_>,
        HashMap<&str, usize>,
    )],
) -> Vec<Diagnostic> {
    fn visit(
        node: usize,
        dependencies: &[Vec<(usize, Span)>],
        state: &mut [u8],
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        state[node] = 1;
        for (target, span) in &dependencies[node] {
            if state[*target] == 1 {
                diagnostics.push(parametric_diagnostic(
                    "cycle",
                    "generic type owners form a recursive cycle; only regular self recursion is supported",
                    *span,
                ));
            } else if state[*target] == 0 {
                visit(*target, dependencies, state, diagnostics);
            }
        }
        state[node] = 2;
    }
    let mut diagnostics = Vec::new();
    let mut state = vec![0; dependencies.len()];
    for node in 0..dependencies.len() {
        if state[node] == 0 {
            visit(node, dependencies, &mut state, &mut diagnostics);
        }
    }
    let _ = declarations;
    diagnostics
}

fn parametric_diagnostic(category: &str, message: impl Into<String>, span: Span) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        message: format!("parametric type {category}: {}", message.into()),
        span,
        suggestion: None,
    }
}

impl LocalTypes {
    /// Install the verified v2 field types into the same scoped owner/slot
    /// graph used for local parametric checking. Boundary aliases name the
    /// original declaration and never create a fresh owner.
    pub(super) fn install_resolved_generics(
        &mut self,
        graph: &crate::type_interfaces::versioned::InterfaceGraph,
    ) -> Vec<Diagnostic> {
        use crate::type_interfaces::versioned::{Scope, Type};
        fn resolve(
            ty: &Type,
            current: &crate::type_interfaces::OwnerRef,
            owners: &HashMap<crate::type_interfaces::OwnerRef, OwnerRef>,
        ) -> Option<ResolvedType> {
            Some(match ty {
                Type::Builtin(name) => ResolvedType::Builtin(super::BuiltinDtsType::parse(name)?),
                Type::Param(key) if key.scope == Scope::Owner(current.clone()) => {
                    ResolvedType::Parameter {
                        owner: owners.get(current)?.declaration.clone(),
                        slot: usize::try_from(key.id).ok()?,
                    }
                }
                Type::Owner(owner, args) if args.is_empty() => {
                    ResolvedType::MonomorphicOwner(owners.get(owner)?.declaration.clone())
                }
                Type::Owner(owner, args) => ResolvedType::Application {
                    owner: owners.get(owner)?.declaration.clone(),
                    arguments: args
                        .iter()
                        .map(|arg| resolve(arg, current, owners))
                        .collect::<Option<Vec<_>>>()?,
                },
                _ => return None,
            })
        }
        let mut diagnostics = Vec::new();
        let generics = self
            .generic_graph
            .get_or_insert_with(|| GenericTypeGraph { owners: Vec::new() });
        for module in graph.modules() {
            for decl in &module.type_definitions {
                let Some(owner) = self.graph_owners.get(&decl.owner_ref).cloned() else {
                    continue;
                };
                if decl.runtime_abi == "lykn.adt.v2" {
                    self.frozen_outer_declarations
                        .insert(owner.declaration.clone());
                }
                let mut fields = Vec::new();
                for case in &decl.cases {
                    for field in &case.fields {
                        if let Some(ty) = resolve(&field.ty, &decl.owner_ref, &self.graph_owners) {
                            fields.push(ResolvedGenericField {
                                constructor: case.name.clone(),
                                field: field.name.clone(),
                                span: Span::default(),
                                ty,
                            });
                        } else {
                            diagnostics.push(Diagnostic {
                                severity: Severity::Error,
                                message: format!(
                                    "resolved modules: unsupported field {}.{}",
                                    decl.name, field.name
                                ),
                                span: Span::default(),
                                suggestion: None,
                            });
                        }
                    }
                }
                let aliases = self
                    .imported
                    .iter()
                    .filter(|binding| binding.owner == owner)
                    .map(|binding| binding.local.clone())
                    .collect::<Vec<_>>();
                let aliases = if aliases.is_empty() {
                    vec![format!(
                        "\0resolved:{}:{}",
                        decl.owner_ref.module_id, decl.owner_ref.declaration_id
                    )]
                } else {
                    aliases
                };
                for name in aliases {
                    generics.owners.push(GenericTypeOwner {
                        owner: owner.clone(),
                        name,
                        parameter_names: decl.parameters.iter().map(|p| p.name.clone()).collect(),
                        fields: fields.clone(),
                    });
                }
            }
        }
        diagnostics
    }

    pub(super) fn register(
        &mut self,
        declaration: TypeDeclaration<'_>,
        source_ordinal: usize,
    ) -> Result<(), Vec<Diagnostic>> {
        let TypeDeclaration {
            name,
            name_span,
            constructors,
            ..
        } = declaration;
        let owner_key = DeclarationId(to_js_identifier(name));
        let mut diagnostics = Vec::new();
        if self.declarations.contains_key(&owner_key) {
            diagnostics.push(collision(
                "type owner",
                name,
                name_span,
                format!("rename `{name}` so its normalized owner key is unique"),
            ));
        }
        let mut case_keys = HashSet::new();
        for constructor in constructors {
            let key = to_js_identifier(&constructor.name);
            if !case_keys.insert(key) {
                diagnostics.push(collision(
                    "case",
                    &constructor.name,
                    constructor.name_span,
                    format!(
                        "rename `{}` so its normalized case key is unique within `{name}`",
                        constructor.name
                    ),
                ));
            }
        }
        if !diagnostics.is_empty() {
            return Err(diagnostics);
        }

        let owner = OwnerRef {
            unit: Arc::clone(&self.unit),
            declaration: owner_key.clone(),
        };
        let constructor_refs = constructors
            .iter()
            .enumerate()
            .map(|(constructor_index, constructor)| CaseRef {
                owner: owner.clone(),
                key: CaseKey(to_js_identifier(&constructor.name)),
                constructor_index,
            })
            .collect();
        self.by_ordinal.insert(source_ordinal, owner_key.clone());
        self.declarations.insert(
            owner_key,
            LocalDeclaration {
                owner,
                source_ordinal,
                constructor_refs,
            },
        );
        Ok(())
    }

    fn declaration_at(&self, source_ordinal: usize) -> Option<&LocalDeclaration> {
        let id = self.by_ordinal.get(&source_ordinal)?;
        let declaration = self.declarations.get(id)?;
        (Arc::ptr_eq(&self.unit, &declaration.owner.unit)
            && declaration.owner.declaration == *id
            && declaration.source_ordinal == source_ordinal)
            .then_some(declaration)
    }

    pub(super) fn owner_at(&self, source_ordinal: usize) -> Option<OwnerRef> {
        self.declaration_at(source_ordinal)
            .map(|declaration| declaration.owner.clone())
    }

    pub(super) fn cases_at(&self, source_ordinal: usize) -> Option<&[CaseRef]> {
        self.declaration_at(source_ordinal)
            .map(|declaration| declaration.constructor_refs.as_slice())
    }

    /// Resolves a case spelling within one validated local owner.
    ///
    /// Unlike the legacy flat registry projection, this lookup cannot select
    /// a case declared by another owner. `None` therefore means either that
    /// the owner is not part of this unit or that its case set omits the
    /// spelling; callers that already hold a resolved owner can distinguish
    /// those situations before calling this method.
    pub(super) fn case_for_owner(
        &self,
        owner: &OwnerRef,
        spelling: &str,
        forms: &[SurfaceForm],
    ) -> Option<&CaseRef> {
        if !Arc::ptr_eq(&self.unit, &owner.unit) {
            return None;
        }
        let declaration = self.declarations.get(&owner.declaration)?;
        if declaration.owner != *owner {
            return None;
        }
        declaration.constructor_refs.iter().find(|case_ref| {
            case_ref.owner == *owner
                && self
                    .constructor_at(forms, case_ref)
                    .is_some_and(|constructor| constructor.name == spelling)
        })
    }

    pub(super) fn case_owner_name<'a>(
        &'a self,
        case: &CaseRef,
        forms: &'a [SurfaceForm],
    ) -> Option<&'a str> {
        self.constructor_at(forms, case)?;
        self.owner_name(&case.owner, forms)
    }

    /// Returns the payload field count for a case handle from this local unit.
    pub(super) fn case_field_count(&self, case: &CaseRef, forms: &[SurfaceForm]) -> Option<usize> {
        self.constructor_at(forms, case)
            .map(|constructor| constructor.fields.len())
    }

    pub(super) fn case_field_names(
        &self,
        case: &CaseRef,
        forms: &[SurfaceForm],
    ) -> Option<Vec<String>> {
        self.constructor_at(forms, case).map(|constructor| {
            constructor
                .fields
                .iter()
                .map(|field| field.name.clone())
                .collect()
        })
    }

    pub(super) fn case_name<'a>(
        &'a self,
        case: &CaseRef,
        forms: &'a [SurfaceForm],
    ) -> Option<&'a str> {
        self.constructor_at(forms, case)
            .map(|constructor| constructor.name.as_str())
    }

    pub(super) fn owner_source_ordinal(&self, owner: &OwnerRef) -> Option<usize> {
        if !Arc::ptr_eq(&self.unit, &owner.unit) {
            return None;
        }
        let declaration = self.declarations.get(&owner.declaration)?;
        (declaration.owner == *owner).then_some(declaration.source_ordinal)
    }

    pub(super) fn owner_is_inline_export(&self, owner: &OwnerRef, forms: &[SurfaceForm]) -> bool {
        self.owner_source_ordinal(owner)
            .and_then(|ordinal| self.declaration_at_forms(forms, ordinal))
            .is_some_and(|declaration| declaration.inline_export)
    }

    /// Mark one exact private declaration as using qualified construction.
    /// The handle must originate from this unit's lexical owner walk.
    pub(super) fn activate_private_owner(
        &mut self,
        owner: &OwnerRef,
        forms: &[SurfaceForm],
    ) -> bool {
        if !Arc::ptr_eq(&self.unit, &owner.unit) {
            return false;
        }
        let Some(declaration) = self.declarations.get(&owner.declaration) else {
            return false;
        };
        if declaration.owner != *owner
            || self
                .declaration_at_forms(forms, declaration.source_ordinal)
                .is_none_or(|view| view.inline_export)
        {
            return false;
        }
        self.active_declarations.insert(owner.declaration.clone())
    }

    /// Select one exact private owner for the frozen-outer producer profile.
    pub(super) fn activate_frozen_outer_owner(
        &mut self,
        owner: &OwnerRef,
        forms: &[SurfaceForm],
    ) -> bool {
        if !Arc::ptr_eq(&self.unit, &owner.unit)
            || self
                .declarations
                .get(&owner.declaration)
                .is_none_or(|declaration| {
                    declaration.owner != *owner
                        || self
                            .declaration_at_forms(forms, declaration.source_ordinal)
                            .is_none_or(|view| view.inline_export)
                })
        {
            return false;
        }
        self.activate_private_owner(owner, forms);
        self.frozen_outer_declarations
            .insert(owner.declaration.clone());
        true
    }

    pub(super) fn is_frozen_outer_at(&self, source_ordinal: usize) -> bool {
        self.by_ordinal
            .get(&source_ordinal)
            .is_some_and(|id| self.frozen_outer_declarations.contains(id))
    }

    /// Mark local declarations without changing their flat or qualified identity.
    pub(super) fn freeze_local_cases(&mut self) {
        self.frozen_outer_declarations.extend(
            self.by_ordinal
                .iter()
                .filter(|(ordinal, _)| !self.external_forms.contains_key(ordinal))
                .map(|(_, id)| id.clone()),
        );
    }

    pub(super) fn mark_public_export(&mut self, owner: &OwnerRef) -> bool {
        if !Arc::ptr_eq(&self.unit, &owner.unit)
            || self
                .declarations
                .get(&owner.declaration)
                .is_none_or(|declaration| declaration.owner != *owner)
        {
            return false;
        }
        self.public_exports.insert(owner.declaration.clone());
        self.active_declarations.insert(owner.declaration.clone())
    }

    pub(super) fn is_public_export_at(&self, source_ordinal: usize) -> bool {
        self.declaration_at(source_ordinal)
            .is_some_and(|declaration| self.public_exports.contains(&declaration.owner.declaration))
    }

    pub(super) fn has_inactive_case_provider(&self, name: &str, forms: &[SurfaceForm]) -> bool {
        self.declarations.iter().any(|(id, declaration)| {
            !self.active_declarations.contains(id)
                && declaration
                    .constructor_refs
                    .iter()
                    .any(|case| self.case_name(case, forms) == Some(name))
        })
    }

    pub(super) fn is_active_at(&self, source_ordinal: usize) -> bool {
        self.by_ordinal
            .get(&source_ordinal)
            .is_some_and(|id| self.active_declarations.contains(id))
    }

    pub(super) fn is_generic_at(&self, source_ordinal: usize) -> bool {
        let Some(owner) = self.owner_at(source_ordinal) else {
            return false;
        };
        self.generic_graph.as_ref().is_some_and(|graph| {
            graph
                .owners
                .iter()
                .any(|generic| generic.owner == owner && !generic.parameter_names.is_empty())
        })
    }

    pub(super) fn owner_name<'a>(
        &'a self,
        owner: &OwnerRef,
        forms: &'a [SurfaceForm],
    ) -> Option<&'a str> {
        if !Arc::ptr_eq(&self.unit, &owner.unit) {
            return None;
        }
        let declaration = self.declarations.get(&owner.declaration)?;
        if declaration.owner != *owner {
            return None;
        }
        self.declaration_at_forms(forms, declaration.source_ordinal)
            .map(|view| view.name)
    }

    fn constructor_at<'a>(
        &'a self,
        forms: &'a [SurfaceForm],
        case_ref: &CaseRef,
    ) -> Option<&'a Constructor> {
        let declaration = self.declarations.get(&case_ref.owner.declaration)?;
        if !Arc::ptr_eq(&self.unit, &case_ref.owner.unit) || declaration.owner != case_ref.owner {
            return None;
        }
        let declaration_view = direct_type(self.form_at(forms, declaration.source_ordinal)?)?;
        let constructor = declaration_view
            .constructors
            .get(case_ref.constructor_index)?;
        (CaseKey(to_js_identifier(&constructor.name)) == case_ref.key).then_some(constructor)
    }

    pub(super) fn declaration_at_forms<'a>(
        &'a self,
        forms: &'a [SurfaceForm],
        source_ordinal: usize,
    ) -> Option<TypeDeclaration<'a>> {
        let declaration = self.declaration_at(source_ordinal)?;
        let view = direct_type(self.form_at(forms, declaration.source_ordinal)?)?;
        (self.external_forms.contains_key(&source_ordinal)
            || DeclarationId(to_js_identifier(view.name)) == declaration.owner.declaration)
            .then_some(view)
    }

    fn form_at<'a>(&'a self, forms: &'a [SurfaceForm], ordinal: usize) -> Option<&'a SurfaceForm> {
        self.external_forms
            .get(&ordinal)
            .or_else(|| forms.get(ordinal))
    }

    pub(super) fn graph_owner(&self, owner: &crate::type_interfaces::OwnerRef) -> Option<OwnerRef> {
        self.graph_owners.get(owner).cloned()
    }

    pub(super) fn source_owner_name<'a>(
        &'a self,
        owner: &OwnerRef,
        forms: &'a [SurfaceForm],
    ) -> Option<&'a str> {
        if let Some(binding) = self.imported.iter().find(|binding| binding.owner == *owner) {
            return Some(&binding.local);
        }
        self.owner_name(owner, forms)
    }

    pub(super) fn external_field_owner(
        &self,
        ordinal: usize,
        case: usize,
        field: usize,
    ) -> Option<&OwnerRef> {
        self.external_fields.get(&(ordinal, case, field))
    }

    pub(super) fn inaccessible_guard_field(
        &self,
        owner: &OwnerRef,
        forms: &[SurfaceForm],
    ) -> Option<String> {
        let ordinal = self.owner_source_ordinal(owner)?;
        if !self.is_external(ordinal) {
            return None;
        }
        let declaration = self.declaration_at_forms(forms, ordinal)?;
        for (case, constructor) in declaration.constructors.iter().enumerate() {
            for field in 0..constructor.fields.len() {
                let Some(target) = self.external_field_owner(ordinal, case, field) else {
                    continue;
                };
                let Some(target_ordinal) = self.owner_source_ordinal(target) else {
                    continue;
                };
                if self.is_external(target_ordinal)
                    && !self.imported.iter().any(|binding| binding.owner == *target)
                {
                    return self.owner_name(target, forms).map(str::to_owned);
                }
            }
        }
        None
    }

    pub(super) fn is_external(&self, ordinal: usize) -> bool {
        self.external_forms.contains_key(&ordinal)
    }

    pub(super) fn imported(&self) -> &[ImportedOwner] {
        &self.imported
    }
    pub(super) fn current_exports(&self) -> &[crate::type_interfaces::Export] {
        &self.current_exports
    }
    pub(super) fn external_ordinals(&self) -> impl Iterator<Item = usize> + '_ {
        self.external_forms.keys().copied()
    }
    pub(super) fn has_graph(&self) -> bool {
        !self.graph_owners.is_empty() || !self.imported.is_empty()
    }
    pub(super) fn match_owner_key(&self, owner: &OwnerRef) -> Option<String> {
        self.owner_source_ordinal(owner)
            .map(|ordinal| format!("\0owner:{ordinal}"))
    }

    pub(super) fn match_registry(
        &self,
        registry: &super::type_registry::TypeRegistry,
        forms: &[SurfaceForm],
    ) -> super::type_registry::TypeRegistry {
        let mut result = registry.clone();
        for declaration in self.declarations.values() {
            let Some(mut ty) = self.type_def_at(forms, declaration.source_ordinal) else {
                continue;
            };
            let Some(key) = self.match_owner_key(&declaration.owner) else {
                continue;
            };
            ty.name = key.clone();
            for case in &mut ty.constructors {
                case.name = to_js_identifier(&case.name);
                case.owning_type = key.clone();
            }
            result.insert_match_type(ty);
        }
        result
    }

    pub(super) fn install_imports(
        &mut self,
        graph: &crate::type_interfaces::TypeGraph,
        forms: &[SurfaceForm],
    ) -> Vec<Diagnostic> {
        use crate::ast::sexpr::SExpr;
        let mut diagnostics = Vec::new();
        for form in forms {
            let SurfaceForm::KernelPassthrough { raw, .. } = form else {
                continue;
            };
            let Some(parts) = raw.as_list() else { continue };
            if parts.first().and_then(SExpr::as_form_head) != Some("import") {
                continue;
            }
            if crate::fp::reserved_import(raw) && crate::fp::import_bindings(raw).is_some() {
                continue;
            }
            let Some(SExpr::String {
                value: specifier, ..
            }) = parts.get(1)
            else {
                continue;
            };
            let target = match graph.import_target(specifier) {
                Ok(target) => target,
                Err(error) => {
                    diagnostics.push(Diagnostic {
                        severity: Severity::Error,
                        message: error.to_string(),
                        span: raw.span(),
                        suggestion: None,
                    });
                    continue;
                }
            };
            let specs = parts
                .get(2)
                .and_then(SExpr::as_list)
                .or_else(|| parts.get(3).and_then(SExpr::as_list));
            let Some(specs) = specs else { continue };
            for spec in specs {
                let (original, local) = if let Some(alias) = spec.as_list() {
                    if alias.first().and_then(SExpr::as_atom) != Some("alias") {
                        continue;
                    }
                    (
                        alias.get(1).and_then(SExpr::as_atom),
                        alias.get(2).and_then(SExpr::as_atom),
                    )
                } else {
                    (spec.as_atom(), spec.as_atom())
                };
                let (Some(original), Some(local)) = (original, local) else {
                    continue;
                };
                let normalized = crate::codegen::names::emitted_identifier_key(original);
                let Some(export) = target
                    .exports
                    .iter()
                    .find(|e| crate::codegen::names::emitted_identifier_key(&e.name) == normalized)
                else {
                    // Ordinary named imports remain ordinary values.
                    continue;
                };
                let Some(owner) = self.graph_owner(&export.owner_ref) else {
                    continue;
                };
                self.imported.push(ImportedOwner {
                    local: local.to_owned(),
                    specifier: specifier.clone(),
                    export: export.clone(),
                    owner,
                });
            }
        }
        diagnostics
    }

    /// Project validated external definitions into private, non-emitted locators.
    /// A single locator is allocated per original OwnerRef, including private
    /// definitions referenced by exported fields.
    pub(super) fn install_graph(
        &mut self,
        graph: &crate::type_interfaces::TypeGraph,
        forms: &[SurfaceForm],
    ) -> Vec<Diagnostic> {
        use crate::ast::surface::{TypeAnnotation, TypeReference, TypedParam};
        use crate::type_interfaces::FieldType;
        let mut diagnostics = Vec::new();
        if let Some(current) = graph.module(graph.current_module_id()) {
            self.current_exports = current.exports.clone();
        }
        let span = Span::default();
        for module in graph.modules() {
            for definition in &module.type_definitions {
                if module.module_id == graph.current_module_id() {
                    let local = (0..forms.len()).find_map(|ordinal| {
                        let view = self.declaration_at_forms(forms, ordinal)?;
                        (view.name == definition.name)
                            .then(|| self.owner_at(ordinal))
                            .flatten()
                    });
                    if let Some(local) = local {
                        self.graph_owners
                            .insert(definition.owner_ref.clone(), local);
                    } else {
                        diagnostics.push(Diagnostic {
                            severity: Severity::Error,
                            message: format!(
                                "typeInterfaces: current module has no source declaration {:?}",
                                definition.name
                            ),
                            span,
                            suggestion: None,
                        });
                    }
                    continue;
                }
                let ordinal = forms.len() + self.external_forms.len();
                let id = DeclarationId(format!("\0external:{}", self.external_forms.len()));
                let owner = OwnerRef {
                    unit: Arc::clone(&self.unit),
                    declaration: id.clone(),
                };
                let constructors: Vec<Constructor> = definition
                    .cases
                    .iter()
                    .map(|case| {
                        let fields = case
                            .fields
                            .iter()
                            .map(|field| {
                                let name = match &field.ty {
                                    FieldType::Builtin { keyword } => keyword.clone(),
                                    FieldType::Adt { owner_ref } => graph
                                        .definition(owner_ref)
                                        .map_or_else(|| "any".into(), |d| d.name.clone()),
                                };
                                TypedParam {
                                    type_ann: TypeAnnotation::new(name, span),
                                    name: field.name.clone(),
                                    name_span: span,
                                    default_value: None,
                                    is_rest: false,
                                }
                            })
                            .collect::<Vec<_>>();
                        let field_types = fields
                            .iter()
                            .map(|field| TypeReference {
                                name: field.type_ann.name.clone(),
                                name_span: span,
                                span,
                                is_application: false,
                                arguments: Vec::new(),
                            })
                            .collect();
                        Constructor {
                            name: case.name.clone(),
                            name_span: span,
                            fields,
                            field_types,
                            span,
                        }
                    })
                    .collect::<Vec<_>>();
                let constructor_refs = constructors
                    .iter()
                    .enumerate()
                    .map(|(constructor_index, constructor)| CaseRef {
                        owner: owner.clone(),
                        key: CaseKey(to_js_identifier(&constructor.name)),
                        constructor_index,
                    })
                    .collect();
                self.external_forms.insert(
                    ordinal,
                    SurfaceForm::Type {
                        name: definition.name.clone(),
                        name_span: span,
                        parameters: Vec::new(),
                        constructors,
                        implements: Vec::new(),
                        span,
                    },
                );
                self.by_ordinal.insert(ordinal, id.clone());
                self.declarations.insert(
                    id,
                    LocalDeclaration {
                        owner: owner.clone(),
                        source_ordinal: ordinal,
                        constructor_refs,
                    },
                );
                self.graph_owners
                    .insert(definition.owner_ref.clone(), owner);
            }
        }
        for module in graph.modules() {
            for definition in &module.type_definitions {
                let Some(owner) = self.graph_owners.get(&definition.owner_ref) else {
                    continue;
                };
                let Some(ordinal) = self.owner_source_ordinal(owner) else {
                    continue;
                };
                if !self.is_external(ordinal) {
                    continue;
                }
                for (case, constructor) in definition.cases.iter().enumerate() {
                    for (field, value) in constructor.fields.iter().enumerate() {
                        if let FieldType::Adt { owner_ref } = &value.ty
                            && let Some(target) = self.graph_owners.get(owner_ref)
                        {
                            self.external_fields
                                .insert((ordinal, case, field), target.clone());
                        }
                    }
                }
            }
        }
        diagnostics
    }

    pub(super) fn type_def_at(
        &self,
        forms: &[SurfaceForm],
        source_ordinal: usize,
    ) -> Option<super::type_registry::TypeDef> {
        let declaration = self.declaration_at(source_ordinal)?;
        let view = self.declaration_at_forms(forms, source_ordinal)?;
        let constructor_defs = declaration
            .constructor_refs
            .iter()
            .map(|case_ref| {
                let constructor = self.constructor_at(forms, case_ref)?;
                Some(super::type_registry::ConstructorDef {
                    name: constructor.name.clone(),
                    fields: constructor
                        .fields
                        .iter()
                        .map(|field| super::type_registry::FieldDef {
                            name: field.name.clone(),
                            type_keyword: field.type_ann.name.clone(),
                        })
                        .collect(),
                    owning_type: view.name.to_string(),
                    span: constructor.span,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        Some(super::type_registry::TypeDef {
            name: view.name.to_string(),
            module_path: None,
            constructors: constructor_defs,
            is_blessed: false,
            span: view.span,
        })
    }

    #[cfg(test)]
    fn test_owner(&self, source_ordinal: usize) -> Option<OwnerRef> {
        self.declaration_at(source_ordinal)
            .map(|decl| decl.owner.clone())
    }

    #[cfg(test)]
    fn test_case(&self, source_ordinal: usize, index: usize) -> Option<CaseRef> {
        self.declaration_at(source_ordinal)?
            .constructor_refs
            .get(index)
            .cloned()
    }

    #[cfg(test)]
    fn test_resolve_case<'a>(
        &'a self,
        forms: &'a [SurfaceForm],
        case: &CaseRef,
    ) -> Option<&'a Constructor> {
        self.constructor_at(forms, case)
    }
}

pub(super) fn direct_type(form: &SurfaceForm) -> Option<TypeDeclaration<'_>> {
    let (declaration, inline_export) = match form {
        SurfaceForm::Type { .. } => (form, false),
        SurfaceForm::Export { inner, .. } => (inner.as_ref(), true),
        _ => return None,
    };
    match declaration {
        SurfaceForm::Type {
            name,
            name_span,
            parameters,
            constructors,
            span,
            ..
        } => Some(TypeDeclaration {
            name,
            name_span: *name_span,
            parameters,
            span: *span,
            constructors,
            inline_export,
        }),
        _ => None,
    }
}

fn collision(kind: &str, name: &str, span: Span, suggestion: String) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        message: format!("duplicate normalized {kind} key for `{name}`"),
        span,
        suggestion: Some(suggestion),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn classified(source: &str) -> Vec<SurfaceForm> {
        let parsed = crate::reader::read(source).expect("fixture parses");
        let resolved = crate::resolver::resolve(&parsed);
        crate::classifier::classify(&resolved).expect("fixture classifies")
    }

    fn prepare(forms: &[SurfaceForm]) -> (LocalTypes, Vec<Diagnostic>) {
        let mut local = LocalTypes::default();
        let mut diagnostics = Vec::new();
        for (ordinal, form) in forms.iter().enumerate() {
            if let Some(declaration) = direct_type(form)
                && let Err(mut errors) = local.register(declaration, ordinal)
            {
                diagnostics.append(&mut errors);
            }
        }
        (local, diagnostics)
    }

    #[test]
    fn owner_and_case_handles_are_scoped_to_their_analyzed_unit() {
        let source = "(type Packet :constructors ((Packed :number size)))\n\
                      (type Other :constructors ((OtherCase :string value)))\n\
                      (bind Alias Packet)\n\
                      (bind :Alias item (Packed 41))";
        let first_forms = classified(source);
        let second_forms = classified(source);
        let analyzed_first = crate::analysis::analyze(first_forms).expect("first unit analyzes");
        let analyzed_second = crate::analysis::analyze(second_forms).expect("second unit analyzes");

        let owner = analyzed_first
            .local_types
            .test_owner(0)
            .expect("analyzed first owner");
        let other_owner = analyzed_first
            .local_types
            .test_owner(1)
            .expect("second local owner is registered");
        let captured_alias_owner = analyzed_first
            .lexical_owners
            .module_binding_owner(crate::analysis::lexical_owners::ModuleBindingLocator {
                source_ordinal: 3,
                pair: 0,
            })
            .expect("module binding annotation captures its visible alias");
        assert_eq!(
            analyzed_first.captured_module_binding_type_name(3, 0),
            Some("Packet")
        );
        let cloned_owner = owner.clone();
        let foreign_owner = analyzed_second
            .local_types
            .test_owner(0)
            .expect("analyzed second owner");
        assert_eq!(owner, cloned_owner);
        assert_ne!(owner, foreign_owner);

        let case = analyzed_first
            .local_types
            .test_case(0, 0)
            .expect("analyzed first case");
        assert_eq!(
            analyzed_first.type_registry().local_case("Packed"),
            Some(&case),
            "the registry's admitted spelling carries its original local case"
        );
        assert_eq!(captured_alias_owner, &case.owner);
        assert_ne!(captured_alias_owner, &other_owner);
        assert_eq!(
            analyzed_first
                .local_types
                .case_owner_name(&case, analyzed_first.forms()),
            Some("Packet"),
            "the admitted case validates and resolves through its owning forms"
        );
        let other_case = analyzed_first
            .local_types
            .test_case(1, 0)
            .expect("second owner case");
        assert_ne!(case.owner, other_case.owner);
        assert_eq!(
            analyzed_first
                .local_types
                .case_owner_name(&other_case, analyzed_first.forms()),
            Some("Other")
        );
        let cloned_case = case.clone();
        let foreign_case = analyzed_second
            .local_types
            .test_case(0, 0)
            .expect("analyzed second case");
        assert_eq!(
            analyzed_second.type_registry().local_case("Packed"),
            Some(&foreign_case),
            "each unit's registry carries only its own case"
        );
        assert_eq!(case, cloned_case);
        assert_ne!(case, foreign_case);

        let moved_first = analyzed_first;
        assert_eq!(cloned_case.owner, cloned_owner);
        let first_payload = moved_first
            .local_types
            .constructor_at(moved_first.forms(), &cloned_case)
            .expect("cloned first case resolves after moving its unit");
        assert_eq!(first_payload.name, "Packed");
        assert_eq!(first_payload.fields[0].name, "size");
        assert_eq!(first_payload.fields[0].type_ann.name, "number");

        let second_payload = analyzed_second
            .local_types
            .constructor_at(analyzed_second.forms(), &foreign_case)
            .expect("second unit resolves its own case");
        assert_eq!(second_payload.name, "Packed");
        assert_eq!(second_payload.fields[0].name, "size");
        assert_eq!(second_payload.fields[0].type_ann.name, "number");

        assert!(
            moved_first
                .local_types
                .constructor_at(moved_first.forms(), &foreign_case)
                .is_none()
        );
        assert!(
            moved_first
                .local_types
                .case_owner_name(&foreign_case, moved_first.forms())
                .is_none()
        );
        assert!(
            analyzed_second
                .local_types
                .case_owner_name(&cloned_case, analyzed_second.forms())
                .is_none()
        );
        assert!(
            analyzed_second
                .local_types
                .constructor_at(analyzed_second.forms(), &cloned_case)
                .is_none()
        );

        let failed_attempt_forms = classified(
            "(type Packet :constructors ((Packed :number size))) (type Packet :constructors (Other))",
        );
        let (failed_attempt, diagnostics) = prepare(&failed_attempt_forms);
        assert!(!diagnostics.is_empty());
        assert!(failed_attempt.test_owner(1).is_none());
        let failure = crate::analysis::analyze(failed_attempt_forms)
            .expect_err("repeated owners fail actual analysis");
        assert!(
            failure
                .to_string()
                .contains("duplicate normalized type owner key")
        );

        let fresh_unit =
            crate::analysis::analyze(classified(source)).expect("fresh valid unit analyzes");
        let after_failure_owner = fresh_unit
            .local_types
            .test_owner(0)
            .expect("fresh analyzed owner");
        let after_failure_case = fresh_unit
            .local_types
            .test_case(0, 0)
            .expect("fresh analyzed case");
        assert_ne!(owner, after_failure_owner);
        assert_ne!(cloned_case, after_failure_case);
        let fresh_payload = fresh_unit
            .local_types
            .constructor_at(fresh_unit.forms(), &after_failure_case)
            .expect("fresh typed payload resolves");
        assert_eq!(fresh_payload.name, "Packed");
        assert_eq!(fresh_payload.fields[0].name, "size");
        assert_eq!(fresh_payload.fields[0].type_ann.name, "number");
        assert!(
            fresh_unit
                .local_types
                .constructor_at(fresh_unit.forms(), &cloned_case)
                .is_none()
        );
        let no_prelude_handles = crate::analysis::analyze(Vec::new()).expect("empty unit analyzes");
        assert!(no_prelude_handles.local_types.test_owner(0).is_none());
    }

    #[test]
    fn type_and_case_names_have_separate_local_keys() {
        let forms = classified("(type Packet :constructors ((Packet :number value)))");
        let (local, diagnostics) = prepare(&forms);
        assert!(diagnostics.is_empty());
        crate::analysis::analyze(forms.clone())
            .expect("owner and case names occupy distinct namespaces");
        let owner = local.test_owner(0).expect("owner is registered");
        let case = local.test_case(0, 0).expect("case is registered");
        assert_eq!(owner.declaration, case.owner.declaration);
        assert_eq!(case.key.0, "Packet");
    }

    #[test]
    fn duplicate_normalized_owner_and_case_keys_point_at_later_names() {
        let owner_forms =
            classified("(type Packet :constructors (First)) (type Packet :constructors (Second))");
        let (owners, owner_diagnostics) = prepare(&owner_forms);
        assert_eq!(owner_diagnostics.len(), 1);
        assert!(owner_diagnostics[0].message.contains("owner key"));
        assert_eq!(
            owner_diagnostics[0].span,
            direct_type(&owner_forms[1]).unwrap().name_span
        );
        assert!(owners.test_owner(1).is_none());

        let case_forms = classified("(type Packet :constructors (Red-blue RedBlue))");
        let (cases, case_diagnostics) = prepare(&case_forms);
        assert_eq!(case_diagnostics.len(), 1);
        assert!(case_diagnostics[0].message.contains("case key"));
        assert!(cases.test_owner(0).is_none());

        let normalized_owner_forms = classified(
            "(type lower-case :constructors (First)) (type lowerCase :constructors (Second))",
        );
        let (normalized_owners, normalized_diagnostics) = prepare(&normalized_owner_forms);
        assert_eq!(normalized_diagnostics.len(), 1);
        assert_eq!(
            normalized_diagnostics[0].span,
            direct_type(&normalized_owner_forms[1]).unwrap().name_span
        );
        assert!(normalized_owners.test_owner(1).is_none());

        let combined_forms = classified(
            "(type Packet :constructors (One)) (type Packet :constructors (Red-blue RedBlue))",
        );
        let (_, combined_diagnostics) = prepare(&combined_forms);
        assert_eq!(combined_diagnostics.len(), 2);
        assert_eq!(
            combined_diagnostics[0].span,
            direct_type(&combined_forms[1]).unwrap().name_span
        );
        assert!(combined_diagnostics[1].message.contains("case key"));
    }

    #[test]
    fn equal_short_cases_have_typed_owners_but_keep_flat_registry_rejection() {
        let forms =
            classified("(type First :constructors (Shared)) (type Second :constructors (Shared))");
        let (local, diagnostics) = prepare(&forms);
        assert!(diagnostics.is_empty());
        let first_case = local.test_case(0, 0).expect("first owner case");
        let second_case = local.test_case(1, 0).expect("second owner case");
        assert_ne!(first_case, second_case);
        assert!(local.test_resolve_case(&forms, &first_case).is_some());
        assert!(local.test_resolve_case(&forms, &second_case).is_some());

        let failure =
            crate::analysis::analyze(forms).expect_err("flat constructor namespace remains");
        assert!(
            failure
                .to_string()
                .contains("duplicate constructor 'Shared'")
        );
    }

    #[test]
    fn owner_relative_case_lookup_keeps_absence_and_unit_identity() {
        let source = "(type Packet :constructors ((Packed :number size)))\n\
                      (bind packet-alias Packet)\n\
                      (bind :packet-alias selected (Packed 41))";
        let first = crate::analysis::analyze(classified(source)).expect("first unit analyzes");
        let second = crate::analysis::analyze(classified(source)).expect("second unit analyzes");

        let owner = first
            .local_types
            .test_owner(0)
            .expect("owner is registered");
        let foreign_owner = second
            .local_types
            .test_owner(0)
            .expect("foreign owner is registered");
        let alias_owner = first
            .lexical_owners
            .module_binding_owner(crate::analysis::lexical_owners::ModuleBindingLocator {
                source_ordinal: 2,
                pair: 0,
            })
            .expect("real lexical preparation resolves the lowercase alias");
        assert_eq!(alias_owner, &owner);

        let packed = first
            .local_types
            .case_for_owner(alias_owner, "Packed", first.forms())
            .expect("declared case resolves under its owner");
        assert_eq!(
            packed,
            &first
                .local_types
                .test_case(0, 0)
                .expect("case is registered")
        );
        assert_eq!(
            first
                .local_types
                .case_for_owner(alias_owner, "Absent", first.forms()),
            None,
            "a known owner with an absent case remains a distinct probe"
        );
        assert_eq!(
            first
                .local_types
                .case_for_owner(&foreign_owner, "Packed", first.forms()),
            None,
            "a same-shaped handle from another analyzed unit is rejected"
        );
        assert_eq!(
            second
                .local_types
                .case_for_owner(&owner, "Packed", second.forms()),
            None,
            "foreign handles cannot resolve through the second unit"
        );

        // The compatibility registry deliberately retains its old flat view.
        assert_eq!(first.type_registry().local_case("Packed"), Some(packed));

        let aliased_spelling = crate::analysis::analyze(classified(
            "(type Packet :constructors ((Pack-ed :number size)))",
        ))
        .expect("hyphenated source case analyzes");
        let aliased_owner = aliased_spelling
            .local_types
            .test_owner(0)
            .expect("hyphenated source owner is registered");
        assert!(
            aliased_spelling
                .local_types
                .case_for_owner(&aliased_owner, "PackEd", aliased_spelling.forms())
                .is_none()
        );
    }
}
