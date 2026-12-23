//! Local-file adapter for v1. Validate the source graph and reproduce
//! dependencies in memory. Never load a producer to discover its exports.
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use lykn_lang::analysis::AnalyzedUnit;
use lykn_lang::ast::sexpr::SExpr;
use lykn_lang::type_interfaces::TypeGraph;
use url::Url;

use crate::compile::{self, CompileError};

fn invalid(message: impl std::fmt::Display) -> CompileError {
    CompileError::Analysis(format!("typeInterfaces: {message}"))
}

fn read(path: &Path) -> Result<String, CompileError> {
    std::fs::read_to_string(path).map_err(|source| CompileError::Io {
        path: path.to_owned(),
        source,
    })
}

/// Reject executable discovery before expansion. The shared analyzer
/// verifies the complete static edge set once it has resolved the forms.
pub(crate) fn check_forms(forms: &[SExpr], graph: &TypeGraph) -> Result<(), CompileError> {
    for form in forms {
        let Some(values) = form.as_list() else {
            continue;
        };
        let reason = match values.first().and_then(SExpr::as_atom) {
            Some("macro" | "import-macros") => {
                "requires macro evaluation, unavailable on the v1 file route"
            }
            Some("import") if !matches!(values.get(1), Some(SExpr::String { .. })) => {
                "needs a literal import specifier"
            }
            _ => continue,
        };
        return Err(invalid(format!(
            "module {:?} {reason}",
            graph.current_module_id()
        )));
    }
    Ok(())
}

fn file_url(path: &Path) -> Result<Url, CompileError> {
    let absolute = std::path::absolute(path).map_err(|source| CompileError::Io {
        path: path.to_owned(),
        source,
    })?;
    Url::from_file_path(absolute)
        .map_err(|()| invalid(format!("invalid file path {}", path.display())))
}

fn local_dependency(base: &Url, specifier: &str) -> Result<Url, CompileError> {
    if !(specifier.starts_with("./") || specifier.starts_with("../")) || specifier.contains('\\') {
        return Err(invalid(format!(
            "the v1 file adapter needs a relative JS import, found {specifier:?}"
        )));
    }
    let url = base
        .join(specifier)
        .map_err(|e| invalid(format!("{specifier:?}: {e}")))?;
    if !(url.path().ends_with(".js") || url.path().ends_with(".mjs")) {
        return Err(invalid(format!(
            "expected a local .js or .mjs producer at {specifier:?}"
        )));
    }
    Ok(url)
}

// Preserve queries and fragments. Only convert the URL to a path for reads.
fn resolve(graph: &TypeGraph, entry: Url) -> Result<BTreeMap<String, Url>, CompileError> {
    let mut by_id = BTreeMap::new();
    let mut by_url = BTreeMap::new();
    let mut pending = vec![(graph.current_module_id().to_owned(), entry)];
    while let Some((id, url)) = pending.pop() {
        if let Some(prior) = by_id.get(&id) {
            if prior != &url {
                return Err(invalid(format!(
                    "module {id:?} resolves to both {prior} and {url}"
                )));
            }
            continue;
        }
        if let Some(other) = by_url.insert(url.clone(), id.clone()) {
            return Err(invalid(format!(
                "{url} has two module identities {other:?} and {id:?}"
            )));
        }
        let module = graph
            .module(&id)
            .ok_or_else(|| invalid(format!("unresolved module {id:?}")))?;
        for edge in &module.imports {
            pending.push((
                edge.target_module_id.clone(),
                local_dependency(&url, &edge.specifier)?,
            ));
        }
        by_id.insert(id, url);
    }
    Ok(by_id)
}

fn verify_producer(graph: &TypeGraph, url: &Url) -> Result<(), CompileError> {
    let output = url
        .to_file_path()
        .map_err(|()| invalid(format!("not a local file: {url}")))?;
    let path = output.with_extension("lykn");
    let source = read(&path)?;
    let unit = compile::prepare_interface_source(&source, &path, graph)?;
    let actual = read(&output)?;
    // Both checked and stripped v1 products preserve the same nominal ABI.
    // Neither mode establishes a trusted helper return.
    let (checked, declaration, _) = compile::emit_with_dts(&unit, Some(&path), false, false)?;
    if actual != checked && actual != compile::emit_with_dts(&unit, Some(&path), true, false)?.0 {
        return Err(invalid(format!(
            "stale JavaScript for module {:?} at {url}. Recompile {} with the matching v1 graph",
            graph.current_module_id(),
            path.display()
        )));
    }
    let dts = output.with_extension("d.ts");
    if let Some(expected) = declaration
        && read(&dts)? != expected
    {
        return Err(invalid(format!(
            "stale declaration at {}. Recompile {}",
            dts.display(),
            path.display()
        )));
    }
    Ok(())
}

/// Reject writes that would invalidate an input after it has been verified.
/// Use file identity as well as paths so a link cannot alias a producer.
pub(crate) fn protect_inputs(
    output: &Path,
    inputs: &BTreeSet<std::path::PathBuf>,
) -> Result<(), CompileError> {
    for destination in [output.to_owned(), output.with_extension("d.ts")] {
        let meta = match destination.symlink_metadata() {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(source) => {
                return Err(CompileError::Io {
                    path: destination,
                    source,
                });
            }
        };
        if !meta.is_file() {
            return Err(invalid(format!(
                "expected a regular output file at {}",
                destination.display()
            )));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if meta.nlink() > 1 {
                return Err(invalid(format!(
                    "output {} has multiple links",
                    destination.display()
                )));
            }
        }
        let path = destination
            .canonicalize()
            .map_err(|source| CompileError::Io {
                path: destination,
                source,
            })?;
        if inputs.contains(&path) {
            return Err(invalid(format!(
                "output would overwrite an input at {}",
                path.display()
            )));
        }
    }
    Ok(())
}

/// Validate the complete graph before writing any entry output.
pub(crate) fn analyze(
    metadata: &Path,
    source_path: &Path,
    output: Option<&Path>,
    source: &str,
) -> Result<AnalyzedUnit, CompileError> {
    let graph = TypeGraph::from_json(&read(metadata)?)?;
    let unit = compile::prepare_interface_source(source, source_path, &graph)?;
    let default_output = source_path.with_extension("js");
    let modules = resolve(&graph, file_url(output.unwrap_or(&default_output))?)?;
    let mut inputs = BTreeSet::new();
    let mut remember = |path: &Path| -> Result<(), CompileError> {
        inputs.insert(path.canonicalize().map_err(|source| CompileError::Io {
            path: path.to_owned(),
            source,
        })?);
        Ok(())
    };
    remember(source_path)?;
    remember(metadata)?;
    for (id, url) in modules {
        if id != graph.current_module_id() {
            verify_producer(&graph.for_module(&id)?, &url)?;
            let js = url
                .to_file_path()
                .map_err(|()| invalid(format!("invalid path {url}")))?;
            remember(&js)?;
            remember(&js.with_extension("lykn"))?;
            let dts = js.with_extension("d.ts");
            if dts.exists() {
                remember(&dts)?;
            }
        }
    }
    if let Some(path) = output {
        protect_inputs(path, &inputs)?;
    }
    Ok(unit)
}
