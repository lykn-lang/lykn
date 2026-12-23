//! Local file adapter for rebuilt producer closures.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use lykn_lang::analysis::{
    self, Assertions, ClosureEdge, ClosureInputs, ClosureUnit, ProducerCompiler, ProducerOptions,
    Profile,
};
use serde::Deserialize;
use url::Url;

use crate::{
    compile::{self, CompileError},
    interface_sources::protect_inputs,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    modules: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    source: String,
    output: String,
    #[serde(default, deserialize_with = "present_profile")]
    profile: Option<SelectedProfile>,
    assertions: AssertionMode,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
enum SelectedProfile {
    Mutable {},
    FrozenOuter { owner: String },
}

fn present_profile<'de, D>(deserializer: D) -> Result<Option<SelectedProfile>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    SelectedProfile::deserialize(deserializer).map(Some)
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum AssertionMode {
    Checked,
    Stripped,
}

struct Module {
    source: PathBuf,
    output: Url,
    options: ProducerOptions,
}

fn invalid(message: impl std::fmt::Display) -> CompileError {
    CompileError::Analysis(format!("resolved modules: {message}"))
}

fn file_url(path: &Path) -> Result<Url, CompileError> {
    let absolute =
        std::path::absolute(path).map_err(|e| invalid(format!("{}: {e}", path.display())))?;
    Url::from_file_path(absolute).map_err(|()| invalid(format!("invalid path {}", path.display())))
}

fn read(path: &Path) -> Result<String, CompileError> {
    std::fs::read_to_string(path).map_err(|source| CompileError::Io {
        path: path.to_owned(),
        source,
    })
}

fn path(url: &Url) -> Result<PathBuf, CompileError> {
    url.to_file_path()
        .map_err(|()| invalid(format!("not a local file URL: {url}")))
}

fn canonical(path: &Path) -> Result<PathBuf, CompileError> {
    path.canonicalize().map_err(|source| CompileError::Io {
        path: path.to_owned(),
        source,
    })
}

fn physical_output(path: &Path) -> Result<PathBuf, CompileError> {
    let parent = path
        .parent()
        .ok_or_else(|| invalid("output has no parent"))?;
    let name = path
        .file_name()
        .ok_or_else(|| invalid("output has no file name"))?;
    let physical = canonical(parent)?.join(name);
    match physical.symlink_metadata() {
        Ok(meta) => {
            if !meta.is_file() {
                return Err(invalid(format!(
                    "not a regular file: {}",
                    physical.display()
                )));
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if meta.nlink() > 1 {
                    return Err(invalid(format!("linked output: {}", physical.display())));
                }
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(invalid(format!("{}: {e}", physical.display()))),
    }
    Ok(physical)
}

fn resolve(base: &Url, specifier: &str) -> Result<Url, CompileError> {
    let bare = specifier.split(['?', '#']).next().unwrap_or_default();
    if !(bare.starts_with("./") || bare.starts_with("../"))
        || !(bare.ends_with(".js") || bare.ends_with(".mjs"))
        || specifier.chars().any(|c| c == '\\' || c.is_control())
    {
        return Err(invalid(format!("unsupported import {specifier:?}")));
    }
    base.join(specifier).map_err(invalid)
}

fn manifest(file: &Path) -> Result<BTreeMap<String, Module>, CompileError> {
    let data: Manifest = serde_json::from_str(&read(file)?).map_err(invalid)?;
    let base = file_url(file)?;
    let mut result: BTreeMap<String, Module> = BTreeMap::new();
    let mut declarations = BTreeMap::<PathBuf, PathBuf>::new();
    let mut physical_modules = BTreeMap::<PathBuf, String>::new();
    let manifest_file = canonical(file)?;
    for entry in data.modules {
        let source_url = base.join(&entry.source).map_err(invalid)?;
        if source_url.query().is_some() || source_url.fragment().is_some() {
            return Err(invalid("source cannot contain a query or fragment"));
        }
        let source = canonical(&path(&source_url)?)?;
        if source.extension().is_none_or(|e| e != "lykn") {
            return Err(invalid("producer source must be .lykn"));
        }
        let output = base.join(&entry.output).map_err(invalid)?;
        let output_path = path(&output)?;
        if output_path
            .extension()
            .is_none_or(|e| e != "js" && e != "mjs")
        {
            return Err(invalid("producer output must be .js or .mjs"));
        }
        let profile = match entry.profile {
            None => Profile::Default,
            Some(SelectedProfile::Mutable {}) => Profile::Mutable,
            Some(SelectedProfile::FrozenOuter { owner }) => Profile::FrozenOuter { owner },
        };
        let assertions = match entry.assertions {
            AssertionMode::Checked => Assertions::Checked,
            AssertionMode::Stripped => Assertions::Stripped,
        };
        let id = output.to_string();
        let options = ProducerOptions {
            module_id: id.clone(),
            assertions,
            profile,
        };
        for prior in result.values() {
            if path(&prior.output)? == output_path
                && (prior.source != source
                    || prior.options.assertions != assertions
                    || prior.options.profile != options.profile)
            {
                return Err(invalid(format!(
                    "conflicting sources or profiles for {}",
                    output_path.display()
                )));
            }
        }
        let physical = physical_output(&output_path)?;
        let declaration = physical_output(&output_path.with_extension("d.ts"))?;
        if physical == manifest_file
            || declaration == manifest_file
            || physical == source
            || declaration == source
        {
            return Err(invalid(
                "producer output would overwrite a source or manifest",
            ));
        }
        if let Some(previous) = declarations.insert(declaration, physical.clone())
            && previous != physical
        {
            return Err(invalid(
                "different producer outputs share a declaration path",
            ));
        }
        let logical_path = output_path.to_string_lossy().into_owned();
        if let Some(previous) = physical_modules.insert(physical.clone(), logical_path.clone())
            && previous != logical_path
        {
            return Err(invalid("different URL paths alias one producer file"));
        }
        if result
            .insert(
                id.clone(),
                Module {
                    source,
                    output,
                    options,
                },
            )
            .is_some()
        {
            return Err(invalid(format!("duplicate module {id}")));
        }
    }
    for module in result.values() {
        let output = physical_output(&path(&module.output)?)?;
        let declaration = physical_output(&path(&module.output)?.with_extension("d.ts"))?;
        if result
            .values()
            .any(|other| other.source == output || other.source == declaration)
        {
            return Err(invalid("producer output would overwrite another source"));
        }
    }
    Ok(result)
}

fn closure(root: &Url, modules: &BTreeMap<String, Module>) -> Result<ClosureInputs, CompileError> {
    let mut pending = vec![root.to_string()];
    let mut seen = BTreeSet::new();
    let mut units = Vec::new();
    while let Some(id) = pending.pop() {
        if !seen.insert(id.clone()) {
            continue;
        }
        let module = modules
            .get(&id)
            .ok_or_else(|| invalid(format!("no source mapping for {id}")))?;
        let source = read(&module.source)?;
        let specs =
            analysis::producer_imports(&source).map_err(|e| invalid(format!("{id}: {e}")))?;
        let mut imports = Vec::new();
        for specifier in specs {
            let target = resolve(&module.output, &specifier)?.to_string();
            pending.push(target.clone());
            imports.push(ClosureEdge {
                specifier,
                target_module_id: target,
            });
        }
        units.push(ClosureUnit {
            source,
            options: module.options.clone(),
            imports,
        });
    }
    units.sort_by(|a, b| a.options.module_id.cmp(&b.options.module_id));
    Ok(ClosureInputs {
        current_module_id: root.to_string(),
        units,
    })
}

fn input_paths(
    file: &Path,
    modules: &BTreeMap<String, Module>,
) -> Result<BTreeSet<PathBuf>, CompileError> {
    let mut inputs = BTreeSet::new();
    inputs.insert(canonical(file)?);
    for module in modules.values() {
        inputs.insert(module.source.clone());
        let js = path(&module.output)?;
        for p in [js.clone(), js.with_extension("d.ts")] {
            if p.exists() {
                inputs.insert(canonical(&p)?);
            }
        }
    }
    Ok(inputs)
}

/// Stage one explicitly selected producer. No dependency code is executed.
pub(crate) fn stage(
    manifest_path: &Path,
    source: &Path,
    output: &Path,
) -> Result<(), CompileError> {
    let modules = manifest(manifest_path)?;
    let output_url = file_url(output)?;
    let selected = modules
        .get(output_url.as_str())
        .ok_or_else(|| invalid("output must have an unqualified manifest entry"))?;
    if selected.source != canonical(source)? {
        return Err(invalid("source does not match output mapping"));
    }
    let inputs = closure(&output_url, &modules)?;
    let compiler = ProducerCompiler::new();
    let build = compiler.build_closure(&inputs).map_err(invalid)?;
    compiler
        .verify_closure(&build, &inputs, build.products())
        .map_err(invalid)?;
    let product = build
        .products()
        .iter()
        .find(|p| p.module_id == output_url.as_str())
        .ok_or_else(|| invalid("missing product"))?;
    let mut protected = input_paths(manifest_path, &modules)?;
    // This operation explicitly replaces the selected output and its declaration.
    for p in [output.to_owned(), output.with_extension("d.ts")] {
        if p.exists() {
            let canonical_output = canonical(&p)?;
            if modules.values().any(|m| m.source == canonical_output)
                || canonical(manifest_path)? == canonical_output
            {
                return Err(invalid("output would overwrite source or manifest"));
            }
            protected.remove(&canonical_output);
        }
    }
    protect_inputs(output, &protected)?;
    write(output, &product.javascript)?;
    write(&output.with_extension("d.ts"), &product.declaration)
}

fn write(path: &Path, content: &str) -> Result<(), CompileError> {
    std::fs::write(path, content).map_err(|e| invalid(format!("writing {}: {e}", path.display())))
}

pub(crate) fn stage_selected(
    manifest: &Path,
    source: &Path,
    output: Option<&Path>,
) -> Result<(), CompileError> {
    let output =
        output.ok_or_else(|| invalid("--producer-modules requires an explicit -o output"))?;
    stage(manifest, source, output)
}

pub(crate) fn check(manifest: &Path, files: &[PathBuf]) -> Result<(), CompileError> {
    if files.len() != 1 {
        return Err(invalid("--resolved-modules requires one source"));
    }
    let source = read(&files[0])?;
    analyze(manifest, &files[0], None, &source)?;
    Ok(())
}

pub(crate) fn compile_consumer(
    manifest: &Path,
    file: &Path,
    output: Option<&Path>,
    stripped: bool,
) -> Result<(), CompileError> {
    let source = read(file)?;
    let unit = analyze(manifest, file, output, &source)?;
    let (javascript, declaration, warnings) =
        compile::emit_with_dts(&unit, Some(file), stripped, false)?;
    for warning in warnings {
        eprintln!("{warning}");
    }
    if let Some(output) = output {
        write(output, &javascript)?;
        if let Some(declaration) = declaration {
            write(&output.with_extension("d.ts"), &declaration)?;
        }
    } else {
        print!("{javascript}");
    }
    Ok(())
}

pub(crate) fn finish(result: Result<(), CompileError>) -> i32 {
    match result {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("error: {error}");
            1
        }
    }
}

pub(crate) fn analyze(
    manifest_path: &Path,
    source_path: &Path,
    output: Option<&Path>,
    source: &str,
) -> Result<analysis::AnalyzedUnit, CompileError> {
    if source_path.extension().is_none_or(|e| e != "lykn") {
        return Err(invalid("strict .lykn source required"));
    }
    let modules = manifest(manifest_path)?;
    let default = source_path.with_extension("js");
    let entry = file_url(output.unwrap_or(&default))?;
    let mut edges = Vec::new();
    let mut builds = Vec::new();
    let compiler = ProducerCompiler::new();
    for specifier in analysis::source_imports(source).map_err(invalid)? {
        let target = resolve(&entry, &specifier)?;
        let inputs = closure(&target, &modules)?;
        let build = compiler.build_closure(&inputs).map_err(invalid)?;
        compiler
            .verify_closure(&build, &inputs, build.products())
            .map_err(invalid)?;
        for product in build.products() {
            let module = &modules[&product.module_id];
            let js = path(&module.output)?;
            if read(&js)? != product.javascript
                || read(&js.with_extension("d.ts"))? != product.declaration
            {
                return Err(invalid(format!(
                    "stale producer {}; rebuild from its manifest entry",
                    module.output
                )));
            }
        }
        edges.push(ClosureEdge {
            specifier,
            target_module_id: target.to_string(),
        });
        builds.push(build);
    }
    if let Some(output) = output {
        if output.extension().is_none_or(|e| e != "js" && e != "mjs") {
            return Err(invalid("consumer output must be .js or .mjs"));
        }
        let mut inputs = input_paths(manifest_path, &modules)?;
        inputs.insert(canonical(source_path)?);
        protect_inputs(output, &inputs)?;
    }
    analysis::analyze_resolved_consumer(&compiler, source, entry.as_str(), &edges, &builds)
        .map_err(invalid)
}

#[cfg(test)]
mod tests {
    use super::Entry;

    #[test]
    fn omitted_profile_is_distinct_from_invalid_or_explicit_profiles() {
        let base = r#"{"source":"source.lykn","output":"source.js","assertions":"checked"}"#;
        assert!(
            serde_json::from_str::<Entry>(base)
                .unwrap()
                .profile
                .is_none()
        );
        for profile in [
            r#"null"#,
            r#"{}"#,
            r#"{"kind":"unknown"}"#,
            r#"{"kind":"mutable","owner":"Reading"}"#,
            r#"{"kind":"frozen-outer"}"#,
        ] {
            let input = format!(
                r#"{{"source":"source.lykn","output":"source.js","assertions":"checked","profile":{profile}}}"#
            );
            assert!(serde_json::from_str::<Entry>(&input).is_err(), "{input}");
        }
        for profile in [
            r#"{"kind":"mutable"}"#,
            r#"{"kind":"frozen-outer","owner":"Reading"}"#,
        ] {
            let input = format!(
                r#"{{"source":"source.lykn","output":"source.js","assertions":"checked","profile":{profile}}}"#
            );
            assert!(serde_json::from_str::<Entry>(&input).is_ok(), "{input}");
        }
    }
}
