use std::collections::HashMap;

use crate::{
    ast::{sexpr::SExpr, surface::SurfaceForm},
    binding::{BindingKind, binding_names_in_pattern},
    resolver,
};

use super::{
    BuiltinDtsType,
    local_types::{LocalTypes, OwnerRef},
};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(super) struct FieldLocator {
    pub(super) source_ordinal: usize,
    pub(super) constructor_index: usize,
    pub(super) field_index: usize,
}

#[derive(Debug)]
pub(super) struct LexicalOwners {
    fields: HashMap<FieldLocator, OwnerRef>,
    forward_owners: HashMap<String, OwnerRef>,
    visible: HashMap<String, Option<OwnerRef>>,
}

#[derive(Debug, Default)]
pub(super) struct OwnerFacts {
    fields: HashMap<FieldLocator, OwnerRef>,
}

impl LexicalOwners {
    pub(super) fn new(forward_owners: HashMap<String, OwnerRef>) -> Self {
        Self {
            fields: HashMap::new(),
            forward_owners,
            visible: HashMap::new(),
        }
    }

    pub(super) fn observe_form(
        &mut self,
        forms: &[SurfaceForm],
        source_ordinal: usize,
        form: &SurfaceForm,
        local_types: &LocalTypes,
    ) {
        if let Some(declaration) = local_types.declaration_at_forms(forms, source_ordinal) {
            for (constructor_index, constructor) in declaration.constructors.iter().enumerate() {
                for (field_index, field) in constructor.fields.iter().enumerate() {
                    if BuiltinDtsType::parse(&field.type_ann.name).is_some() {
                        continue;
                    }
                    if let Some(owner) =
                        lookup_owner(&field.type_ann.name, &self.visible, &self.forward_owners)
                    {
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
            if let Some(owner) = self.forward_owners.get(declaration.name).cloned() {
                self.visible
                    .insert(declaration.name.to_string(), Some(owner));
            }
        } else {
            collect_visible_bindings(form, true, &self.forward_owners, &mut self.visible);
        }
    }

    pub(super) fn finish(self) -> OwnerFacts {
        OwnerFacts {
            fields: self.fields,
        }
    }
}

impl OwnerFacts {
    pub(super) fn field_owner(&self, locator: FieldLocator) -> Option<&OwnerRef> {
        self.fields.get(&locator)
    }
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

fn collect_visible_bindings(
    form: &SurfaceForm,
    aliases_allowed: bool,
    forward_owners: &HashMap<String, OwnerRef>,
    visible: &mut HashMap<String, Option<OwnerRef>>,
) {
    match form {
        SurfaceForm::Bind { name, value, .. } => {
            let owner = aliases_allowed
                .then(|| alias_owner(name, value, visible, forward_owners))
                .flatten();
            introduce_pattern(name, owner, visible);
        }
        SurfaceForm::BindGroup { bindings, .. } => {
            for binding in bindings {
                introduce_pattern(
                    &binding.name,
                    aliases_allowed
                        .then(|| {
                            alias_owner(&binding.name, &binding.value, visible, forward_owners)
                        })
                        .flatten(),
                    visible,
                );
            }
        }
        SurfaceForm::Func { name, .. } | SurfaceForm::Genfunc { name, .. } => {
            visible.insert(name.clone(), None);
        }
        SurfaceForm::Class { name, .. } => {
            if let Some(name) = name.as_atom() {
                visible.insert(name.to_string(), None);
            }
        }
        SurfaceForm::Async { inner, .. } => {
            collect_visible_bindings(inner, false, forward_owners, visible);
        }
        SurfaceForm::Export { inner, .. } => {
            let inline_bind = matches!(
                inner.as_ref(),
                SurfaceForm::Bind { .. } | SurfaceForm::BindGroup { .. }
            );
            collect_visible_bindings(
                inner,
                aliases_allowed && inline_bind,
                forward_owners,
                visible,
            );
        }
        SurfaceForm::KernelPassthrough { raw, .. } => {
            for site in
                resolver::enclosing_declaration_sites_if(raw, &|name| visible.contains_key(name))
            {
                visible.insert(site.name, None);
            }
        }
        _ => {}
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
    fn scalar_alias_captures_the_same_unit_owner_used_by_dts() {
        let unit = analyzed(
            "(type Label Missing)\n(bind Alias Label)\n(export (type Envelope (Wrapped :Alias item) (Builtin :string text)))",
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
            "(bind direct Label chain direct)\n(export (type Envelope (Wrapped :chain item) (Raw :Chain other)))\n(export (type Label (Missing)))",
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
            "(bind alias Label)\n(export (type Early (Before :alias item)))\n(bind alias (obj :value 5))\n(export (type Late (After :alias item)))\n(type Label Missing)\n(bind member Label:Missing index Label[0] dynamic (get Label \"Missing\"))\n(export (type Other (Member :member a) (Index :index b) (Computed :dynamic c)))",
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
            "(type Label Missing)\n(export (bind Alias Label))\n(export (type Envelope (Wrapped :Alias item)))",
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
            "(import \"./other.js\" (Label))\n(bind Alias Label)\n(export (type Envelope (Wrapped :Alias item)))\n(type Label Missing)",
        );
        let imported_field = FieldLocator {
            source_ordinal: 2,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(imported.lexical_owners.field_owner(imported_field), None);

        let raw = analyzed(
            "(const Alias Label)\n(export (type Envelope (Wrapped :Alias item)))\n(type Label Missing)",
        );
        let raw_field = FieldLocator {
            source_ordinal: 1,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(raw.lexical_owners.field_owner(raw_field), None);

        let ordinary = analyzed(
            "(bind Label (obj :value 5))\n(bind Alias Label)\n(export (type Envelope (Wrapped :Alias item)))\n(type Label Missing)",
        );
        let ordinary_field = FieldLocator {
            source_ordinal: 2,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(ordinary.lexical_owners.field_owner(ordinary_field), None);

        let late_alias = analyzed(
            "(bind Alias Later)\n(export (type Envelope (Wrapped :Alias item)))\n(bind Later Label)\n(type Label Missing)",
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
        let source = "(macro make-alias (name target) `(bind ,name ,target))\n(type Label Missing)\n(make-alias alias Label)\n(export (type Envelope (Wrapped :alias item)))";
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
}
