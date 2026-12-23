//! Explicit, in-memory v1 nominal type interfaces. No module loading occurs here.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Deserializer};
use thiserror::Error;

use crate::codegen::names::{emitted_identifier_key, emitted_text_identifier_key};

// The versioned reader is kept internal until compiler activation can bind
// producer evidence to the actual build in a later slice.
#[allow(dead_code)]
pub(crate) mod versioned;

/// An original declaration in a logical module instance.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnerRef {
    pub module_id: String,
    pub declaration_id: String,
}

/// A case of an original declaration, identified by its normalized property name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CaseRef {
    pub owner: OwnerRef,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TypeInterfaces {
    schema: String,
    version: u32,
    runtime_abi: String,
    current_module_id: String,
    modules: Vec<Module>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Module {
    pub module_id: String,
    pub imports: Vec<Import>,
    pub type_definitions: Vec<Definition>,
    pub exports: Vec<Export>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Import {
    pub specifier: String,
    pub target_module_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Definition {
    pub owner_ref: OwnerRef,
    pub name: String,
    pub visibility: Visibility,
    pub cases: Vec<Case>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    Public,
    Private,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub name: String,
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: FieldType,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum FieldType {
    Builtin {
        keyword: String,
    },
    Adt {
        #[serde(rename = "ownerRef")]
        owner_ref: OwnerRef,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Export {
    pub name: String,
    pub owner_ref: OwnerRef,
    pub namespace_export: String,
    pub owner_token_export: String,
    #[serde(deserialize_with = "unique_map")]
    pub case_exports: BTreeMap<String, String>,
}

fn unique_map<'de, D>(deserializer: D) -> Result<BTreeMap<String, String>, D::Error>
where
    D: Deserializer<'de>,
{
    use serde::de::{Error, MapAccess, Visitor};
    use std::fmt;
    struct Unique;
    impl<'de> Visitor<'de> for Unique {
        type Value = BTreeMap<String, String>;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a map with unique keys")
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut result = BTreeMap::new();
            while let Some((key, value)) = map.next_entry::<String, String>()? {
                if result.insert(key.clone(), value).is_some() {
                    return Err(A::Error::custom(format!("duplicate key {key:?}")));
                }
            }
            Ok(result)
        }
    }
    deserializer.deserialize_map(Unique)
}

/// Malformed or inconsistent explicit interface input.
#[derive(Debug, Error)]
pub enum InterfaceError {
    #[error("typeInterfaces: {0}")]
    Invalid(String),
    #[error("typeInterfaces: {0}")]
    Decode(#[from] serde_json::Error),
}

/// Validated graph. All lookups refer to original definitions and boundary exports.
#[derive(Debug, Clone)]
pub struct TypeGraph {
    current: String,
    modules: BTreeMap<String, Module>,
    definitions: BTreeMap<OwnerRef, Definition>,
}

fn invalid(message: impl Into<String>) -> InterfaceError {
    InterfaceError::Invalid(message.into())
}

fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}

fn identifier(value: &str) -> bool {
    // ECMAScript IdentifierName, matching the Public reader's Unicode properties.
    use icu_properties::{
        CodePointSetData,
        props::{IdContinue, IdStart},
    };
    let start = CodePointSetData::new::<IdStart>();
    let continuation = CodePointSetData::new::<IdContinue>();
    let mut chars = value.chars();
    chars
        .next()
        .is_some_and(|c| matches!(c, '_' | '$') || start.contains(c))
        && chars.all(|c| matches!(c, '$' | '\u{200c}' | '\u{200d}') || continuation.contains(c))
}

fn owner_label(owner: &OwnerRef) -> String {
    format!("{}/{}", owner.module_id, owner.declaration_id)
}

impl TypeGraph {
    /// Build the nominal locator table used by the existing emitter. The
    /// validated v2 graph remains the authority for applications and fields.
    /// This table is never serialized or accepted as a producer interface.
    pub(crate) fn for_nominal_lowering(graph: &versioned::InterfaceGraph) -> Self {
        use versioned::{BoundaryExport, Type};
        let mut modules = BTreeMap::new();
        let mut definitions = BTreeMap::new();
        for module in graph.modules() {
            let mut types = Vec::new();
            for owner in &module.type_definitions {
                let cases = owner
                    .cases
                    .iter()
                    .map(|case| Case {
                        name: case.name.clone(),
                        fields: case
                            .fields
                            .iter()
                            .map(|field| Field {
                                name: field.name.clone(),
                                // The runtime guard checks the outer owner only.
                                // Applied arguments remain in the v2 checker.
                                ty: match &field.ty {
                                    Type::Owner(owner_ref, _) => FieldType::Adt {
                                        owner_ref: owner_ref.clone(),
                                    },
                                    Type::Builtin(keyword) => FieldType::Builtin {
                                        keyword: keyword.clone(),
                                    },
                                    Type::Param(_) | Type::Function(..) => FieldType::Builtin {
                                        keyword: "any".into(),
                                    },
                                },
                            })
                            .collect(),
                    })
                    .collect();
                let definition = Definition {
                    owner_ref: owner.owner_ref.clone(),
                    name: owner.name.clone(),
                    visibility: owner.visibility,
                    cases,
                };
                definitions.insert(owner.owner_ref.clone(), definition.clone());
                types.push(definition);
            }
            let exports = module
                .exports
                .iter()
                .filter_map(|export| match export {
                    BoundaryExport::Owner(owner) => Some(owner.clone()),
                    BoundaryExport::Callable(_) => None,
                })
                .collect();
            modules.insert(
                module.module_id.clone(),
                Module {
                    module_id: module.module_id.clone(),
                    imports: module.imports.clone(),
                    type_definitions: types,
                    exports,
                },
            );
        }
        Self {
            current: graph.current_module_id().to_owned(),
            modules,
            definitions,
        }
    }

    /// Decode and validate the exact v1 schema. Validation is deterministic and performs no I/O.
    pub fn from_json(json: &str) -> Result<Self, InterfaceError> {
        let input: TypeInterfaces = serde_json::from_str(json)?;
        Self::validate(input)
    }

    /// Validate a deserialized interface.
    pub fn validate(input: TypeInterfaces) -> Result<Self, InterfaceError> {
        if input.schema != "lykn.type-interfaces"
            || input.version != 1
            || input.runtime_abi != "lykn.adt.v1"
        {
            return Err(invalid(
                "expected lykn.type-interfaces v1 with runtimeAbi lykn.adt.v1",
            ));
        }
        if !nonempty(&input.current_module_id) {
            return Err(invalid("currentModuleId must be non-empty"));
        }
        let mut modules = BTreeMap::new();
        for module in input.modules {
            if !nonempty(&module.module_id) || modules.contains_key(&module.module_id) {
                return Err(invalid(format!(
                    "invalid or duplicate module {:?}",
                    module.module_id
                )));
            }
            modules.insert(module.module_id.clone(), module);
        }
        if !modules.contains_key(&input.current_module_id) {
            return Err(invalid(format!(
                "currentModuleId {:?} has no module record",
                input.current_module_id
            )));
        }
        let mut definitions = BTreeMap::new();
        for (module_id, module) in &modules {
            let mut names = BTreeSet::new();
            for definition in &module.type_definitions {
                let owner = &definition.owner_ref;
                if owner.module_id != *module_id
                    || !nonempty(&owner.declaration_id)
                    || !nonempty(&definition.name)
                    || definitions.contains_key(owner)
                {
                    return Err(invalid(format!(
                        "invalid or duplicate OwnerRef {:?}",
                        owner_label(owner)
                    )));
                }
                check_name(&mut names, &definition.name, module_id)?;
                if definition.cases.is_empty() {
                    return Err(invalid(format!(
                        "owner {:?} has no cases",
                        owner_label(owner)
                    )));
                }
                let mut cases = BTreeSet::new();
                for case in &definition.cases {
                    check_name(&mut cases, &case.name, module_id)?;
                    let mut fields = BTreeSet::new();
                    for field in &case.fields {
                        check_name(&mut fields, &field.name, module_id)?;
                        if emitted_identifier_key(&field.name) == "tag" {
                            return Err(invalid(format!(
                                "owner {:?} reserves field name \"tag\"",
                                owner_label(owner)
                            )));
                        }
                    }
                }
                definitions.insert(owner.clone(), definition.clone());
            }
        }
        for (module_id, module) in &modules {
            let mut imports = BTreeSet::new();
            for import in &module.imports {
                if !nonempty(&import.specifier) || !imports.insert(&import.specifier) {
                    return Err(invalid(format!(
                        "module {module_id:?} has invalid or duplicate import {:?}",
                        import.specifier
                    )));
                }
                if !modules.contains_key(&import.target_module_id) {
                    return Err(invalid(format!(
                        "module {:?} has no module record",
                        import.target_module_id
                    )));
                }
            }
            for definition in &module.type_definitions {
                for case in &definition.cases {
                    for field in &case.fields {
                        match &field.ty {
                            FieldType::Builtin { keyword }
                                if keyword == "void"
                                    || crate::analysis::BuiltinDtsType::parse(keyword)
                                        .is_none() =>
                            {
                                return Err(invalid(format!("unsupported builtin {keyword:?}")));
                            }
                            FieldType::Adt { owner_ref }
                                if !definitions.contains_key(owner_ref) =>
                            {
                                return Err(invalid(format!(
                                    "OwnerRef {:?} is unresolved",
                                    owner_label(owner_ref)
                                )));
                            }
                            _ => {}
                        }
                    }
                }
            }
            let mut exports = BTreeSet::new();
            let mut actual = BTreeSet::new();
            for export in &module.exports {
                check_name(&mut exports, &export.name, module_id)?;
                let definition = definitions.get(&export.owner_ref).ok_or_else(|| {
                    invalid(format!(
                        "OwnerRef {:?} is unresolved",
                        owner_label(&export.owner_ref)
                    ))
                })?;
                if definition.visibility != Visibility::Public {
                    return Err(invalid(format!(
                        "OwnerRef {:?} is private",
                        owner_label(&export.owner_ref)
                    )));
                }
                for name in std::iter::once(&export.namespace_export)
                    .chain(std::iter::once(&export.owner_token_export))
                    .chain(export.case_exports.values())
                {
                    let physical = emitted_text_identifier_key(name);
                    if !identifier(&physical) || !actual.insert(physical) {
                        return Err(invalid(format!(
                            "module {module_id:?} has invalid or colliding ESM name {name:?}"
                        )));
                    }
                }
                let expected: BTreeSet<_> = definition
                    .cases
                    .iter()
                    .map(|case| case.name.as_str())
                    .collect();
                let provided: BTreeSet<_> =
                    export.case_exports.keys().map(String::as_str).collect();
                if expected != provided {
                    return Err(invalid(format!(
                        "module {module_id:?} has malformed caseExports for {:?}",
                        export.name
                    )));
                }
            }
        }
        // Follow reexports to a defining module. A cycle of purported public
        // reexports cannot establish provenance on its own.
        for (module_id, module) in &modules {
            for export in &module.exports {
                if export.owner_ref.module_id == *module_id {
                    continue;
                }
                let mut seen = BTreeSet::new();
                let mut pending = vec![module_id.as_str()];
                let mut found = false;
                while let Some(id) = pending.pop() {
                    if !seen.insert(id) {
                        continue;
                    }
                    if id == export.owner_ref.module_id {
                        found = true;
                        break;
                    }
                    let node = &modules[id];
                    for import in &node.imports {
                        let target = &modules[&import.target_module_id];
                        if target
                            .exports
                            .iter()
                            .any(|e| e.owner_ref == export.owner_ref)
                        {
                            pending.push(&target.module_id);
                        }
                    }
                }
                if !found {
                    return Err(invalid(format!(
                        "module {module_id:?} has no import route for reexport {:?}",
                        export.name
                    )));
                }
            }
        }
        let mut reached = BTreeSet::new();
        let mut pending = vec![input.current_module_id.clone()];
        while let Some(id) = pending.pop() {
            if reached.insert(id.clone()) {
                pending.extend(
                    modules[&id]
                        .imports
                        .iter()
                        .map(|i| i.target_module_id.clone()),
                );
            }
        }
        if reached.len() != modules.len() {
            return Err(invalid(
                "modules contains records unreachable from currentModuleId",
            ));
        }
        Ok(Self {
            current: input.current_module_id,
            modules,
            definitions,
        })
    }

    pub fn current_module_id(&self) -> &str {
        &self.current
    }
    /// Select a reachable module as the current compilation unit.
    pub fn for_module(&self, id: &str) -> Result<Self, InterfaceError> {
        if !self.modules.contains_key(id) {
            return Err(invalid(format!("module {id:?} is unreachable")));
        }
        let mut seen = BTreeSet::new();
        let mut pending = vec![id];
        while let Some(next) = pending.pop() {
            if !seen.insert(next) {
                continue;
            }
            pending.extend(
                self.modules[next]
                    .imports
                    .iter()
                    .map(|i| i.target_module_id.as_str()),
            );
        }
        // Revalidate the selected closure. Keeping unrelated modules would
        // violate v1 reachability and could leak unrelated owner definitions.
        Self::validate(TypeInterfaces {
            schema: "lykn.type-interfaces".into(),
            version: 1,
            runtime_abi: "lykn.adt.v1".into(),
            current_module_id: id.to_owned(),
            modules: seen
                .into_iter()
                .map(|key| self.modules[key].clone())
                .collect(),
        })
    }
    pub fn module(&self, id: &str) -> Option<&Module> {
        self.modules.get(id)
    }
    /// Iterate modules in logical ID order.
    pub fn modules(&self) -> impl Iterator<Item = &Module> {
        self.modules.values()
    }
    pub fn definition(&self, owner: &OwnerRef) -> Option<&Definition> {
        self.definitions.get(owner)
    }
    pub fn case(&self, case: &CaseRef) -> Option<&Case> {
        self.definition(&case.owner)?
            .cases
            .iter()
            .find(|c| emitted_identifier_key(&c.name) == emitted_identifier_key(&case.name))
    }
    /// Resolve the exact source specifier and Lykn-visible imported name at its boundary.
    pub fn resolve_export(&self, specifier: &str, name: &str) -> Result<&Export, InterfaceError> {
        let module = &self.modules[&self.current];
        let import = module
            .imports
            .iter()
            .find(|i| i.specifier == specifier)
            .ok_or_else(|| {
                invalid(format!(
                    "module {:?} has no import {specifier:?}",
                    self.current
                ))
            })?;
        let normalized = emitted_identifier_key(name);
        self.modules[&import.target_module_id]
            .exports
            .iter()
            .find(|e| emitted_identifier_key(&e.name) == normalized)
            .ok_or_else(|| {
                invalid(format!(
                    "export {normalized:?} not found in module {:?}",
                    import.target_module_id
                ))
            })
    }
    /// Resolve a literal source import, including imports with no ADT exports.
    pub fn import_target(&self, specifier: &str) -> Result<&Module, InterfaceError> {
        let module = &self.modules[&self.current];
        let import = module
            .imports
            .iter()
            .find(|i| i.specifier == specifier)
            .ok_or_else(|| {
                invalid(format!(
                    "module {:?} has no import {specifier:?}",
                    self.current
                ))
            })?;
        Ok(&self.modules[&import.target_module_id])
    }
}

fn check_name(
    names: &mut BTreeSet<String>,
    name: &str,
    module: &str,
) -> Result<(), InterfaceError> {
    let normalized = emitted_identifier_key(name);
    if !nonempty(name) || !identifier(&normalized) || !names.insert(normalized.clone()) {
        return Err(invalid(format!(
            "module {module:?} has colliding JS name {normalized:?}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn fixture() -> Value {
        json!({
            "schema": "lykn.type-interfaces", "version": 1, "runtimeAbi": "lykn.adt.v1",
            "currentModuleId": "app", "modules": [
                {"moduleId":"pkg?one", "imports":[], "typeDefinitions":[{
                    "ownerRef":{"moduleId":"pkg?one","declarationId":"Label"},
                    "name":"Label","visibility":"public","cases":[
                        {"name":"Empty","fields":[]},
                        {"name":"Text","fields":[{"name":"value","type":{"kind":"builtin","keyword":"string"}}]}
                    ]
                }], "exports":[{
                    "name":"Label","ownerRef":{"moduleId":"pkg?one","declarationId":"Label"},
                    "namespaceExport":"Label","ownerTokenExport":"ownerLabel",
                    "caseExports":{"Empty":"caseEmpty","Text":"caseText"}
                }]},
                {"moduleId":"barrel","imports":[{"specifier":"./label","targetModuleId":"pkg?one"}],
                    "typeDefinitions":[],"exports":[{
                    "name":"Renamed","ownerRef":{"moduleId":"pkg?one","declarationId":"Label"},
                    "namespaceExport":"Renamed","ownerTokenExport":"renamedOwner",
                    "caseExports":{"Empty":"renamedEmpty","Text":"renamedText"}
                }]},
                {"moduleId":"app","imports":[{"specifier":"./barrel","targetModuleId":"barrel"},
                    {"specifier":"./direct","targetModuleId":"pkg?one"}],
                    "typeDefinitions":[],"exports":[]}
            ]
        })
    }

    fn graph(value: Value) -> Result<TypeGraph, InterfaceError> {
        TypeGraph::from_json(&value.to_string())
    }

    #[test]
    fn resolves_exact_routes_and_preserves_original_owner_and_boundary_names() {
        let g = graph(fixture()).unwrap();
        let barrel = g.resolve_export("./barrel", "Renamed").unwrap();
        let direct = g.resolve_export("./direct", "Label").unwrap();
        assert_eq!(barrel.owner_ref, direct.owner_ref);
        assert_eq!(barrel.case_exports["Text"], "renamedText");
        assert_eq!(direct.case_exports["Text"], "caseText");
        assert_eq!(
            g.for_module("barrel").unwrap().current_module_id(),
            "barrel"
        );
        assert!(g.resolve_export("./barrel?x", "Renamed").is_err());
        assert!(g.resolve_export("./barrel", "Label").is_err());
    }

    #[test]
    fn physical_names_follow_ecmascript_identifier_rules() {
        for name in ["Δ", "名", "a\u{0301}", "a\u{200c}", "$", "\\u0041"] {
            let mut input = fixture();
            input["modules"][0]["exports"][0]["namespaceExport"] = json!(name);
            graph(input).unwrap();
        }
        for name in ["Δ—", "a🐙", "\u{0301}a", "\\u0031start", "a b"] {
            let mut input = fixture();
            input["modules"][0]["exports"][0]["namespaceExport"] = json!(name);
            assert!(graph(input).is_err(), "{name}");
        }
    }

    #[test]
    fn rejects_closed_shape_dangling_names_and_bad_provenance() {
        let mut bad = fixture();
        bad["extra"] = json!(true);
        assert!(graph(bad).is_err());
        let mut bad = fixture();
        bad["version"] = json!(2);
        assert!(
            graph(bad)
                .unwrap_err()
                .to_string()
                .contains("expected lykn.type-interfaces")
        );
        let mut bad = fixture();
        bad["modules"][0]["typeDefinitions"][0]["cases"][1]["fields"][0]["type"] =
            json!({"kind":"adt","ownerRef":{"moduleId":"missing","declarationId":"T"}});
        assert!(graph(bad).unwrap_err().to_string().contains("unresolved"));
        let mut bad = fixture();
        bad["modules"][0]["typeDefinitions"][0]["cases"][1]["fields"][0]["type"] =
            json!({"kind":"builtin","keyword":"void"});
        assert!(
            graph(bad)
                .unwrap_err()
                .to_string()
                .contains("unsupported builtin")
        );
        let mut bad = fixture();
        bad["modules"][0]["typeDefinitions"][0]["cases"][1]["name"] = json!("Empty!");
        assert!(
            graph(bad)
                .unwrap_err()
                .to_string()
                .contains("colliding JS name")
        );
        let mut bad = fixture();
        bad["modules"][1]["exports"][0]["caseExports"]["Extra"] = json!("extra");
        assert!(
            graph(bad)
                .unwrap_err()
                .to_string()
                .contains("malformed caseExports")
        );
        let mut bad = fixture();
        bad["modules"][0]["typeDefinitions"][0]["visibility"] = json!("private");
        assert!(graph(bad).unwrap_err().to_string().contains("private"));
        let mut bad = fixture();
        bad["modules"][1]["imports"] = json!([]);
        assert!(
            graph(bad)
                .unwrap_err()
                .to_string()
                .contains("no import route")
        );
    }
}
