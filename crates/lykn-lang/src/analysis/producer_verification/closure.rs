//! Closed producer builds over an explicitly resolved set of source units.
//! The host supplies resolution, never descriptions or executable callbacks.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use serde_json::{Value, json};

use super::{Options, ProducerBuild, ProducerCompiler, Profile, source_name};
use crate::ast::sexpr::SExpr;
use crate::codegen::names::{emitted_identifier_key, to_js_identifier};
use crate::emitter::dts::deno_types_for_interface;
use crate::type_interfaces::Export;
use crate::type_interfaces::versioned::{BoundaryExport, CallableExport, InterfaceGraph};
use crate::{binding, reader};

mod helper;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosureEdge {
    pub specifier: String,
    pub target_module_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosureUnit {
    pub source: String,
    pub options: Options,
    pub imports: Vec<ClosureEdge>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosureInputs {
    pub current_module_id: String,
    pub units: Vec<ClosureUnit>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosureProduct {
    pub module_id: String,
    pub javascript: String,
    pub declaration: String,
    pub wire: String,
}

pub struct ClosureBuild {
    issuer: Arc<()>,
    inputs: ClosureInputs,
    products: Vec<ClosureProduct>,
    operations:
        BTreeMap<crate::type_interfaces::OwnerRef, crate::type_interfaces::versioned::CallableRef>,
}

pub(crate) struct VerifiedClosure<'a> {
    pub(crate) units: &'a [ClosureUnit],
    pub(crate) products: &'a [ClosureProduct],
    pub(crate) operations: &'a BTreeMap<
        crate::type_interfaces::OwnerRef,
        crate::type_interfaces::versioned::CallableRef,
    >,
}

impl ClosureBuild {
    pub fn products(&self) -> &[ClosureProduct] {
        &self.products
    }
}

impl ProducerCompiler {
    pub(crate) fn verified_closure<'a>(
        &self,
        build: &'a ClosureBuild,
    ) -> Result<VerifiedClosure<'a>, String> {
        self.verify_closure(build, &build.inputs, &build.products)?;
        Ok(VerifiedClosure {
            units: &build.inputs.units,
            products: &build.products,
            operations: &build.operations,
        })
    }
}

#[derive(Debug)]
struct NamedImport {
    specifier: String,
    imported: String,
    local: String,
}

#[derive(Debug)]
enum SourceKind {
    Definition,
    Helper {
        imports: Vec<NamedImport>,
        specifiers: Vec<String>,
    },
    Forward {
        imports: Vec<NamedImport>,
        exports: Vec<String>,
        specifiers: Vec<String>,
    },
}

pub(crate) fn valid_specifier(s: &str) -> bool {
    let path = s.split(['?', '#']).next().unwrap_or_default();
    (path.starts_with("./") || path.starts_with("../"))
        && (path.ends_with(".js") || path.ends_with(".mjs"))
        && !s.chars().any(|c| c.is_control() || c == '\\')
}

fn source_kind(source: &str) -> Result<SourceKind, String> {
    let forms = reader::read(source).map_err(|e| e.to_string())?;
    let reserved = binding::validate_reserved_names(&forms);
    if !reserved.is_empty() {
        return Err(format!("invalid binding: {reserved:?}"));
    }
    let heads = forms
        .iter()
        .map(|form| {
            form.as_list()
                .and_then(|p| p.first())
                .and_then(SExpr::as_form_head)
        })
        .collect::<Vec<_>>();
    if heads
        .iter()
        .all(|h| matches!(h, Some("type" | "func" | "exports")))
        && heads.contains(&Some("type"))
    {
        return Ok(SourceKind::Definition);
    }
    let helper = heads.contains(&Some("func"));
    let mut imports = Vec::new();
    let mut exports = Vec::new();
    let mut specifiers = Vec::new();
    let mut locals = BTreeSet::new();
    let mut exported = BTreeSet::new();
    for (form, head) in forms.iter().zip(heads) {
        let parts = form.as_list().ok_or("expected a forwarding form")?;
        match head {
            Some("import") => {
                if let Some((message, span)) = crate::semantic_roles::import_group_error(form) {
                    return Err(format!("{message} at {span}"));
                }
                let Some(SExpr::String {
                    value: specifier, ..
                }) = parts.get(1)
                else {
                    return Err("import requires a literal specifier".into());
                };
                if !valid_specifier(specifier) || !(2..=3).contains(&parts.len()) {
                    return Err(format!("unsupported import {specifier:?}"));
                }
                if !specifiers.contains(specifier) {
                    specifiers.push(specifier.clone());
                }
                if let Some(names) = parts.get(2) {
                    let names = names.as_list().ok_or("only named imports are supported")?;
                    if names.is_empty() {
                        return Err("empty named import".into());
                    }
                    for name in names {
                        let (original, local) = if let Some(atom) = name.as_atom() {
                            (atom, atom)
                        } else {
                            let alias = name.as_list().ok_or("invalid import binding")?;
                            if alias.len() != 3 || alias[0].as_atom() != Some("alias") {
                                return Err("invalid import alias".into());
                            }
                            (
                                alias[1].as_atom().ok_or("invalid imported name")?,
                                alias[2].as_atom().ok_or("invalid local name")?,
                            )
                        };
                        if !source_name(original)
                            || !source_name(local)
                            || !locals.insert(emitted_identifier_key(local))
                        {
                            return Err(format!("invalid or conflicting import local {local:?}"));
                        }
                        imports.push(NamedImport {
                            specifier: specifier.clone(),
                            imported: original.into(),
                            local: local.into(),
                        });
                    }
                }
            }
            Some("func") if helper => {}
            Some("exports") => {
                if parts.len() < 2 {
                    return Err("empty exports".into());
                }
                for name in &parts[1..] {
                    let name = name
                        .as_atom()
                        .ok_or("only named forwarding exports are supported")?;
                    if !source_name(name) || !exported.insert(emitted_identifier_key(name)) {
                        return Err(format!("invalid or duplicate export {name:?}"));
                    }
                    exports.push(name.to_string());
                }
            }
            _ => return Err("expected a pure definition or forwarding unit".into()),
        }
    }
    for name in &exports {
        if !helper && !imports.iter().any(|i| i.local == *name) {
            return Err(format!("export {name:?} is not an imported local"));
        }
    }
    if specifiers.is_empty() {
        return Err("forwarding unit requires a static dependency".into());
    }
    if helper {
        return Ok(SourceKind::Helper {
            imports,
            specifiers,
        });
    }
    Ok(SourceKind::Forward {
        imports,
        exports,
        specifiers,
    })
}

/// Literal dependencies accepted by the closed producer route.
pub fn producer_imports(source: &str) -> Result<Vec<String>, String> {
    match source_kind(source)? {
        SourceKind::Definition => Ok(Vec::new()),
        SourceKind::Helper { specifiers, .. } => Ok(specifiers),
        SourceKind::Forward { specifiers, .. } => Ok(specifiers),
    }
}

