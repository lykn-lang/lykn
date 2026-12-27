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

pub(super) fn imports(forms: &[SExpr]) -> Result<NamedImports, String> {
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
                if crate::fp::reserved_import(form) {
                    if crate::fp::import_bindings(form).is_none() {
                        return Err("@lykn/fp requires unique named operator imports".into());
                    }
                    continue;
                }
                if let Some((message, span)) = crate::semantic_roles::import_group_error(form) {
                    return Err(format!("{message} at {span}"));
                }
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
    let mut operations = BTreeMap::new();
    let mut sources = BTreeMap::new();
    for build in builds {
        let verified = compiler.verified_closure(build)?;
        for unit in verified.units {
            let id = &unit.options.module_id;
            if let Some(previous) = sources.insert(id.clone(), unit)
                && previous != unit
            {
                return Err(format!(
                    "conflicting rebuilt source or options for module {id:?}"
                ));
            }
        }
        for (owner, callable) in verified.operations {
            if let Some(previous) = operations.insert(owner.clone(), callable.clone())
                && previous != *callable
            {
                return Err(format!("conflicting rebuilt operation for {owner:?}"));
            }
        }
        for product in verified.products {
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
            graph
                .resolve_export(specifier, original)
                .map_err(|e| e.to_string())?;
        }
    }
    let lowering = TypeGraph::for_nominal_lowering(&graph);
    let resolved = resolver::resolve(&forms);
    let callable_locals = named
        .iter()
        .flat_map(|(specifier, bindings)| {
            bindings.iter().filter_map(|(original, local)| {
                matches!(
                    graph.resolve_export(specifier, original),
                    Ok(BoundaryExport::Callable(_))
                )
                .then_some(local.as_str())
            })
        })
        .collect::<Vec<_>>();
    // Resolve the same source without import declarations. A reference that
    // becomes unbound can only have come from the import. This preserves the
    // resolver's existing rules for nested scopes and initializer visibility.
    let is_import = |form: &SExpr| {
        form.as_list()
            .and_then(|p| p.first())
            .and_then(SExpr::as_form_head)
            == Some("import")
    };
    let without_imports = forms
        .iter()
        .filter(|f| !is_import(f))
        .cloned()
        .collect::<Vec<_>>();
    let without_imports = resolver::resolve(&without_imports);
    let mut imported_refs = std::collections::HashSet::new();
    fn collect_refs(
        full: &SExpr,
        without: &SExpr,
        names: &[&str],
        direct_head: bool,
        out: &mut std::collections::HashSet<(u32, u32)>,
    ) -> Result<(), String> {
        use crate::ast::sexpr::NameRes;
        if full.name_res() == NameRes::BindingRef
            && without.name_res() == NameRes::Unresolved
            && full.as_atom().is_some_and(|name| names.contains(&name))
        {
            if !direct_head {
                return Err(format!(
                    "imported callable must remain a direct call or composition stage: {} at {}",
                    full.as_atom().unwrap_or_default(),
                    full.span()
                ));
            }
            let start = full.span().start;
            out.insert((start.line, start.column));
        }
        if let (Some(a), Some(b)) = (full.as_list(), without.as_list()) {
            let intrinsic = a.first().is_some_and(|head| {
                matches!(
                    head.name_res(),
                    crate::ast::sexpr::NameRes::IntrinsicBind
                        | crate::ast::sexpr::NameRes::IntrinsicKleisli
                        | crate::ast::sexpr::NameRes::IntrinsicForward
                )
            });
            for (index, (a, b)) in a.iter().zip(b).enumerate() {
                collect_refs(a, b, names, index == 0 || intrinsic, out)?;
            }
        }
        Ok(())
    }
    for (full, without) in resolved
        .iter()
        .filter(|f| !is_import(f))
        .zip(&without_imports)
    {
        collect_refs(full, without, &callable_locals, false, &mut imported_refs)?;
    }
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
        InterfaceMode::Resolved(&lowering, &graph, Some(&imported_refs), Some(&operations)),
    )
    .map_err(|e| e.to_string())
}
