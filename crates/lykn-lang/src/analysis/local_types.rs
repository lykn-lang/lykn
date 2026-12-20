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
    ast::surface::{Constructor, SurfaceForm},
    codegen::names::to_js_identifier,
    diagnostics::{Diagnostic, Severity},
    reader::source_loc::Span,
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct DeclarationId(String);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct CaseKey(String);

#[derive(Debug, Clone)]
pub(super) struct OwnerRef {
    unit: Arc<()>,
    declaration: DeclarationId,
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
}

impl Default for LocalTypes {
    fn default() -> Self {
        Self {
            unit: Arc::new(()),
            declarations: HashMap::new(),
            by_ordinal: HashMap::new(),
            active_declarations: HashSet::new(),
            public_exports: HashSet::new(),
        }
    }
}

impl LocalTypes {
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
        &self,
        forms: &'a [SurfaceForm],
        case_ref: &CaseRef,
    ) -> Option<&'a Constructor> {
        let declaration = self.declarations.get(&case_ref.owner.declaration)?;
        if !Arc::ptr_eq(&self.unit, &case_ref.owner.unit) || declaration.owner != case_ref.owner {
            return None;
        }
        let declaration_view = direct_type(forms.get(declaration.source_ordinal)?)?;
        let constructor = declaration_view
            .constructors
            .get(case_ref.constructor_index)?;
        (CaseKey(to_js_identifier(&constructor.name)) == case_ref.key).then_some(constructor)
    }

    pub(super) fn declaration_at_forms<'a>(
        &self,
        forms: &'a [SurfaceForm],
        source_ordinal: usize,
    ) -> Option<TypeDeclaration<'a>> {
        let declaration = self.declaration_at(source_ordinal)?;
        let view = direct_type(forms.get(declaration.source_ordinal)?)?;
        (DeclarationId(to_js_identifier(view.name)) == declaration.owner.declaration)
            .then_some(view)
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
        &self,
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
            constructors,
            span,
        } => Some(TypeDeclaration {
            name,
            name_span: *name_span,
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
        let source = "(type Packet (Packed :number size))\n\
                      (type Other (OtherCase :string value))\n\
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

        let failed_attempt_forms =
            classified("(type Packet (Packed :number size)) (type Packet Other)");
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
        let forms = classified("(type Packet (Packet :number value))");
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
        let owner_forms = classified("(type Packet First) (type Packet Second)");
        let (owners, owner_diagnostics) = prepare(&owner_forms);
        assert_eq!(owner_diagnostics.len(), 1);
        assert!(owner_diagnostics[0].message.contains("owner key"));
        assert_eq!(
            owner_diagnostics[0].span,
            direct_type(&owner_forms[1]).unwrap().name_span
        );
        assert!(owners.test_owner(1).is_none());

        let case_forms = classified("(type Packet Red-blue RedBlue)");
        let (cases, case_diagnostics) = prepare(&case_forms);
        assert_eq!(case_diagnostics.len(), 1);
        assert!(case_diagnostics[0].message.contains("case key"));
        assert!(cases.test_owner(0).is_none());

        let normalized_owner_forms = classified("(type lower-case First) (type lowerCase Second)");
        let (normalized_owners, normalized_diagnostics) = prepare(&normalized_owner_forms);
        assert_eq!(normalized_diagnostics.len(), 1);
        assert_eq!(
            normalized_diagnostics[0].span,
            direct_type(&normalized_owner_forms[1]).unwrap().name_span
        );
        assert!(normalized_owners.test_owner(1).is_none());

        let combined_forms = classified("(type Packet One) (type Packet Red-blue RedBlue)");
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
        let forms = classified("(type First Shared) (type Second Shared)");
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
        let source = "(type Packet (Packed :number size))\n\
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

        let aliased_spelling =
            crate::analysis::analyze(classified("(type Packet (Pack-ed :number size))"))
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