impl ProducerCompiler {
    pub fn build_closure(&self, inputs: &ClosureInputs) -> Result<ClosureBuild, String> {
        let mut units = BTreeMap::new();
        let mut kinds = BTreeMap::new();
        let mut definitions = BTreeMap::new();
        for unit in &inputs.units {
            let id = &unit.options.module_id;
            if id.trim().is_empty() || units.insert(id.clone(), unit).is_some() {
                return Err(format!("invalid or duplicate module ID {id:?}"));
            }
            let kind = source_kind(&unit.source).map_err(|e| format!("module {id:?}: {e}"))?;
            let mut edges = BTreeMap::new();
            for edge in &unit.imports {
                if !valid_specifier(&edge.specifier)
                    || edges
                        .insert(edge.specifier.as_str(), edge.target_module_id.as_str())
                        .is_some()
                {
                    return Err(format!(
                        "module {id:?}: invalid or duplicate edge {:?}",
                        edge.specifier
                    ));
                }
            }
            match &kind {
                SourceKind::Definition => {
                    if !edges.is_empty() {
                        return Err(format!("module {id:?}: definition has undeclared edges"));
                    }
                }
                SourceKind::Forward { specifiers, .. } | SourceKind::Helper { specifiers, .. } => {
                    if !matches!(unit.options.profile, Profile::Mutable | Profile::Default) {
                        return Err(format!(
                            "module {id:?}: forwarding unit cannot select an owner"
                        ));
                    }
                    let source_edges: BTreeSet<_> = specifiers.iter().map(String::as_str).collect();
                    if source_edges != edges.keys().copied().collect() {
                        return Err(format!(
                            "module {id:?}: resolved edges do not match literal source imports"
                        ));
                    }
                }
            }
            kinds.insert(id.clone(), kind);
        }
        let reachable = reachable_ids(&inputs.current_module_id, &units)?;
        if reachable.len() != units.len() {
            return Err("closure contains detached units".into());
        }
        for id in &reachable {
            if matches!(kinds[id], SourceKind::Definition) {
                let unit = units[id];
                let built = self
                    .build(&unit.source, &unit.options)
                    .map_err(|e| format!("module {id:?}: {e}"))?;
                definitions.insert(id.clone(), built);
            }
        }
        // Resolve each named import through its immediate boundary. A cycle
        // in the module graph is valid when each binding reaches a definition.
        let mut helpers = BTreeMap::new();
        let no_helpers = BTreeMap::new();
        for id in &reachable {
            if let SourceKind::Helper { imports, .. } = &kinds[id] {
                let unit = units[id];
                let reached = reachable_ids(id, &units)?;
                let mut modules = Vec::new();
                for target in reached.iter().filter(|target| *target != id) {
                    let product = match &kinds[target] {
                        SourceKind::Definition => {
                            let built = &definitions[target];
                            ClosureProduct {
                                module_id: target.clone(),
                                javascript: built.javascript.clone(),
                                declaration: built.declaration.clone(),
                                wire: built.wire.clone(),
                            }
                        }
                        SourceKind::Forward {
                            imports,
                            exports,
                            specifiers,
                        } => forward_product(
                            target,
                            imports,
                            exports,
                            specifiers,
                            &BindingGraph {
                                units: &units,
                                kinds: &kinds,
                                definitions: &definitions,
                                helpers: &no_helpers,
                            },
                        )?,
                        SourceKind::Helper { .. } => {
                            return Err("helpers cannot import helpers".into());
                        }
                    };
                    let wire: Value =
                        serde_json::from_str(&product.wire).map_err(|e| e.to_string())?;
                    modules.push(wire["modules"][0].clone());
                }
                modules.push(json!({"moduleId":id,"imports":unit.imports.iter().map(|e|
                    json!({"specifier":e.specifier,"targetModuleId":e.target_module_id})).collect::<Vec<_>>(),
                    "typeDefinitions":[],"callables":[],"exports":[]}));
                let graph = InterfaceGraph::from_json(
                    &json!({"schema":"lykn.type-interfaces",
                    "version":2,"currentModuleId":id,"modules":modules})
                    .to_string(),
                )
                .map_err(|e| e.to_string())?;
                let product = helper::build(unit, imports, &graph)
                    .map_err(|e| format!("module {id:?}: {e}"))?;
                helpers.insert(id.clone(), product);
            }
        }
        let graph = BindingGraph {
            units: &units,
            kinds: &kinds,
            definitions: &definitions,
            helpers: &helpers,
        };
        let mut records = BTreeMap::new();
        for id in &reachable {
            let product = match &kinds[id] {
                SourceKind::Definition => {
                    let built = &definitions[id];
                    ClosureProduct {
                        module_id: id.clone(),
                        javascript: built.javascript.clone(),
                        declaration: built.declaration.clone(),
                        wire: built.wire.clone(),
                    }
                }
                SourceKind::Helper { .. } => helpers[id].product.clone(),
                SourceKind::Forward {
                    imports,
                    exports,
                    specifiers,
                } => forward_product(id, imports, exports, specifiers, &graph)
                    .map_err(|e| format!("module {id:?}: {e}"))?,
            };
            records.insert(id.clone(), product);
        }
        // Compose each product's graph from exactly its reachable records.
        let mut products = Vec::new();
        for unit in &inputs.units {
            let id = &unit.options.module_id;
            let reached = reachable_ids(id, &units)?;
            let mut modules = Vec::new();
            for target in reached {
                let wire: Value =
                    serde_json::from_str(&records[&target].wire).map_err(|e| e.to_string())?;
                let module = wire["modules"]
                    .as_array()
                    .and_then(|ms| ms.iter().find(|m| m["moduleId"] == target))
                    .ok_or("missing module record")?;
                modules.push(module.clone());
            }
            let wire = json!({"schema":"lykn.type-interfaces","version":2,
                "currentModuleId":id,"modules":modules})
            .to_string();
            InterfaceGraph::from_json(&wire).map_err(|e| format!("module {id:?}: {e}"))?;
            let mut product = records[id].clone();
            product.wire = wire;
            products.push(product);
        }
        Ok(ClosureBuild {
            issuer: self.issuer.clone(),
            inputs: inputs.clone(),
            products,
            operations: definitions
                .values()
                .flat_map(|build| build.operations.clone())
                .collect(),
        })
    }

    pub fn verify_closure(
        &self,
        build: &ClosureBuild,
        inputs: &ClosureInputs,
        products: &[ClosureProduct],
    ) -> Result<(), String> {
        if !Arc::ptr_eq(&self.issuer, &build.issuer) {
            return Err("foreign producer compiler; rebuild required".into());
        }
        if inputs != &build.inputs || products != build.products {
            return Err("closure inputs or products changed; rebuild required".into());
        }
        Ok(())
    }
}

fn reachable_ids(
    root: &str,
    units: &BTreeMap<String, &ClosureUnit>,
) -> Result<BTreeSet<String>, String> {
    let mut reached = BTreeSet::new();
    let mut pending = vec![root.to_string()];
    while let Some(id) = pending.pop() {
        if !reached.insert(id.clone()) {
            continue;
        }
        let unit = units
            .get(&id)
            .ok_or_else(|| format!("missing resolved source unit {id:?}"))?;
        pending.extend(unit.imports.iter().map(|e| e.target_module_id.clone()));
    }
    Ok(reached)
}

fn forwarded_export(name: &str, original: &Export, version: u8) -> Export {
    let namespace = to_js_identifier(name);
    let cases = original
        .case_exports
        .keys()
        .map(|case| {
            (
                case.clone(),
                format!(
                    "__lykn_adt_v{version}_case_{namespace}_{}",
                    to_js_identifier(case)
                ),
            )
        })
        .collect();
    Export {
        name: name.into(),
        owner_ref: original.owner_ref.clone(),
        namespace_export: namespace.clone(),
        owner_token_export: format!("__lykn_adt_v{version}_owner_{namespace}"),
        case_exports: cases,
    }
}

// Follow the actual named binding rather than the module dependency graph.
// A module cycle can still have a unique, grounded definition.
enum ResolvedBinding {
    Owner(Export, u8),
    Callable(CallableExport),
}

/// Borrowed source and validated products for one closure build. Resolution
/// never consults another build or a public wire description as authority.
struct BindingGraph<'a> {
    units: &'a BTreeMap<String, &'a ClosureUnit>,
    kinds: &'a BTreeMap<String, SourceKind>,
    definitions: &'a BTreeMap<String, ProducerBuild>,
    helpers: &'a BTreeMap<String, helper::HelperBuild>,
}

