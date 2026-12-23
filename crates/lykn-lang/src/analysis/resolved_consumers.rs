//! Strict consumers of in-process, rebuilt producer closures.
use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use super::{
    AnalyzedUnit, ClosureBuild, ClosureEdge, InterfaceMode, ProducerCompiler, analyze_inner,
};
use crate::ast::sexpr::SExpr;
use crate::codegen::names::emitted_identifier_key;
use crate::type_interfaces::{
    TypeGraph,
    versioned::{BoundaryExport, InterfaceGraph},
};
use crate::{classifier, reader, resolver};

type NamedImports = Vec<(String, Vec<(String, String)>)>;

fn imports(forms: &[SExpr]) -> Result<NamedImports, String> {
    fn reject_nested(form: &SExpr, root: bool) -> Result<(), String> {
        if let Some(parts) = form.as_list() {
            let head = parts.first().and_then(SExpr::as_atom);
            if matches!(
                head,
                Some(
                    "kernel:import"
                        | "kernel:export"
                        | "kernel:exports"
                        | "import-macros"
                        | "macro"
                )
            ) || (!root && matches!(head, Some("import" | "export" | "exports")))
            {
                return Err(
                    "resolved consumers require direct static module forms without macros".into(),
                );
            }
            for part in parts {
                reject_nested(part, false)?;
            }
        }
        Ok(())
    }
    let mut result = Vec::new();
    for form in forms {
        reject_nested(form, true)?;
        let Some(parts) = form.as_list() else {
            continue;
        };
        match parts.first().and_then(SExpr::as_atom) {
            Some("import") => {
                let Some(SExpr::String { value, .. }) = parts.get(1) else {
                    return Err("resolved imports require a literal specifier".into());
                };
                if !super::producer_verification::closure::valid_specifier(value)
                    || !(2..=3).contains(&parts.len())
                {
                    return Err(format!("unsupported resolved import {value:?}"));
                }
                let names = match parts.get(2) {
                    Some(names) => names
                        .as_list()
                        .filter(|names| !names.is_empty())
                        .ok_or("resolved imports require nonempty named bindings")?,
                    None => &[],
                };
                let mut bindings = Vec::new();
                for name in names {
                    let pair = if let Some(alias) = name.as_list() {
                        if alias.len() != 3 || alias[0].as_atom() != Some("alias") {
                            return Err("invalid imported alias".into());
                        }
                        (alias[1].as_atom(), alias[2].as_atom())
                    } else {
                        (name.as_atom(), name.as_atom())
                    };
                    let (Some(original), Some(local)) = pair else {
                        return Err("invalid imported name".into());
                    };
                    bindings.push((original.to_owned(), local.to_owned()));
                }
                result.push((value.clone(), bindings));
            }
            Some("import-macros" | "macro") => {
                return Err("resolved consumers do not support macro evaluation".into());
            }
            Some("export")
                if parts
                    .get(1)
                    .is_some_and(|p| matches!(p, SExpr::String { .. })) =>
            {
                return Err("resolved consumers do not support reexports yet".into());
            }
            _ => {}
        }
    }
    Ok(result)
}

/// Return every literal dependency, including imports with unused bindings.
pub fn source_imports(source: &str) -> Result<Vec<String>, String> {
    let forms = reader::read(source).map_err(|e| e.to_string())?;
    Ok(imports(&forms)?
        .into_iter()
        .map(|(s, _)| s)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect())
}

/// Analyze against authenticated, in-process builds. No wire graph can issue
/// authority on its own. The host must verify installed bytes before calling.
pub fn analyze_resolved_consumer(
    compiler: &ProducerCompiler,
    source: &str,
    module_id: &str,
    edges: &[ClosureEdge],
    builds: &[ClosureBuild],
) -> Result<AnalyzedUnit, String> {
    let forms = reader::read(source).map_err(|e| e.to_string())?;
    let named = imports(&forms)?;
    let mut targets = BTreeMap::new();
    for edge in edges {
        if targets
            .insert(edge.specifier.clone(), edge.target_module_id.clone())
            .is_some()
        {
            return Err(format!("duplicate resolved edge {:?}", edge.specifier));
        }
    }
    if targets.keys().cloned().collect::<BTreeSet<_>>()
        != named.iter().map(|(s, _)| s.clone()).collect()
    {
        return Err("resolved edges do not match source imports".into());
    }
    let mut modules = BTreeMap::<String, Value>::new();
    for build in builds {
        for product in compiler.verified_products(build)? {
            let wire: Value = serde_json::from_str(&product.wire).map_err(|e| e.to_string())?;
            for module in wire["modules"]
                .as_array()
                .ok_or("missing rebuilt modules")?
            {
                let id = module["moduleId"]
                    .as_str()
                    .ok_or("missing module ID")?
                    .to_owned();
                if let Some(previous) = modules.insert(id.clone(), module.clone())
                    && previous != *module
                {
                    return Err(format!("conflicting rebuilt module {id:?}"));
                }
            }
        }
    }
    if modules.contains_key(module_id) {
        return Err("consumer identity collides with a producer".into());
    }
    for target in targets.values() {
        if !modules.contains_key(target) {
            return Err(format!("missing rebuilt producer {target:?}"));
        }
    }
    modules.insert(module_id.to_owned(), json!({"moduleId":module_id,
        "imports":edges.iter().map(|e| json!({"specifier":e.specifier,"targetModuleId":e.target_module_id})).collect::<Vec<_>>(),
        "typeDefinitions":[],"callables":[],"exports":[]}));
    let wire = json!({"schema":"lykn.type-interfaces","version":2,"currentModuleId":module_id,
        "modules":modules.values().collect::<Vec<_>>()});
    let graph = InterfaceGraph::from_json(&wire.to_string()).map_err(|e| e.to_string())?;
    let mut locals = BTreeSet::new();
    for (specifier, bindings) in &named {
        for (original, local) in bindings {
            if !locals.insert(emitted_identifier_key(local)) {
                return Err(format!("duplicate or colliding local import {local:?}"));
            }
            if !matches!(
                graph
                    .resolve_export(specifier, original)
                    .map_err(|e| e.to_string())?,
                BoundaryExport::Owner(_)
            ) {
                return Err(format!("unsupported callable import {original:?}"));
            }
        }
    }
    let lowering = TypeGraph::for_nominal_lowering(&graph);
    let resolved = resolver::resolve(&forms);
    let classified = classifier::classify_with_options(
        &resolved,
        classifier::ClassifierOptions {
            strict: true,
            kernel_only: false,
        },
    )
    .map_err(|e| format!("{e:?}"))?;
    analyze_inner(
        classified,
        true,
        None,
        false,
        InterfaceMode::Resolved(&lowering, &graph),
    )
    .map_err(|e| e.to_string())
}
