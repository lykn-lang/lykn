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
use crate::type_interfaces::versioned::{BoundaryExport, InterfaceGraph};
use crate::{binding, reader};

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
}

impl ClosureBuild {
    pub fn products(&self) -> &[ClosureProduct] {
        &self.products
    }
}

impl ProducerCompiler {
    pub(crate) fn verified_products<'a>(
        &self,
        build: &'a ClosureBuild,
    ) -> Result<&'a [ClosureProduct], String> {
        self.verify_closure(build, &build.inputs, &build.products)?;
        Ok(&build.products)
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
    if heads.iter().all(|h| matches!(h, Some("type" | "exports"))) && heads.contains(&Some("type"))
    {
        return Ok(SourceKind::Definition);
    }
    let mut imports = Vec::new();
    let mut exports = Vec::new();
    let mut specifiers = Vec::new();
    let mut locals = BTreeSet::new();
    let mut exported = BTreeSet::new();
    for (form, head) in forms.iter().zip(heads) {
        let parts = form.as_list().ok_or("expected a forwarding form")?;
        match head {
            Some("import") => {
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
        if !imports.iter().any(|i| i.local == *name) {
            return Err(format!("export {name:?} is not an imported local"));
        }
    }
    if specifiers.is_empty() {
        return Err("forwarding unit requires a static dependency".into());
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
                SourceKind::Forward { specifiers, .. } => {
                    if !matches!(unit.options.profile, Profile::Mutable) {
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
                SourceKind::Forward {
                    imports,
                    exports,
                    specifiers,
                } => forward_product(
                    id,
                    imports,
                    exports,
                    specifiers,
                    &units,
                    &kinds,
                    &definitions,
                )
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
fn resolve_binding(
    id: &str,
    name: &str,
    units: &BTreeMap<String, &ClosureUnit>,
    kinds: &BTreeMap<String, SourceKind>,
    definitions: &BTreeMap<String, ProducerBuild>,
) -> Result<(Export, u8), String> {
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
        match kinds
            .get(&id)
            .ok_or_else(|| format!("missing module {id:?}"))?
        {
            SourceKind::Definition => {
                let graph =
                    InterfaceGraph::from_json(&definitions[&id].wire).map_err(|e| e.to_string())?;
                let BoundaryExport::Owner(export) = graph
                    .module_export(&id, &name)
                    .map_err(|e| format!("module {id:?} export {name:?}: {e}"))?
                else {
                    return Err(format!("unsupported callable export {name:?}"));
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
                return Ok((result, version));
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
                let edge = units[&id]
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
    units: &BTreeMap<String, &ClosureUnit>,
    kinds: &BTreeMap<String, SourceKind>,
    definitions: &BTreeMap<String, ProducerBuild>,
) -> Result<ClosureProduct, String> {
    let edge_target = |specifier: &str| -> Result<&str, String> {
        units[id]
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
        let (export, version) =
            resolve_binding(target, &import.imported, units, kinds, definitions).map_err(|e| {
                format!(
                    "import {:?} from {:?}: {e}",
                    import.imported, import.specifier
                )
            })?;
        resolved.insert(import.local.clone(), (import, export, version));
    }
    for name in exports {
        let (import, original, version) = resolved.get(name).ok_or("missing forwarding binding")?;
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

    const LEAF: &str = "(type (Receipt T) (Issued :T value) Pending) (exports (type Receipt))";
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
                    r#"(type (Receipt T) (Issued :T value) Pending)
                       (type Partner (Made :number count))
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
                    r#"(type tax-receipt (Issued :number value)) (exports (type tax-receipt))"#,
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