fn resolve_binding(
    id: &str,
    name: &str,
    graph: &BindingGraph<'_>,
) -> Result<ResolvedBinding, String> {
    let mut id = id.to_string();
    let mut name = name.to_string();
    let mut seen = BTreeSet::new();
    let mut aliases: Vec<String> = Vec::new();
    loop {
        if !seen.insert((id.clone(), emitted_identifier_key(&name))) {
            return Err(format!(
                "ungrounded binding cycle at {id:?} export {name:?}"
            ));
        }
        match graph
            .kinds
            .get(&id)
            .ok_or_else(|| format!("missing module {id:?}"))?
        {
            SourceKind::Definition => {
                let graph = InterfaceGraph::from_json(&graph.definitions[&id].wire)
                    .map_err(|e| e.to_string())?;
                let export = graph
                    .module_export(&id, &name)
                    .map_err(|e| format!("module {id:?} export {name:?}: {e}"))?;
                let export = match export {
                    BoundaryExport::Owner(export) => export,
                    BoundaryExport::Callable(export) => {
                        let mut result = export.clone();
                        if let Some(alias) = aliases.first() {
                            result.name = alias.clone();
                            result.value_export = to_js_identifier(alias);
                        }
                        return Ok(ResolvedBinding::Callable(result));
                    }
                };
                let owner = graph
                    .owner(&export.owner_ref)
                    .ok_or("missing original owner")?;
                let version = match owner.runtime_abi.as_str() {
                    "lykn.adt.v1" => 1,
                    "lykn.adt.v2" => 2,
                    _ => return Err("unsupported owner ABI".into()),
                };
                let mut result = export.clone();
                for alias in aliases.into_iter().rev() {
                    result = forwarded_export(&alias, &result, version);
                }
                return Ok(ResolvedBinding::Owner(result, version));
            }
            SourceKind::Helper { .. } => {
                let product = graph
                    .helpers
                    .get(&id)
                    .ok_or("helper dependency is not validated")?;
                let mut export = product
                    .exports
                    .get(&emitted_identifier_key(&name))
                    .cloned()
                    .ok_or("missing helper export")?;
                if let Some(alias) = aliases.first() {
                    export.name = alias.clone();
                    export.value_export = to_js_identifier(alias);
                }
                return Ok(ResolvedBinding::Callable(export));
            }
            SourceKind::Forward {
                imports, exports, ..
            } => {
                let exported = exports
                    .iter()
                    .find(|e| emitted_identifier_key(e) == emitted_identifier_key(&name))
                    .ok_or_else(|| format!("module {id:?} has no export {name:?}"))?;
                let import = imports
                    .iter()
                    .find(|i| i.local == *exported)
                    .ok_or("missing forwarding binding")?;
                let edge = graph.units[&id]
                    .imports
                    .iter()
                    .find(|e| e.specifier == import.specifier)
                    .ok_or("missing resolved edge")?;
                aliases.push(exported.clone());
                id = edge.target_module_id.clone();
                name = import.imported.clone();
            }
        }
    }
}

fn forward_product(
    id: &str,
    imports: &[NamedImport],
    exports: &[String],
    specifiers: &[String],
    graph: &BindingGraph<'_>,
) -> Result<ClosureProduct, String> {
    let edge_target = |specifier: &str| -> Result<&str, String> {
        graph.units[id]
            .imports
            .iter()
            .find(|e| e.specifier == specifier)
            .map(|e| e.target_module_id.as_str())
            .ok_or_else(|| format!("missing edge {specifier:?}"))
    };
    let mut wire_imports = Vec::new();
    let mut javascript = String::new();
    let mut declaration = String::new();
    for specifier in specifiers {
        let target = edge_target(specifier)?;
        wire_imports.push(json!({"specifier":specifier,"targetModuleId":target}));
        let quoted = serde_json::to_string(specifier).map_err(|e| e.to_string())?;
        // Preserve the source's static dependency order, including unused imports.
        javascript.push_str(&format!("import {quoted};\n"));
        declaration.push_str(&format!(
            "{}import {quoted};\n",
            deno_types_for_interface(specifier)
        ));
    }
    let mut wire_exports = Vec::new();
    let mut resolved = BTreeMap::new();
    for import in imports {
        let target = edge_target(&import.specifier)?;
        let export = resolve_binding(target, &import.imported, graph).map_err(|e| {
            format!(
                "import {:?} from {:?}: {e}",
                import.imported, import.specifier
            )
        })?;
        resolved.insert(import.local.clone(), (import, export));
    }
    for name in exports {
        let (import, binding) = resolved.get(name).ok_or("missing forwarding binding")?;
        let ResolvedBinding::Owner(original, version) = binding else {
            let ResolvedBinding::Callable(original) = binding else {
                unreachable!()
            };
            let quoted = serde_json::to_string(&import.specifier).map_err(|e| e.to_string())?;
            let local = to_js_identifier(name);
            let names = if original.value_export == local {
                local.clone()
            } else {
                format!("{} as {local}", original.value_export)
            };
            let statement = format!("export {{ {names} }} from {quoted};\n");
            javascript.push_str(&statement);
            declaration.push_str(&deno_types_for_interface(&import.specifier));
            declaration.push_str(&statement);
            wire_exports.push(
                json!({"name":name,"callableRef":{"moduleId":original.callable_ref.module_id,
                "declarationId":original.callable_ref.declaration_id},"valueExport":local}),
            );
            continue;
        };
        let forwarded = forwarded_export(name, original, *version);
        let mut bindings = vec![
            (
                original.namespace_export.clone(),
                forwarded.namespace_export.clone(),
            ),
            (
                original.owner_token_export.clone(),
                forwarded.owner_token_export.clone(),
            ),
        ];
        for (case, physical) in &original.case_exports {
            bindings.push((physical.clone(), forwarded.case_exports[case].clone()));
        }
        let quoted = serde_json::to_string(&import.specifier).map_err(|e| e.to_string())?;
        let names = bindings
            .iter()
            .map(|(from, to)| {
                if from == to {
                    from.clone()
                } else {
                    format!("{from} as {to}")
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        let statement = format!("export {{ {names} }} from {quoted};\n");
        javascript.push_str(&statement);
        declaration.push_str(&deno_types_for_interface(&import.specifier));
        declaration.push_str(&statement);
        wire_exports.push(json!({
            "name":name, "ownerRef": {
                "moduleId": original.owner_ref.module_id,
                "declarationId": original.owner_ref.declaration_id
            },
            "namespaceExport":forwarded.namespace_export,"ownerTokenExport":forwarded.owner_token_export,
            "caseExports":forwarded.case_exports,
        }));
    }
    // Even a barrel with no exported names is an explicit static module.
    declaration.push_str("export {};\n");
    let module = json!({
        "moduleId":id,"imports":wire_imports,"typeDefinitions":[],"callables":[],"exports":wire_exports,
    });
    let wire = json!({
        "schema":"lykn.type-interfaces","version":2,"currentModuleId":id,
        "modules":[module],
    })
    .to_string();
    Ok(ClosureProduct {
        module_id: id.into(),
        javascript,
        declaration,
        wire,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::producer_verification::Assertions;

    const LEAF: &str =
        "(type (Receipt T) :constructors ((Issued :T value) Pending)) (exports (type Receipt))";
    const HELPER: &str = r#"
        (import "./receipt.js" (Receipt))
        (func (issue T) :args (:boolean ready :T value) :returns (:Receipt :T)
          :body (if ready (Receipt:Issued value) Receipt:Pending))
        (exports issue)
    "#;
    const SHOP: &str = r#"(import "./helper.js" ((alias issue sell))) (exports sell)"#;

    const OPTION: &str = r#"
        (type (Option T) :constructors ((Some :T value) None)
          :implements ((>>= and-then)))
        (func (and-then A B)
          :args ((:Option :A) option (:function (:A) (:Option :B)) next)
          :returns (:Option :B)
          :body (match option ((Option:Some value) (next value))
                              (Option:None Option:None)))
        (exports (type Option) and-then)
    "#;

    fn composition_fixture() -> ClosureInputs {
        let mut inputs = ClosureInputs {
            current_module_id: "barrel".into(),
            units: vec![
                unit(
                    "barrel",
                    r#"(import "./option.js" ((alias Option Maybe) (alias and-then chain)))
                    (exports Maybe chain)"#,
                    &[("./option.js", "option")],
                    false,
                ),
                unit("option", OPTION, &[], false),
            ],
        };
        inputs.units[1].options.profile = Profile::Default;
        inputs
    }

    #[test]
    fn imported_owner_requires_its_explicit_rebuilt_implementation() {
        let compiler = ProducerCompiler::new();
        let mut inputs = composition_fixture();
        inputs.units.push(unit("twin", OPTION, &[], false));
        inputs.units.last_mut().unwrap().options.profile = Profile::Default;
        inputs.current_module_id = "root".into();
        inputs.units.push(unit(
            "root",
            r#"
            (import "./barrel.js" (Maybe chain))
            (import "./option.js" ((alias Option Direct) (alias and-then direct-chain)))
            (import "./twin.js" ((alias Option Twin) (alias and-then twin-chain)))
            (exports Maybe chain Direct direct-chain Twin twin-chain)
        "#,
            &[
                ("./barrel.js", "barrel"),
                ("./option.js", "option"),
                ("./twin.js", "twin"),
            ],
            false,
        ));
        let build = compiler
            .build_closure(&inputs)
            .expect("checked composition producers");
        let edges = [ClosureEdge {
            specifier: "./root.js".into(),
            target_module_id: "root".into(),
        }];
        let source = r#"
          (import "@lykn/fp" ((alias >>= join) (alias >=> chain-fn)))
          (import "./root.js" (Maybe chain (alias direct-chain same) Twin twin-chain))
          (bind (:Maybe :number) input (Maybe:Some 3))
          (bind (:function (:number) (:Maybe :string)) show
            (fn (:number n) (Maybe:Some (template "n=" n))))
          (bind (:Maybe :string) result (join input show))
          (bind (:function (:number) (:Maybe :string)) saved
            (chain-fn (fn (:number n) (Maybe:Some n)) show))
          (bind (:Maybe :string) other (saved 5))
          (bind (:Maybe :string) explicit (same input show))
        "#;
        let analyze = |source: &str| {
            crate::analysis::analyze_resolved_consumer(
                &compiler,
                source,
                "consumer",
                &edges,
                std::slice::from_ref(&build),
            )
        };
        let analyzed = analyze(source).expect("renamed canonical implementation");
        for stripped in [false, true] {
            let kernel = crate::emitter::emit(&analyzed, stripped).unwrap();
            let js = crate::codegen::emit_module_js(&kernel).unwrap();
            assert!(js.contains("fp_implementation") && !js.contains("@lykn/fp"));
        }
        assert!(
            analyze(
                &source
                    .replace("(alias direct-chain same)", "(alias twin-chain same)")
                    .replace("(same input show)", "(join input show)")
            )
            .is_ok()
        );
        let no_impl = source
            .replace("(alias direct-chain same)", "(alias twin-chain same)")
            .replace(
                "chain (alias direct-chain same) Twin twin-chain",
                "twin-chain (alias chain ignored) Twin",
            );
        assert!(analyze(&no_impl).is_err());
        let wrong = source
            .replace("(alias direct-chain same)", "(alias twin-chain same)")
            .replace(
                "chain (alias twin-chain same) Twin twin-chain",
                "(alias twin-chain same) Twin",
            );
        assert!(analyze(&wrong).is_err());
        let bad = source.replace("(join input show)", "(join input input)");
        assert!(analyze(&bad).is_err());
        let bad = source.replace("(join input show)", "(join (Twin:Some 3) show)");
        assert!(analyze(&bad).is_err());
        let mut changed = inputs.clone();
        changed.units[1].source.push(' ');
        assert!(
            compiler
                .verify_closure(&build, &changed, build.products())
                .is_err()
        );
        assert!(ProducerCompiler::new().verified_closure(&build).is_err());
    }

    #[test]
    fn imported_generic_stage_specializes_in_direct_and_saved_composition() {
        let compiler = ProducerCompiler::new();
        let mut inputs = composition_fixture();
        inputs.current_module_id = "steps".into();
        inputs.units.remove(0);
        inputs.units.push(unit(
            "steps",
            r#"
          (import "./option.js" (Option))
          (func (wrap T) :args (:T value) :returns (:Option :T) :body (Option:Some value))
          (exports wrap)
        "#,
            &[("./option.js", "option")],
            false,
        ));
        let build = compiler
            .build_closure(&inputs)
            .expect("generic stage producer");
        let edges = [
            ClosureEdge {
                specifier: "./option.js".into(),
                target_module_id: "option".into(),
            },
            ClosureEdge {
                specifier: "./steps.js".into(),
                target_module_id: "steps".into(),
            },
        ];
        let source = r#"
          (import "@lykn/fp" (>>= >=> >>>))
          (import "./option.js" (Option and-then))
          (import "./steps.js" ((alias wrap stage)))
          (bind (:function (:number) (:Option :string)) show
            (fn (:number n) (Option:Some (template "n=" n))))
          (bind (:Option :number) input (Option:Some 4))
          (bind (:Option :number) direct (>>= input stage))
          (bind (:function (:number) (:Option :string)) saved (>=> stage show))
          (bind (:Option :string) result (saved 5))
          (bind (:function (:number) (:Option :number)) forward
            (>>> (fn (:number n) (+ n 1)) stage))
          (bind (:Option :number) forwarded (forward 4))
          (bind (:function ((:Option :number)) (:Option :string)) label
            (fn ((:Option :number) box) (Option:Some "kept")))
          (bind composed (>>> stage label))
          (bind (:Option :string) kept (composed 5))
        "#;
        let analyze = |source: &str| {
            crate::analysis::analyze_resolved_consumer(
                &compiler,
                source,
                "consumer",
                &edges,
                std::slice::from_ref(&build),
            )
        };
        let analyzed = analyze(source).expect("contextual generic stage");
        for stripped in [false, true] {
            let kernel = crate::emitter::emit(&analyzed, stripped).unwrap();
            let js = crate::codegen::emit_module_js(&kernel).unwrap();
            assert!(js.contains("fp_implementation") && !js.contains("@lykn/fp"));
        }
        assert!(
            analyze(&source.replace("(:Option :string)) show", "(:Option :boolean)) show"))
                .is_err()
        );
        assert!(
            analyze(&source.replace(
                "(>=> stage show)",
                "(>=> stage (fn (:string s) (Option:Some s)))"
            ))
            .is_err()
        );
        assert!(
            analyze(&source.replace("(:Option :number) direct", "(:Option :string) direct"))
                .is_err()
        );
    }

    #[test]
    fn import_labels_are_not_intrinsic_references_and_monomorphic_helpers_export() {
        let compiler = ProducerCompiler::new();
        let mut inputs = composition_fixture();
        inputs.units.remove(0);
        inputs.current_module_id = "format".into();
        inputs.units.push(unit(
            "format",
            r#"
          (import "./option.js" (Option))
          (func format :args (:number n) :returns (:Option :string)
            :body (Option:Some "formatted"))
          (exports format)
        "#,
            &[("./option.js", "option")],
            false,
        ));
        let format_build = compiler
            .build_closure(&inputs)
            .expect("checked monomorphic helper");
        let mut unsupported = inputs.clone();
        unsupported.units.last_mut().unwrap().source = r#"
          (import "./option.js" (Option))
          (func label :args ((:Option :number) box) :returns (:Option :string)
            :body (Option:Some "kept"))
          (exports label)
        "#
        .into();
        assert!(
            compiler.build_closure(&unsupported).err().is_some_and(
                |error| error.contains("helper arguments must be builtin or rigid types")
            )
        );
        let forward_edges = [
            ClosureEdge {
                specifier: "./option.js".into(),
                target_module_id: "option".into(),
            },
            ClosureEdge {
                specifier: "./format.js".into(),
                target_module_id: "format".into(),
            },
        ];
        let forward_source = r#"
          (import "@lykn/fp" (>>>))
          (import "./option.js" (Option))
          (import "./format.js" (format))
          (func (identity T) :args (:T value) :returns :T :body value)
          (bind pipeline (>>> identity format))
          (bind (:Option :string) result (pipeline 4))
        "#;
        crate::analysis::analyze_resolved_consumer(
            &compiler,
            forward_source,
            "consumer",
            &forward_edges,
            &[format_build],
        )
        .expect("generic first stage specializes from checked monomorphic second");
        let build = compiler
            .build_closure(&composition_fixture())
            .expect("checked barrel");
        let edges = [ClosureEdge {
            specifier: "./barrel.js".into(),
            target_module_id: "barrel".into(),
        }];
        let source = r#"
          (import "@lykn/fp" ((alias >=> chain)))
          (import "./barrel.js" ((alias Maybe Box) (alias chain attach)))
          (bind (:Box :number) value (Box:Some 3))
          (bind (:function (:number) (:Box :string)) show
            (fn (:number n) (Box:Some (template "n=" n))))
          (bind (:Box :string) result (attach value show))
          (bind (:function (:number) (:Box :string)) saved
            (chain (fn (:number n) (Box:Some n)) show))
        "#;
        crate::analysis::analyze_resolved_consumer(
            &compiler,
            source,
            "consumer",
            &edges,
            std::slice::from_ref(&build),
        )
        .expect("import label must remain a module name");
    }

    #[test]
    fn imported_operation_products_keep_runtime_and_declaration_identity() {
        let compiler = ProducerCompiler::new();
        for assertions in [Assertions::Checked, Assertions::Stripped] {
            let mut inputs = composition_fixture();
            for unit in &mut inputs.units {
                unit.options.assertions = assertions;
            }
            let build = compiler.build_closure(&inputs).expect("checked producer");
            let dir = tempfile::tempdir().unwrap();
            for product in build.products() {
                std::fs::write(
                    dir.path().join(format!("{}.js", product.module_id)),
                    &product.javascript,
                )
                .unwrap();
                std::fs::write(
                    dir.path().join(format!("{}.d.ts", product.module_id)),
                    &product.declaration,
                )
                .unwrap();
            }
            std::fs::write(dir.path().join("witness.ts"), r#"
              // @deno-types="./barrel.d.ts"
              import { Maybe, chain } from "./barrel.js";
              // @deno-types="./option.d.ts"
              import { Option, andThen } from "./option.js";
              const value: Maybe<number> = Maybe.Some(4);
              const output: Option<string> = chain(value, n => Option.Some(String(n)));
              // @ts-expect-error the callback input must match the owner
              chain(value, (s: string) => Option.Some(s));
              // @ts-expect-error the result preserves the inferred payload
              const wrong: Option<number> = chain(value, n => Option.Some(String(n)));
              if (Maybe !== Option || chain !== andThen || output.tag !== "Some" || output.value !== "4")
                throw new Error("wrong forwarded operation");
              void wrong;
            "#).unwrap();
            for command in ["check", "run"] {
                // Run skips the intentionally invalid calls below.
                if command == "run" {
                    std::fs::write(dir.path().join("runtime.ts"), r#"
                      import { Maybe, chain } from "./barrel.js";
                      import { Option, andThen } from "./option.js";
                      const output = chain(Maybe.Some(4), n => Option.Some(String(n)));
                      if (Maybe !== Option || chain !== andThen || output.tag !== "Some" || output.value !== "4")
                        throw new Error("wrong forwarded operation");
                    "#).unwrap();
                }
                let file = if command == "check" {
                    "witness.ts"
                } else {
                    "runtime.ts"
                };
                let output = std::process::Command::new("deno")
                    .args([
                        command,
                        "--no-config",
                        "--cached-only",
                        "--no-remote",
                        "--no-npm",
                        file,
                    ])
                    .current_dir(dir.path())
                    .output()
                    .expect("Deno required");
                assert!(
                    output.status.success(),
                    "{command}: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        }
    }

    #[test]
    fn overlapping_builds_require_identical_source_authority() {
        let compiler = ProducerCompiler::new();
        let mut inputs = composition_fixture();
        let detached = compiler.build_closure(&inputs).unwrap();
        inputs.units.remove(0);
        inputs.current_module_id = "option".into();
        let first = compiler.build_closure(&inputs).unwrap();
        let identical = compiler.build_closure(&inputs).unwrap();
        inputs.units[0].source = inputs.units[0]
            .source
            .replace(":implements ((>>= and-then))", "");
        let unmapped = compiler.build_closure(&inputs).unwrap();
        assert_eq!(
            first.products(),
            unmapped.products(),
            "the mapping has no runtime or wire representation"
        );
        let edges = [ClosureEdge {
            specifier: "./option.js".into(),
            target_module_id: "option".into(),
        }];
        let source = r#"(import "@lykn/fp" (>>=))
          (import "./option.js" (Option and-then))
          (bind (:Option :number) input (Option:Some 3))
          (bind (:function (:number) (:Option :string)) show
            (fn (:number n) (Option:Some (template "n=" n))))
          (bind (:Option :string) output (>>= input show))"#;
        assert!(
            crate::analysis::analyze_resolved_consumer(
                &compiler,
                source,
                "consumer",
                &edges,
                &[detached]
            )
            .is_err(),
            "a detached barrel remains invalid"
        );
        crate::analysis::analyze_resolved_consumer(
            &compiler,
            source,
            "consumer",
            &edges,
            &[first, identical],
        )
        .expect("identical source authority");
        let mut original = inputs.clone();
        original.units[0].source = OPTION.into();
        let first = compiler.build_closure(&original).unwrap();
        assert!(
            crate::analysis::analyze_resolved_consumer(
                &compiler,
                source,
                "consumer",
                &edges,
                &[first, unmapped]
            )
            .is_err_and(|error| error.contains("conflicting rebuilt source"))
        );
    }

    fn helper_fixture() -> ClosureInputs {
        ClosureInputs {
            current_module_id: "shop".into(),
            units: vec![
                unit("shop", SHOP, &[("./helper.js", "helper")], false),
                unit("helper", HELPER, &[("./receipt.js", "receipt")], false),
                unit("receipt", LEAF, &[], true),
            ],
        }
    }

    #[test]
    fn verified_helper_calls_and_rejections() {
        let compiler = ProducerCompiler::new();
        let inputs = helper_fixture();
        let build = compiler.build_closure(&inputs).expect("helper builds");
        let graph = InterfaceGraph::from_json(&build.products()[0].wire).unwrap();
        assert!(matches!(
            graph.module_export("shop", "sell").unwrap(),
            BoundaryExport::Callable(_)
        ));
        let consumer = r#"
          (import "./receipt.js" (Receipt))
          (import "./shop.js" ((alias sell issue)))
          (bind ( :Receipt :string) r (issue true "hello"))
          (match r ((Receipt:Issued value) value) (Receipt:Pending "pending"))
        "#;
        let edges = vec![
            ClosureEdge {
                specifier: "./receipt.js".into(),
                target_module_id: "receipt".into(),
            },
            ClosureEdge {
                specifier: "./shop.js".into(),
                target_module_id: "shop".into(),
            },
        ];
        let analyze = |source: &str| {
            super::super::super::analyze_resolved_consumer(
                &compiler,
                source,
                "consumer",
                &edges,
                std::slice::from_ref(&build),
            )
        };
        analyze(consumer).expect("checked helper consumer");
        analyze(&consumer.replace("(bind ( :Receipt :string) r", "(bind r"))
            .expect("inferred helper result");
        let direct = r#"
          (import "./receipt.js" (Receipt))
          (import "./shop.js" ((alias sell issue)))
          (match (issue true "ok") ((Receipt:Issued value) value) (Receipt:Pending "pending"))
        "#;
        analyze(direct).expect("direct helper match");
        assert!(analyze(&direct.replace("(Receipt:Pending \"pending\")", "")).is_err());
        let shadow = format!("{consumer} (let (issue (fn (:number x) x)) (issue 3))");
        analyze(&shadow).expect("lexical shadow is an ordinary call");
        let shadow_bad = format!(
            "{consumer} (let (issue (fn (:number x) x)) (bind ( :Receipt :string) forged (issue 3)))"
        );
        assert!(analyze(&shadow_bad).is_err());
        let imports =
            r#"(import "./receipt.js" (Receipt)) (import "./shop.js" ((alias sell issue)))"#;
        for body in [
            "(func foreign :args (:any value) :body (bind (:Receipt :number) r (issue true value)) r)",
            "(func foreign :args (:any value) :body (bind :number amount value) (bind (:Receipt :number) r (issue true amount)) r)",
            "(func foreign :args (:any ready) :body (issue ready 1))",
            "(func foreign :args (:number value) :body (bind (:Receipt :number) r (issue true value)) r)",
            "(func foreign :args (:boolean flag :number x) :body (bind (:Receipt :number) p (issue true (if flag x 1))) p)",
            "(func foreign :args (:number x) :body (bind (:Receipt :number) p (issue true (do x))) p)",
            "(func foreign :args (:boolean flag :number x) :body (bind :number n (if flag x 1)) (bind (:Receipt :number) p (issue true n)) p)",
        ] {
            assert!(analyze(&format!("{imports} {body}")).is_err(), "{body}");
        }
        assert!(analyze(&consumer.replace("\"hello\"", "42")).is_err());
        assert!(analyze(&consumer.replace("(Receipt:Pending \"pending\")", "")).is_err());
        assert!(analyze(&consumer.replace("(issue true", "(issue 1")).is_err());
        let mut bad = inputs.clone();
        bad.units[1].source = HELPER.replace("Receipt:Pending", "(Receipt:Issued 42)");
        assert!(compiler.build_closure(&bad).is_err());
        bad.units[1].source = HELPER.replace(":T value", ":T _");
        assert!(compiler.build_closure(&bad).is_err());
        bad.units[1].source = HELPER.replace(
            "(if ready (Receipt:Issued value) Receipt:Pending)",
            "(if true (Receipt:Issued value) (Receipt:Issued 42))",
        );
        assert!(compiler.build_closure(&bad).is_err());
        bad = inputs.clone();
        bad.units[1].options.assertions = Assertions::Stripped;
        assert!(
            compiler
                .verify_closure(&build, &bad, build.products())
                .is_err()
        );
        let mut products = build.products().to_vec();
        products[1].javascript.push(' ');
        assert!(compiler.verify_closure(&build, &inputs, &products).is_err());

        let other = compiler
            .build_closure(&ClosureInputs {
                current_module_id: "other".into(),
                units: vec![unit("other", LEAF, &[], true)],
            })
            .unwrap();
        let other_edges = [
            ClosureEdge {
                specifier: "./other.js".into(),
                target_module_id: "other".into(),
            },
            ClosureEdge {
                specifier: "./shop.js".into(),
                target_module_id: "shop".into(),
            },
        ];
        assert!(
            super::super::super::analyze_resolved_consumer(
                &compiler,
                r#"(import "./other.js" (Receipt)) (import "./shop.js" ((alias sell issue)))
               (bind (:Receipt :string) r (issue true "hello"))"#,
                "consumer",
                &other_edges,
                &[build, other],
            )
            .is_err()
        );
    }

    #[test]
    fn mutable_helper_projection_and_invalidation() {
        let compiler = ProducerCompiler::new();
        let mut inputs = helper_fixture();
        inputs.units[2].options.profile = Profile::Mutable;
        let build = compiler.build_closure(&inputs).unwrap();
        let edges = [
            ClosureEdge {
                specifier: "./receipt.js".into(),
                target_module_id: "receipt".into(),
            },
            ClosureEdge {
                specifier: "./shop.js".into(),
                target_module_id: "shop".into(),
            },
        ];
        let analyze = |body: &str| {
            super::super::super::analyze_resolved_consumer(
                &compiler,
                &format!(
                    r#"(import "./receipt.js" (Receipt)) (import "./shop.js" ((alias sell issue))) {body}"#
                ),
                "consumer",
                &edges,
                std::slice::from_ref(&build),
            )
        };
        for bind in [
            r#"(bind (:Receipt :string) value (issue true "paid"))"#,
            r#"(bind value (issue true "paid"))"#,
        ] {
            let good = format!(
                r#"{bind} (match value ((Receipt:Issued text) (bind :string result text) result) (Receipt:Pending "pending"))"#
            );
            let analyzed = analyze(&good).expect("checked projected string");
            for stripped in [false, true] {
                let kernel = crate::emitter::emit(&analyzed, stripped).unwrap();
                assert!(!crate::codegen::emit_module_js(&kernel).unwrap().is_empty());
            }
            assert!(analyze(&good.replace(":string result", ":number result")).is_err());
            let result = format!(
                r#"{bind} (bind :string result (match value ((Receipt:Issued text) text) (Receipt:Pending "pending")))"#
            );
            analyze(&result).expect("typed match result");
            assert!(
                analyze(&result.replace("bind :string result", "bind :number result")).is_err()
            );
            for mutation in [
                "(set! value:value 9)",
                "(bind alias value) (set! alias:value 9)",
            ] {
                let stale = format!(
                    r#"{bind} {mutation} (match value ((Receipt:Issued text) (bind :string result text) result) (Receipt:Pending "pending"))"#
                );
                assert!(analyze(&stale).is_err(), "{stale}");
            }
        }
        analyze(r#"
          (bind value (Receipt:Issued 7))
          (let (value (issue true "paid")) (match value ((Receipt:Issued text) text) (Receipt:Pending "pending")))
          (match value ((Receipt:Issued n) (bind :number result n) result) (Receipt:Pending 0))
        "#).expect("inner helper lineage does not escape its scope");
        for outer in [
            "(bind value 0)",
            "(bind value (issue true \"outer\"))",
            "(let (value 0) value)",
            "(let (value (issue true \"scoped\")) value)",
        ] {
            let body = format!(
                r#"{outer} (bind :any incoming 9)
                (console:log (match incoming
                    (value (match value ((Receipt:Issued text) (bind :string result text) result) (_ "fallback")))))"#
            );
            analyze(&body).expect("unrelated match binding retains ordinary behavior");
        }
        for scoped in ["", "(let (value 0) value)"] {
            let stale = format!(
                r#"(bind value (issue true "outer")) {scoped}
                (set! value:value 9)
                (match value ((Receipt:Issued text) (bind :string result text) result) (Receipt:Pending "pending"))"#
            );
            assert!(analyze(&stale).is_err(), "{stale}");
        }
        for body in [
            r#"(func inspect :args (:function issue) :body (bind (:Receipt :string) value (issue true "paid")) value)"#,
            r#"(func inspect :args (:function issue) :body (bind (:Receipt :string) value (issue true "paid")) (match value ((Receipt:Issued text) (bind :string result text) result) (Receipt:Pending "pending")))"#,
            r#"(func inspect :args (:function issue) :body (bind value (issue true "paid")) (match value ((Receipt:Issued text) (bind :string result text) result) (Receipt:Pending "pending")))"#,
        ] {
            assert!(analyze(body).is_err(), "{body}");
        }
    }

    #[test]
    fn helper_products_run_and_declare_in_both_modes() {
        for producer_mode in [Assertions::Checked, Assertions::Stripped] {
            let compiler = ProducerCompiler::new();
            let mut inputs = helper_fixture();
            for unit in &mut inputs.units {
                unit.options.assertions = producer_mode;
            }
            let build = compiler.build_closure(&inputs).expect("build helper");
            let dir = tempfile::tempdir().unwrap();
            for (product, stem) in build.products().iter().zip(["shop", "helper", "receipt"]) {
                std::fs::write(dir.path().join(format!("{stem}.js")), &product.javascript).unwrap();
                std::fs::write(
                    dir.path().join(format!("{stem}.d.ts")),
                    &product.declaration,
                )
                .unwrap();
            }
            let source = r#"
                (import "./receipt.js" (Receipt))
                (import "./shop.js" ((alias sell issue)))
                (bind (:Receipt :string) first (issue true "hello"))
                (bind (:Receipt :number) second (issue false 42))
                (match first ((Receipt:Issued value) value) (Receipt:Pending "pending"))
                (match second ((Receipt:Issued value) value) (Receipt:Pending 0))
            "#;
            let edges = [
                ClosureEdge {
                    specifier: "./receipt.js".into(),
                    target_module_id: "receipt".into(),
                },
                ClosureEdge {
                    specifier: "./shop.js".into(),
                    target_module_id: "shop".into(),
                },
            ];
            let analyzed = super::super::super::analyze_resolved_consumer(
                &compiler,
                source,
                "consumer",
                &edges,
                std::slice::from_ref(&build),
            )
            .expect("consumer checks");
            for consumer_mode in [Assertions::Checked, Assertions::Stripped] {
                let kernel =
                    crate::emitter::emit(&analyzed, consumer_mode == Assertions::Stripped).unwrap();
                let js = crate::codegen::emit_module_js(&kernel).unwrap();
                assert!(js.contains("issue(true,") && js.contains("issue(false,"));
                std::fs::write(dir.path().join("consumer.js"), js).unwrap();
                std::fs::write(dir.path().join("runtime.ts"), r#"
                    // @deno-types="./shop.d.ts"
                    import { sell } from "./shop.js";
                    // @deno-types="./helper.d.ts"
                    import { issue } from "./helper.js";
                    // @deno-types="./receipt.d.ts"
                    import { Receipt } from "./receipt.js";
                    import "./consumer.js";
                    const s: Receipt<string> = sell(true, "hello");
                    const n: Receipt<number> = issue(false, 42);
                    if (s.tag !== "Issued" || s.value !== "hello" || n.tag !== "Pending") throw new Error("wrong outcome");
                    if (sell !== issue || issue(false, "x") !== Receipt.Pending) throw new Error("wrong binding");
                    // @ts-expect-error argument must agree with the result type
                    const wrong: Receipt<number> = sell(true, "hello");
                    // @ts-expect-error boolean required
                    if (false) sell(1, "hello");
                    void wrong;
                "#).unwrap();
                for command in ["check", "run"] {
                    let output = std::process::Command::new("deno")
                        .args([
                            command,
                            "--no-config",
                            "--cached-only",
                            "--no-remote",
                            "--no-npm",
                            "runtime.ts",
                        ])
                        .current_dir(dir.path())
                        .output()
                        .expect("Deno required");
                    assert!(
                        output.status.success(),
                        "{command}: {}",
                        String::from_utf8_lossy(&output.stderr)
                    );
                }
            }
        }
    }
    const BILL: &str = r#"(import "./a.js" ((alias Receipt Bill))) (exports Bill)"#;
    const CATALOG: &str = r#"
        (import "./bill.js" ((alias Bill Through)))
        (import "./a.js" ((alias Receipt Direct)))
        (import "./b.js" ((alias Receipt Second)))
        (import "./a.js?copy=1" ((alias Receipt Query)))
        (import "./a.js#copy" ((alias Receipt Fragment)))
        (exports Through Direct Second Query Fragment)
    "#;

    fn unit(id: &str, source: &str, edges: &[(&str, &str)], frozen: bool) -> ClosureUnit {
        ClosureUnit {
            source: source.into(),
            options: Options {
                module_id: id.into(),
                assertions: Assertions::Checked,
                profile: if frozen {
                    Profile::FrozenOuter {
                        owner: "Receipt".into(),
                    }
                } else {
                    Profile::Mutable
                },
            },
            imports: edges
                .iter()
                .map(|(specifier, target)| ClosureEdge {
                    specifier: (*specifier).into(),
                    target_module_id: (*target).into(),
                })
                .collect(),
        }
    }

    fn fixture() -> ClosureInputs {
        ClosureInputs {
            current_module_id: "catalog".into(),
            units: vec![
                unit(
                    "catalog",
                    CATALOG,
                    &[
                        ("./bill.js", "bill"),
                        ("./a.js", "a"),
                        ("./b.js", "b"),
                        ("./a.js?copy=1", "query"),
                        ("./a.js#copy", "fragment"),
                    ],
                    false,
                ),
                unit("bill", BILL, &[("./a.js", "a")], false),
                unit("a", LEAF, &[], true),
                unit("b", LEAF, &[], true),
                unit("query", LEAF, &[], true),
                unit("fragment", LEAF, &[], true),
            ],
        }
    }

    #[test]
    fn closure_checks_all_inputs_and_products() {
        let compiler = ProducerCompiler::new();
        let inputs = fixture();
        let build = compiler.build_closure(&inputs).unwrap();
        compiler
            .verify_closure(&build, &inputs, build.products())
            .unwrap();
        assert!(
            ProducerCompiler::new()
                .verify_closure(&build, &inputs, build.products())
                .is_err()
        );
        let mut changed = inputs.clone();
        changed.units[0].imports[0].target_module_id = "b".into();
        assert!(
            compiler
                .verify_closure(&build, &changed, build.products())
                .is_err()
        );
        let mut products = build.products().to_vec();
        products[1].declaration.push(' ');
        assert!(compiler.verify_closure(&build, &inputs, &products).is_err());
        let graph = InterfaceGraph::from_json(&build.products()[0].wire).unwrap();
        let owner = |name: &str| match graph.module_export("catalog", name).unwrap() {
            BoundaryExport::Owner(e) => e.owner_ref.clone(),
            _ => panic!("expected owner"),
        };
        assert_eq!(owner("Through"), owner("Direct"));
        for name in ["Second", "Query", "Fragment"] {
            assert_ne!(owner("Direct"), owner(name));
        }
        assert_ne!(owner("Second"), owner("Query"));
        assert_ne!(owner("Query"), owner("Fragment"));
    }

    #[test]
    fn grounded_cycles_and_invalid_routes() {
        let compiler = ProducerCompiler::new();
        let inputs = ClosureInputs {
            current_module_id: "a".into(),
            units: vec![
                unit(
                    "a",
                    r#"(import "./b.js" ((alias B Unused)))
                    (import "./leaf.js" ((alias Receipt X))) (exports X)"#,
                    &[("./b.js", "b"), ("./leaf.js", "leaf")],
                    false,
                ),
                unit(
                    "b",
                    r#"(import "./a.js" ((alias X B))) (exports B)"#,
                    &[("./a.js", "a")],
                    false,
                ),
                unit("leaf", LEAF, &[], false),
            ],
        };
        compiler.build_closure(&inputs).unwrap();
        let mut bad = inputs.clone();
        bad.units[0].source = r#"(import "./b.js" ((alias B X))) (exports X)"#.into();
        bad.units[0].imports.pop();
        bad.units.pop();
        assert!(
            compiler
                .build_closure(&bad)
                .err()
                .unwrap()
                .contains("ungrounded")
        );
        let mut bad = fixture();
        bad.units[0].imports.pop();
        assert!(compiler.build_closure(&bad).is_err());
        let mut bad = fixture();
        bad.units.push(unit("detached", LEAF, &[], false));
        assert!(compiler.build_closure(&bad).is_err());
        let mut bad = fixture();
        bad.units.push(bad.units[1].clone());
        assert!(compiler.build_closure(&bad).is_err());
        let mut bad = fixture();
        bad.units[0].source = bad.units[0]
            .source
            .replace("Receipt Direct", "Private Direct");
        assert!(compiler.build_closure(&bad).is_err());
        let mut bad = fixture();
        bad.units[0].options.profile = Profile::FrozenOuter {
            owner: "Receipt".into(),
        };
        assert!(compiler.build_closure(&bad).is_err());
        let mut bad = fixture();
        bad.units[0]
            .source
            .push_str("(bind effect (console:log 1))");
        assert!(compiler.build_closure(&bad).is_err());
        let mut bad = fixture();
        bad.units[0].source = bad.units[0]
            .source
            .replace("Receipt Direct", "Receipt class");
        assert!(
            compiler
                .build_closure(&bad)
                .err()
                .unwrap()
                .contains("invalid binding")
        );
    }

    #[test]
    fn forwarding_preserves_each_owners_profile() {
        let inputs = ClosureInputs {
            current_module_id: "barrel".into(),
            units: vec![
                unit(
                    "barrel",
                    r#"(import "./leaf.js" ((alias Receipt Bill) (alias Partner Other)))
                       (exports Bill Other)"#,
                    &[("./leaf.js", "leaf")],
                    false,
                ),
                unit(
                    "leaf",
                    r#"(type (Receipt T) :constructors ((Issued :T value) Pending))
                       (type Partner :constructors ((Made :number count)))
                       (exports (type Receipt) (type Partner))"#,
                    &[],
                    true,
                ),
            ],
        };
        let build = ProducerCompiler::new().build_closure(&inputs).unwrap();
        let barrel = &build.products()[0];
        for product in [&barrel.javascript, &barrel.declaration] {
            assert!(product.contains("__lykn_adt_v2_owner_Bill"));
            assert!(product.contains("__lykn_adt_v1_owner_Other"));
            assert!(product.contains("__lykn_adt_v2_case_Receipt_Issued"));
            assert!(product.contains("__lykn_adt_v1_case_Partner_Made"));
        }
    }

    #[test]
    fn forwarding_lookup_uses_emitted_names_at_every_hop() {
        let inputs = ClosureInputs {
            current_module_id: "final".into(),
            units: vec![
                unit(
                    "final",
                    r#"(import "./bill.js" ((alias myBill Final))) (exports Final)"#,
                    &[("./bill.js", "bill")],
                    false,
                ),
                unit(
                    "bill",
                    r#"(import "./leaf.js" ((alias taxReceipt my-bill))) (exports my-bill)"#,
                    &[("./leaf.js", "leaf")],
                    false,
                ),
                unit(
                    "leaf",
                    r#"(type tax-receipt :constructors ((Issued :number value))) (exports (type tax-receipt))"#,
                    &[],
                    false,
                ),
            ],
        };
        let build = ProducerCompiler::new().build_closure(&inputs).unwrap();
        let graph = InterfaceGraph::from_json(&build.products()[0].wire).unwrap();
        let BoundaryExport::Owner(export) = graph.module_export("final", "Final").unwrap() else {
            panic!("expected owner")
        };
        assert_eq!(export.owner_ref.declaration_id, "tax-receipt");
        assert!(build.products()[0].javascript.contains("myBill as Final"));
        assert!(
            build.products()[1]
                .javascript
                .contains("taxReceipt as myBill")
        );
    }

    #[test]
    fn staged_forwarding_types_and_runtime() {
        staged_products(&fixture());
    }

    fn staged_products(inputs: &ClosureInputs) {
        let build = ProducerCompiler::new().build_closure(inputs).unwrap();
        let dir = tempfile::tempdir().unwrap();
        for (index, stem) in [(0, "catalog"), (1, "bill"), (2, "a"), (3, "b")] {
            let product = &build.products()[index];
            std::fs::write(dir.path().join(format!("{stem}.js")), &product.javascript).unwrap();
            std::fs::write(
                dir.path().join(format!("{stem}.d.ts")),
                &product.declaration,
            )
            .unwrap();
        }
        for product in &build.products()[4..] {
            assert_eq!(product.javascript, build.products()[2].javascript);
            assert_eq!(product.declaration, build.products()[2].declaration);
        }
        std::fs::write(
            dir.path().join("types.ts"),
            r#"
            import { Through, Direct, Second, Query, Fragment } from "./catalog.d.ts";
            const n: Through<number> = Direct.Issued(1);
            const s: Query<string> = Query.Issued("s");
            const p: Fragment<number> = Fragment.Pending;
            // @ts-expect-error the payload is a number
            n.value = "bad";
            // @ts-expect-error outer field is frozen
            n.value = 2;
            // @ts-expect-error distinct installation is nominal
            const wrong: Second<number> = n;
            void s; void p; void wrong;
        "#,
        )
        .unwrap();
        let check = std::process::Command::new("deno")
            .args([
                "check",
                "--no-config",
                "--cached-only",
                "--no-remote",
                "--no-npm",
                "types.ts",
            ])
            .current_dir(dir.path())
            .output()
            .expect("Deno required for declarations");
        assert!(
            check.status.success(),
            "{}",
            String::from_utf8_lossy(&check.stderr)
        );
        std::fs::write(
            dir.path().join("runtime.ts"),
            r#"
            import * as cat from "./catalog.js";
            import * as a from "./a.js";
            import * as b from "./b.js";
            import * as q from "./a.js?copy=1";
            import * as f from "./a.js#copy";
            const c = cat as any, x = a as any, y = b as any, z = q as any, w = f as any;
            function assert(ok: boolean) { if (!ok) throw new Error("identity mismatch"); }
            assert(c.Through === x.Receipt && c.Direct === x.Receipt);
            assert(c.Second === y.Receipt && c.Query === z.Receipt && c.Fragment === w.Receipt);
            const tokens = [x.__lykn_adt_v2_owner_Receipt, y.__lykn_adt_v2_owner_Receipt,
                z.__lykn_adt_v2_owner_Receipt, w.__lykn_adt_v2_owner_Receipt];
            assert(new Set(tokens).size === 4);
            assert(c.__lykn_adt_v2_owner_Through === tokens[0]);
            assert(c.__lykn_adt_v2_case_Through_Issued === x.__lykn_adt_v2_case_Receipt_Issued);
            assert(c.__lykn_adt_v2_case_Direct_Pending === x.__lykn_adt_v2_case_Receipt_Pending);
            assert(c.Through.Pending === c.Direct.Pending && Object.isFrozen(c.Direct.Issued(1)));
        "#,
        )
        .unwrap();
        let run = std::process::Command::new("deno")
            .args([
                "run",
                "--no-config",
                "--cached-only",
                "--no-remote",
                "--no-npm",
                "runtime.ts",
            ])
            .current_dir(dir.path())
            .output()
            .expect("Deno required for runtime");
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
    }
}
