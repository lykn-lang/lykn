//! Compilation pipeline — reads lykn source and emits kernel JSON or JavaScript.
//!
//! The pipeline is: read -> expand -> classify -> analyze -> emit -> codegen.

use std::collections::HashMap;
use std::io::Write;
use std::path::Path;

use lykn_lang::analysis;
use lykn_lang::classifier;
use lykn_lang::codegen;
use lykn_lang::diagnostics::Severity;
use lykn_lang::emitter;
use lykn_lang::expander;
use lykn_lang::reader;
use lykn_lang::resolver;

/// Errors that can occur during compilation.
#[derive(Debug, thiserror::Error)]
pub enum CompileError {
    /// An I/O error occurred while reading a source file.
    #[error("error reading {}: {source}", path.display())]
    Io {
        path: std::path::PathBuf,
        source: std::io::Error,
    },

    /// A language-level error (reader or expander).
    #[error("{0}")]
    Lang(#[from] lykn_lang::error::LyknError),

    /// Invalid explicit import metadata.
    #[error(transparent)]
    Interfaces(#[from] lykn_lang::type_interfaces::InterfaceError),

    /// A classification or static-analysis error.
    #[error("{0}")]
    Analysis(String),

    /// An isolated frozen-outer trial package could not be written.
    #[error("could not write frozen-outer-v2 package at {}: {source}", path.display())]
    TrialPackageIo {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
}

/// DD-58 classifier mode for a source file, keyed on its extension.
///
/// `.lykn` surface files (and in-memory sources with no path) compile under
/// **strict** mode: the 5 kernel-only declaration forms (`const`/`let`/`var`/
/// `function`/`function*`) without the `kernel:` prefix are rejected. `.lyk`
/// kernel files are **exempt** — strict is a surface-only rule.
fn classifier_options_for(file_path: Option<&Path>) -> classifier::ClassifierOptions {
    let is_lyk = file_path
        .and_then(Path::extension)
        .is_some_and(|e| e == "lyk");
    classifier::ClassifierOptions {
        strict: !is_lyk,
        kernel_only: false,
    }
}

fn validate_compile_forms(forms: &[lykn_lang::ast::sexpr::SExpr]) -> Result<(), CompileError> {
    crate::validation::first_compile_validation_group(forms).map_or(Ok(()), |diagnostics| {
        Err(CompileError::Analysis(
            diagnostics
                .iter()
                .map(|d| format!("{d}"))
                .collect::<Vec<_>>()
                .join("\n"),
        ))
    })
}

/// Compile a `.lykn` source file through the full pipeline.
///
/// Returns the compiled output as a string: either kernel JSON (when
/// `kernel_json_only` is `true`) or JavaScript (by bridging through Deno).
#[cfg(test)]
pub fn compile_file(
    path: &Path,
    strip_assertions: bool,
    kernel_json_only: bool,
) -> Result<String, CompileError> {
    let source = std::fs::read_to_string(path).map_err(|e| CompileError::Io {
        path: path.to_path_buf(),
        source: e,
    })?;

    compile_source(&source, Some(path), strip_assertions, kernel_json_only)
}

/// Compile a file with a callback for literal module operands encountered by
/// code generation. This is used by standalone `run` to diagnose source imports
/// that require a workspace package graph while preserving normal compilation.
pub fn compile_file_with_module_specifier_resolver(
    path: &Path,
    strip_assertions: bool,
    kernel_json_only: bool,
    resolver: lykn_lang::codegen::format::ModuleSpecifierResolver,
) -> Result<String, CompileError> {
    let source = std::fs::read_to_string(path).map_err(|e| CompileError::Io {
        path: path.to_path_buf(),
        source: e,
    })?;
    compile_source_with_module_specifier_resolver(
        &source,
        Some(path),
        strip_assertions,
        kernel_json_only,
        resolver,
    )
}

/// Prepare and analyze lykn source under the DD-58 mode for `file_path`
/// (strict for `.lykn`, exempt `.lyk`), without codegen.
///
/// Used by `lykn check` so it enforces the same semantic checks as
/// `lykn compile`/`build` while retaining its no-emission behavior.
pub fn check_strict(source: &str, file_path: &Path) -> Result<(), CompileError> {
    analyze_source(source, file_path).map(|_| ())
}

pub(crate) fn analyze_source(
    source: &str,
    file_path: &Path,
) -> Result<analysis::AnalyzedUnit, CompileError> {
    prepare_source(
        source,
        Some(file_path),
        classifier_options_for(Some(file_path)),
    )
}

/// Check strict Source with the opt-in frozen-outer producer profile.
pub fn check_strict_with_frozen_outer(
    source: &str,
    file_path: &Path,
    owner_name: &str,
) -> Result<(), CompileError> {
    prepare_source_with_frozen_outer(
        source,
        Some(file_path),
        classifier_options_for(Some(file_path)),
        Some(owner_name),
        true,
    )
    .map(|_| ())
}

/// Read, expand, resolve, validate, classify and analyze a source unit before
/// any emission path consumes it.
fn prepare_source(
    source: &str,
    file_path: Option<&Path>,
    classify_opts: classifier::ClassifierOptions,
) -> Result<analysis::AnalyzedUnit, CompileError> {
    prepare_source_with_frozen_outer(source, file_path, classify_opts, None, false)
}

fn prepare_source_with_frozen_outer(
    source: &str,
    file_path: Option<&Path>,
    classify_opts: classifier::ClassifierOptions,
    frozen_outer_owner: Option<&str>,
    allow_frozen_outer_export: bool,
) -> Result<analysis::AnalyzedUnit, CompileError> {
    prepare_unit(
        source,
        file_path,
        classify_opts,
        frozen_outer_owner,
        allow_frozen_outer_export,
        None,
    )
}

pub(crate) fn prepare_interface_source(
    source: &str,
    path: &Path,
    graph: &lykn_lang::type_interfaces::TypeGraph,
) -> Result<analysis::AnalyzedUnit, CompileError> {
    if !path
        .extension()
        .is_some_and(|extension| extension == "lykn")
    {
        return Err(CompileError::Analysis(
            "--type-interfaces requires strict .lykn source".into(),
        ));
    }
    prepare_unit(
        source,
        Some(path),
        classifier_options_for(Some(path)),
        None,
        false,
        Some(graph),
    )
}

fn prepare_unit(
    source: &str,
    file_path: Option<&Path>,
    classify_opts: classifier::ClassifierOptions,
    frozen_outer_owner: Option<&str>,
    allow_frozen_outer_export: bool,
    graph: Option<&lykn_lang::type_interfaces::TypeGraph>,
) -> Result<analysis::AnalyzedUnit, CompileError> {
    if frozen_outer_owner.is_some() && !(classify_opts.strict && !classify_opts.kernel_only) {
        return Err(CompileError::Analysis(
            "frozen-outer-v2 requires strict `.lykn` Source".to_owned(),
        ));
    }
    let forms = reader::read(source)?;
    let strict_source = classify_opts.strict && !classify_opts.kernel_only;
    if let Some(graph) = graph {
        crate::interface_sources::check_forms(&forms, graph)?;
    }
    if frozen_outer_owner.is_some() && contains_user_macro_invocation(&forms) {
        return Err(CompileError::Analysis(
            "frozen-outer-v2 does not accept user macro invocations".to_owned(),
        ));
    }
    let authored_profile_owner_span = if let Some(owner_name) = frozen_outer_owner {
        let spans = forms
            .iter()
            .filter_map(|form| {
                direct_source_type_name(form)
                    .filter(|name| *name == owner_name)
                    .map(|_| form.span())
            })
            .collect::<Vec<_>>();
        match spans.as_slice() {
            [span] => Some(*span),
            [] => {
                return Err(CompileError::Analysis(format!(
                    "frozen-outer-v2 owner `{owner_name}` must name one direct authored top-level type declaration"
                )));
            }
            _ => {
                return Err(CompileError::Analysis(format!(
                    "frozen-outer-v2 owner `{owner_name}` is ambiguous in authored top-level declarations"
                )));
            }
        }
    } else {
        None
    };
    let mut direct_type_spans = Vec::new();
    if strict_source && classifier::has_parametric_declaration_candidate(&forms) {
        let source_forms = resolver::resolve(&forms);
        let diagnostics = classifier::validate_parametric_declaration_source(&source_forms);
        if !diagnostics.is_empty() {
            return Err(CompileError::Analysis(
                diagnostics
                    .iter()
                    .map(|diagnostic| format!("{diagnostic}"))
                    .collect::<Vec<_>>()
                    .join("\n"),
            ));
        }
        direct_type_spans
            .extend(resolved_parametric_declarations(&source_forms).map(|form| form.span()));
    }
    let imports: Option<HashMap<String, String>> =
        crate::config::read_effective_project_config_optional()
            .map(|c| c.imports.into_iter().collect());
    let forms = expander::expand(forms, file_path, imports.as_ref())?;
    // Resolve before checking macro-produced generic declarations so a
    // lexically bound `type` remains an ordinary call after expansion.
    let forms = resolver::resolve(&forms);
    if let (Some(owner_name), Some(authored_span)) =
        (frozen_outer_owner, authored_profile_owner_span)
    {
        let selected = forms
            .iter()
            .filter(|form| direct_source_type_name(form).is_some_and(|name| name == owner_name))
            .collect::<Vec<_>>();
        if selected.len() != 1 || selected[0].span() != authored_span {
            return Err(CompileError::Analysis(format!(
                "frozen-outer-v2 owner `{owner_name}` must resolve to its one direct authored declaration; macro-produced or duplicate declarations are unsupported"
            )));
        }
    }
    if strict_source
        && let Some(declaration) = resolved_parametric_declarations(&forms)
            .find(|form| !direct_type_spans.contains(&form.span()))
    {
        return Err(CompileError::Analysis(format!(
            "parametric type module: generic declarations must be written directly at module scope at {}",
            declaration.span()
        )));
    }
    // DD-61 §A1/§A3: resolve names (tag atoms) so dispatch sites consume the
    // tag via `as_form_head` — a lexically bound head is no longer a form.
    expander::validate_reader_intent(&forms)?;
    validate_compile_forms(&forms)?;
    let classified = classifier::classify_with_options(&forms, classify_opts).map_err(|diags| {
        CompileError::Analysis(
            diags
                .iter()
                .map(|d| format!("{d}"))
                .collect::<Vec<_>>()
                .join("\n"),
        )
    })?;

    let analyzed = if let Some(interfaces) = graph {
        analysis::analyze_strict_source_with_interfaces(classified, interfaces)
    } else if classify_opts.strict && !classify_opts.kernel_only {
        if let Some(owner_name) = frozen_outer_owner {
            if allow_frozen_outer_export {
                analysis::analyze_strict_source_with_exported_frozen_outer(classified, owner_name)
            } else {
                analysis::analyze_strict_source_with_frozen_outer(classified, owner_name)
            }
        } else {
            analysis::analyze_strict_source(classified)
        }
    } else {
        analysis::analyze(classified)
    };
    analyzed.map_err(|failure| CompileError::Analysis(failure.to_string()))
}

/// Compile one source file through the opt-in frozen-outer producer profile.
/// The returned JavaScript has no companion declaration output.
pub fn compile_source_with_frozen_outer(
    source: &str,
    file_path: &Path,
    strip_assertions: bool,
    owner_name: &str,
) -> Result<String, CompileError> {
    let unit = prepare_source_with_frozen_outer(
        source,
        Some(file_path),
        classifier_options_for(Some(file_path)),
        Some(owner_name),
        false,
    )?;
    for diag in unit.diagnostics() {
        if diag.severity == Severity::Warning {
            eprintln!("{diag}");
        }
    }
    let kernel = emitter::emit(&unit, strip_assertions)?;
    Ok(codegen::emit_module_js(&kernel)?)
}

/// Compile the selected explicitly exported owner and companion declaration
/// file for the isolated F1.2 package route.
pub fn compile_source_with_exported_frozen_outer(
    source: &str,
    file_path: &Path,
    strip_assertions: bool,
    owner_name: &str,
) -> Result<(String, String), CompileError> {
    let unit = prepare_source_with_frozen_outer(
        source,
        Some(file_path),
        classifier_options_for(Some(file_path)),
        Some(owner_name),
        true,
    )?;
    if !unit.is_public_frozen_outer_owner(owner_name) {
        return Err(CompileError::Analysis(format!(
            "frozen-outer-v2 package output requires an explicit `(exports (type {owner_name}))` request"
        )));
    }
    for diagnostic in unit.diagnostics() {
        if diagnostic.severity == Severity::Warning {
            eprintln!("{diagnostic}");
        }
    }
    let kernel = emitter::emit(&unit, strip_assertions)?;
    let javascript = codegen::emit_module_js(&kernel)?;
    let (declarations, warnings) =
        emitter::dts::emit_dts_module(&unit, &file_path.display().to_string());
    for warning in warnings {
        eprintln!("{warning}");
    }
    if declarations.is_empty() {
        return Err(CompileError::Analysis(
            "frozen-outer-v2 package output did not produce declarations".to_owned(),
        ));
    }
    Ok((javascript, declarations))
}

/// Create a fresh, isolated package directory for one compiled v2 owner.
/// Package metadata is installed last, so incomplete output is never a valid
/// package. The destination must not already exist.
pub fn write_frozen_outer_package(
    out_dir: &Path,
    javascript: &str,
    declarations: &str,
) -> Result<(), CompileError> {
    let parent = out_dir
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if !parent.is_dir() {
        return Err(CompileError::TrialPackageIo {
            path: parent.to_path_buf(),
            source: std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "parent directory does not exist",
            ),
        });
    }
    let canonical_parent =
        parent
            .canonicalize()
            .map_err(|source| CompileError::TrialPackageIo {
                path: parent.to_path_buf(),
                source,
            })?;
    let Some(final_name) = out_dir.file_name().filter(|name| !name.is_empty()) else {
        return Err(CompileError::Analysis(
            "frozen-outer-v2 output must name a fresh package directory".to_owned(),
        ));
    };
    let canonical_destination = canonical_parent.join(final_name);
    if is_ordinary_build_or_dist_destination(&canonical_destination) {
        return Err(CompileError::Analysis(
            "frozen-outer-v2 trial output cannot target an ordinary `target/lykn/build` or `target/lykn/dist` path".to_owned(),
        ));
    }
    std::fs::create_dir(out_dir).map_err(|source| CompileError::TrialPackageIo {
        path: out_dir.to_path_buf(),
        source,
    })?;
    let mut cleanup = TrialPackageCleanup {
        path: out_dir.to_path_buf(),
        owned_files: Vec::new(),
        committed: false,
    };
    write_new_package_file(&out_dir.join("mod.js"), javascript.as_bytes(), &mut cleanup)?;
    write_new_package_file(
        &out_dir.join("mod.d.ts"),
        declarations.as_bytes(),
        &mut cleanup,
    )?;
    const PACKAGE_JSON: &str = concat!(
        "{\n",
        "  \"name\": \"@lykn-trial/frozen-outer\",\n",
        "  \"version\": \"0.0.0\",\n",
        "  \"private\": true,\n",
        "  \"type\": \"module\",\n",
        "  \"exports\": {\n",
        "    \".\": {\n",
        "      \"types\": \"./mod.d.ts\",\n",
        "      \"import\": \"./mod.js\"\n",
        "    }\n",
        "  }\n",
        "}\n"
    );
    write_new_package_file(
        &out_dir.join("package.json"),
        PACKAGE_JSON.as_bytes(),
        &mut cleanup,
    )?;
    cleanup.committed = true;
    Ok(())
}

fn is_ordinary_build_or_dist_destination(path: &Path) -> bool {
    let parts = path
        .components()
        .filter_map(|component| component.as_os_str().to_str())
        .collect::<Vec<_>>();
    parts.windows(3).any(|window| {
        window[0] == "target" && window[1] == "lykn" && matches!(window[2], "build" | "dist")
    })
}

fn write_new_package_file(
    path: &Path,
    contents: &[u8],
    cleanup: &mut TrialPackageCleanup,
) -> Result<(), CompileError> {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|source| CompileError::TrialPackageIo {
            path: path.to_path_buf(),
            source,
        })?;
    cleanup.owned_files.push(path.to_path_buf());
    file.write_all(contents)
        .and_then(|()| file.write_all(b"\n"))
        .map_err(|source| CompileError::TrialPackageIo {
            path: path.to_path_buf(),
            source,
        })
}

struct TrialPackageCleanup {
    path: std::path::PathBuf,
    owned_files: Vec<std::path::PathBuf>,
    committed: bool,
}

impl Drop for TrialPackageCleanup {
    fn drop(&mut self) {
        if !self.committed {
            for file in &self.owned_files {
                let _ = std::fs::remove_file(file);
            }
            let _ = std::fs::remove_dir(&self.path);
        }
    }
}

fn resolved_parametric_declarations(
    forms: &[lykn_lang::ast::sexpr::SExpr],
) -> impl Iterator<Item = &lykn_lang::ast::sexpr::SExpr> {
    forms.iter().filter(|form| {
        let Some(values) = form.as_list() else {
            return false;
        };
        values
            .first()
            .and_then(lykn_lang::ast::sexpr::SExpr::as_form_head)
            == Some("type")
            && values.get(1).is_some_and(|head| head.as_list().is_some())
    })
}

fn direct_source_type_name(form: &lykn_lang::ast::sexpr::SExpr) -> Option<&str> {
    let values = form.as_list()?;
    if values
        .first()
        .and_then(lykn_lang::ast::sexpr::SExpr::as_form_head)
        != Some("type")
    {
        return None;
    }
    let declaration_head = values.get(1)?;
    declaration_head.as_atom().or_else(|| {
        declaration_head
            .as_list()
            .and_then(|parts| parts.first())
            .and_then(lykn_lang::ast::sexpr::SExpr::as_atom)
    })
}

fn contains_user_macro_invocation(forms: &[lykn_lang::ast::sexpr::SExpr]) -> bool {
    use lykn_lang::ast::sexpr::SExpr;

    fn head_name(form: &SExpr) -> Option<&str> {
        form.as_list()
            .and_then(|values| values.first())
            .and_then(SExpr::as_atom)
    }

    fn macro_names(form: &SExpr, names: &mut std::collections::HashSet<String>) {
        if head_name(form) == Some("macro")
            && let Some(name) = form
                .as_list()
                .and_then(|values| values.get(1))
                .and_then(SExpr::as_atom)
        {
            names.insert(name.to_owned());
        }
    }

    fn contains_call(form: &SExpr, names: &std::collections::HashSet<String>) -> bool {
        let Some(values) = form.as_list() else {
            return false;
        };
        let Some(head) = values.first().and_then(SExpr::as_atom) else {
            return values.iter().any(|value| contains_call(value, names));
        };
        if matches!(head, "quote" | "quasiquote" | "macro") {
            return false;
        }
        names.contains(head)
            || values
                .iter()
                .skip(1)
                .any(|value| contains_call(value, names))
    }

    let mut names = std::collections::HashSet::new();
    for form in forms {
        macro_names(form, &mut names);
    }
    forms
        .iter()
        .any(|form| head_name(form) == Some("import-macros") || contains_call(form, &names))
}

/// Compile lykn source text through the full pipeline.
///
/// This is the core compilation function. `file_path` is used for macro
/// import resolution and Deno bridging; it may be `None` for in-memory
/// compilation with `kernel_json_only`. DD-58 mode is derived from the
/// file extension (strict for `.lykn`, exempt for `.lyk`).
pub fn compile_source(
    source: &str,
    file_path: Option<&Path>,
    strip_assertions: bool,
    kernel_json_only: bool,
) -> Result<String, CompileError> {
    compile_source_inner(
        source,
        file_path,
        strip_assertions,
        kernel_json_only,
        classifier_options_for(file_path),
        None,
    )
}

/// Compile lykn source while resolving literal module operands during emission.
pub fn compile_source_with_module_specifier_resolver(
    source: &str,
    file_path: Option<&Path>,
    strip_assertions: bool,
    kernel_json_only: bool,
    resolver: lykn_lang::codegen::format::ModuleSpecifierResolver,
) -> Result<String, CompileError> {
    compile_source_inner(
        source,
        file_path,
        strip_assertions,
        kernel_json_only,
        classifier_options_for(file_path),
        Some(resolver),
    )
}

/// Compile lykn source with DD-58 strict enforcement **disabled** (lax mode:
/// neither strict nor kernel-only). Used by the cross-compiler coherence
/// harness (`compileBoth`) and `lykn compile --no-strict`, which must compile
/// raw kernel forms to compare Rust vs JS codegen — the JS compiler has no
/// strict concept, so the comparison runs both backends lax.
pub fn compile_source_lax(
    source: &str,
    file_path: Option<&Path>,
    strip_assertions: bool,
    kernel_json_only: bool,
) -> Result<String, CompileError> {
    compile_source_inner(
        source,
        file_path,
        strip_assertions,
        kernel_json_only,
        classifier::ClassifierOptions::default(),
        None,
    )
}

fn compile_source_inner(
    source: &str,
    file_path: Option<&Path>,
    strip_assertions: bool,
    kernel_json_only: bool,
    classify_opts: classifier::ClassifierOptions,
    module_specifier_resolver: Option<lykn_lang::codegen::format::ModuleSpecifierResolver>,
) -> Result<String, CompileError> {
    // 1–4. Prepare one semantic unit for every compile output route.
    let unit = prepare_source(source, file_path, classify_opts)?;

    // Print warnings to stderr
    for diag in unit.diagnostics() {
        if diag.severity == Severity::Warning {
            eprintln!("{diag}");
        }
    }

    // 5. Emit the forms with the registry produced from those same forms.
    let kernel = emitter::emit(&unit, strip_assertions)?;

    // 6. Output
    if kernel_json_only {
        Ok(emitter::json::emit_module_json(&kernel)?)
    } else if let Some(resolver) = module_specifier_resolver {
        Ok(codegen::emit_module_js_with_resolver(&kernel, resolver)?)
    } else {
        Ok(codegen::emit_module_js(&kernel)?)
    }
}

/// Compile lykn source and also produce .d.ts content.
///
/// Returns `(js_output, dts_content_if_any, dts_warnings)`.
pub fn compile_source_with_dts(
    source: &str,
    file_path: Option<&Path>,
    strip_assertions: bool,
    kernel_json_only: bool,
) -> Result<
    (
        String,
        Option<String>,
        Vec<lykn_lang::diagnostics::Diagnostic>,
    ),
    CompileError,
> {
    let unit = prepare_source(source, file_path, classifier_options_for(file_path))?;
    emit_with_dts(&unit, file_path, strip_assertions, kernel_json_only)
}

pub(crate) fn emit_with_dts(
    unit: &analysis::AnalyzedUnit,
    file_path: Option<&Path>,
    strip_assertions: bool,
    kernel_json_only: bool,
) -> Result<
    (
        String,
        Option<String>,
        Vec<lykn_lang::diagnostics::Diagnostic>,
    ),
    CompileError,
> {
    for diag in unit.diagnostics() {
        if diag.severity == Severity::Warning {
            eprintln!("{diag}");
        }
    }

    let kernel = emitter::emit(unit, strip_assertions)?;

    let js = if kernel_json_only {
        emitter::json::emit_module_json(&kernel)?
    } else {
        codegen::emit_module_js(&kernel)?
    };

    let file_str = file_path
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let (dts_content, dts_warnings) = emitter::dts::emit_dts_module(unit, &file_str);
    let dts_opt = if dts_content.is_empty() {
        None
    } else {
        Some(dts_content)
    };

    Ok((js, dts_opt, dts_warnings))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_constructors_checked_and_stripped() {
        let path = Path::new("required-constructors.lykn");
        let source = "(type Leaf :constructors ((Text :string value) Empty))\n\
            (type Tree :constructors ((Branch :Leaf child) Other))\n\
            (type (Option T) :constructors ((Some :T value) None))\n\
            (func visit :args (:Tree tree) :returns :string :body\n\
              (match tree ((Tree:Branch child) (match child ((Leaf:Text value) value) (Leaf:Empty \"empty\"))) (Tree:Other \"other\")))\n\
            (bind callback (lambda (:Tree tree) (visit tree)))\n\
            (bind result (callback (Tree:Branch (Leaf:Text \"hello\"))))";
        for stripped in [false, true] {
            let output = compile_source(source, Some(path), stripped, true)
                .expect("new declarations compile in both modes");
            assert!(output.contains("Branch") && output.contains("Text"));
            for (invalid, message) in [
                ("(type Flag Ready)", ":constructors"),
                ("(type Flag :constructors ())", "nonempty list"),
                (
                    "(type Flag :constructors (Ready) :constructors (On))",
                    "only one",
                ),
                (
                    "(type Flag :constructors ((Text :string)))",
                    "keyword-name pairs",
                ),
                (
                    "(type First :constructors ((A :number value) B)) (bind x (First:A 1 2))",
                    "expects 1 argument",
                ),
                (
                    "(type First :constructors (A B)) (bind item First:A) (match item (First:A 1))",
                    "non-exhaustive",
                ),
                (
                    "(type First :constructors (A B)) (type Second :constructors (C D)) (bind item First:A) (match item (Second:C 1) (First:B 2))",
                    "mixed constructor types",
                ),
            ] {
                let error = compile_source(invalid, Some(path), stripped, true)
                    .expect_err("invalid source must be rejected before emission");
                assert!(error.to_string().contains(message), "{invalid}: {error}");
            }
        }
    }

    #[test]
    fn compile_validation_preserves_all_messages_in_the_first_group() {
        let forms = lykn_lang::reader::read(
            "(func default :args () :body 1)\n(func class :args () :body 2)",
        )
        .unwrap();
        let error = validate_compile_forms(&forms).unwrap_err();
        let CompileError::Analysis(message) = error else {
            panic!("reserved-name validation returns analysis diagnostics");
        };
        assert!(message.contains("default"));
        assert!(message.contains("class"));
        assert!(message.contains('\n'));
    }

    #[test]
    fn compile_source_bind_kernel_json() {
        let source = "(bind x 42)";
        let result = compile_source(source, None, false, true).unwrap();
        assert!(result.contains("const"));
        assert!(result.contains("42"));
    }

    #[test]
    fn compile_source_empty_input() {
        let result = compile_source("", None, false, true).unwrap();
        // Empty input produces empty module JSON
        assert!(result.contains('['));
    }

    #[test]
    fn compile_source_multiple_binds() {
        let source = "(bind x 1)\n(bind y 2)";
        let result = compile_source(source, None, false, true).unwrap();
        assert!(result.contains("const"));
    }

    #[test]
    fn compile_source_func_kernel_json() {
        let source = "(func greet :args (:string name) :body (+ \"hello \" name))";
        let result = compile_source(source, None, false, true).unwrap();
        assert!(result.contains("function"));
    }

    #[test]
    fn compile_source_strip_assertions() {
        let source = "(func inc :args (:number x) :returns :number :body (+ x 1))";
        let with = compile_source(source, None, false, true).unwrap();
        let without = compile_source(source, None, true, true).unwrap();
        // Stripped version should be shorter (no type checks)
        assert!(without.len() <= with.len());
    }

    #[test]
    fn compile_source_invalid_syntax_errors() {
        // Unbalanced parens at reader level — reader returns forms anyway
        // so test a classification error instead
        let source = "(bind)";
        let result = compile_source(source, None, false, true);
        assert!(result.is_err());
    }

    #[test]
    fn compile_source_obj_form() {
        let source = "(bind config (obj :name \"test\" :value 42))";
        let result = compile_source(source, None, false, true).unwrap();
        assert!(result.contains("const"));
    }

    #[test]
    fn compile_source_type_and_match() {
        let source = r#"
(type Color :constructors (Red Green Blue))
(bind c Red)
(bind name (match c
    (Red "red")
    (Green "green")
    (Blue "blue")))
"#;
        let result = compile_source(source, None, false, true).unwrap();
        assert!(result.contains("const"));
    }

    #[test]
    fn compile_source_cell_express() {
        let source = "(bind counter (cell 0))\n(bind val (express counter))";
        let result = compile_source(source, None, false, true).unwrap();
        assert!(result.contains("const"));
    }

    #[test]
    fn compile_source_threading() {
        let source = "(bind result (-> 1 (+ 2)))";
        let result = compile_source(source, None, false, true).unwrap();
        assert!(result.contains("const"));
    }

    #[test]
    fn compile_file_nonexistent_errors() {
        let result = compile_file(Path::new("/nonexistent/file.lykn"), false, true);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("error reading"));
    }

    #[test]
    fn compile_file_with_temp_file() {
        let tmp = std::env::temp_dir().join("lykn_test_compile.lykn");
        std::fs::write(&tmp, "(bind x 42)").unwrap();
        let result = compile_file(&tmp, false, true);
        let _ = std::fs::remove_file(&tmp);
        assert!(result.is_ok());
        assert!(result.unwrap().contains("const"));
    }

    #[test]
    fn compile_typed_bind_literal_match() {
        // (bind :number x 42) — literal matches, just const
        let source = "(bind :number x 42)";
        let result = compile_source(source, None, false, true).unwrap();
        assert!(result.contains("const"));
        // Should NOT contain a type check (literal matches)
        assert!(
            !result.contains("TypeError"),
            "no type check for matching literal"
        );
    }

    #[test]
    fn compile_typed_bind_literal_mismatch_errors() {
        // (bind :number x "hello") — mismatch → compile error
        let source = r#"(bind :number x "hello")"#;
        let result = compile_source(source, None, false, true);
        assert!(result.is_err(), "mismatch should produce error");
        let err = result.unwrap_err().to_string();
        assert!(
            err.contains("bind 'x'"),
            "error should mention binding name"
        );
    }

    #[test]
    fn compile_typed_bind_any_no_check() {
        // (bind :any x 42) — :any, no check
        let source = "(bind :any x 42)";
        let result = compile_source(source, None, false, true).unwrap();
        assert!(result.contains("const"));
        assert!(!result.contains("TypeError"));
    }

    #[test]
    fn compile_typed_bind_strip_assertions() {
        // (bind :number x (compute)) with strip_assertions — no type check
        let source = "(bind :number x (compute))";
        let with = compile_source(source, None, false, true).unwrap();
        let without = compile_source(source, None, true, true).unwrap();
        // Stripped version should be shorter (no type check)
        assert!(without.len() <= with.len());
    }

    #[test]
    fn compile_source_func_post_uses_body_scope_before_or_after_textually() {
        let path = Path::new("post-before-body.lykn");
        let before = "(func sample :args () :post (bind eval 1) :body (bind bind (fn (:any a :any b) (= a eval))) true) (console:log (sample))";
        let after = "(func sample :args () :body (bind bind (fn (:any a :any b) (= a eval))) true :post (bind eval 1)) (console:log (sample))";
        for source in [before, after] {
            let emitted = compile_source(source, Some(path), true, false).unwrap();
            assert!(
                emitted.contains("const bind = (a, b) => a === eval;"),
                "{emitted}"
            );
            assert!(emitted.contains("return true;"), "{emitted}");
        }
    }

    #[test]
    fn compile_source_function_clauses_keep_independent_parameter_scope() {
        let path = Path::new("clause-scope.lykn");
        let source = "(func total (:args (:any bind) :body (bind 11)) (:args (:number a :number b) :body (bind result (+ a b)) result)) (console:log (total (fn (:any value) value))) (console:log (total 20 22))";
        let emitted = compile_source(source, Some(path), true, false).unwrap();
        assert!(emitted.contains("return bind(11);"), "{emitted}");
        assert!(emitted.contains("const result = a + b;"), "{emitted}");
        assert!(emitted.contains("return result;"), "{emitted}");
    }

    #[test]
    fn compile_source_class_members_keep_independent_parameter_scope() {
        let path = Path::new("class-member-scope.lykn");
        let source = "(class Box () (call (bind) (return (bind 7))) (sum (left right) (bind total (+ left right)) (return total))) (bind box (new Box)) (console:log (box:call (fn (:any value) value))) (console:log (box:sum 20 22))";
        let emitted = compile_source(source, Some(path), true, false).unwrap();
        assert!(
            emitted.contains("call(bind) {\n    return bind(7);"),
            "{emitted}"
        );
        assert!(
            emitted
                .contains("sum(left, right) {\n    const total = left + right;\n    return total;"),
            "{emitted}"
        );
    }

    #[test]
    fn compile_source_malformed_class_field_reports_diagnostic() {
        let error = compile_source("(class Box () (field))", None, true, false)
            .unwrap_err()
            .to_string();
        assert!(error.contains("field requires a property name"), "{error}");
    }

    #[test]
    fn compile_source_rejects_multi_clause_genfunc_before_body() {
        let path = Path::new("multi-genfunc.lykn");
        let source = "(genfunc invalid (:args () :body (unknown-body-macro)) (:args (:any value) :body (yield value)))";
        let error = compile_source(source, Some(path), true, false)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("genfunc: multiple clauses are not supported"),
            "{error}"
        );
        assert!(!error.contains("unknown-body-macro"), "{error}");
    }

    #[test]
    fn compile_source_bound_macro_result_head_dispatches_as_call() {
        let source = "(macro redirect () `(invoke 1)) (macro invoke (x) `99) (bind invoke (fn (:number x) (+ x 40))) (console:log (redirect))";
        let emitted = compile_source(
            source,
            Some(Path::new("bound-macro-result.lykn")),
            true,
            false,
        )
        .unwrap();
        assert!(emitted.contains("console.log(invoke(1));"), "{emitted}");
        assert!(!emitted.contains("console.log(99);"), "{emitted}");
    }

    #[test]
    fn compile_source_bound_genfunc_call_ignores_unrelated_macro_presence() {
        let call = "(bind genfunc (fn (:any name :any left :any right) 41)) (genfunc ignored (:args () :body 1) (:args (:any value) :body 2))";
        let plain =
            compile_source(call, Some(Path::new("bound-genfunc.lykn")), true, false).unwrap();
        let with_unrelated_macro = compile_source(
            &format!("(macro unrelated () `0) {call}"),
            Some(Path::new("bound-genfunc-macro.lykn")),
            true,
            false,
        )
        .unwrap();
        assert_eq!(plain, with_unrelated_macro);
    }

    #[test]
    fn compile_source_kernel_escaped_named_function_scopes_parameter() {
        let source = "(bind apply (kernel:function apply (array) (return (array 7))))";
        let emitted = compile_source(
            source,
            Some(Path::new("kernel-named-function.lykn")),
            true,
            false,
        )
        .unwrap();
        assert!(emitted.contains("return array(7);"), "{emitted}");
    }

    #[test]
    fn compile_source_kernel_escaped_named_generator_scopes_parameter() {
        let source = "(bind stream (kernel:function* stream (array) (yield (array 7))))";
        let emitted = compile_source(
            source,
            Some(Path::new("kernel-named-generator.lykn")),
            true,
            false,
        )
        .unwrap();
        assert!(emitted.contains("yield array(7);"), "{emitted}");
    }

    #[test]
    fn compile_source_macro_returned_declaration_scopes_following_call() {
        let path = Path::new("macro-result-scope.lykn");
        let source = "(macro make-local () `(export (async (function local-value () (return 41))))) (make-local) (console:log (await (local-value)))";
        let emitted = compile_source(source, Some(path), true, false).unwrap();
        assert!(
            emitted.contains("export async function localValue()"),
            "{emitted}"
        );
        assert!(
            emitted.contains("console.log(await localValue());"),
            "{emitted}"
        );
    }

    #[test]
    fn compile_source_context_path_synthetic_parent() {
        // Verify that a synthetic path's parent() is what the expander
        // uses for relative-path resolution. This is the mechanism
        // --source-context-path relies on: the CLI builds a synthetic
        // path like context_dir/__compileBoth__.lykn and passes it as
        // file_path. The basename is irrelevant; only the parent matters.
        let context_dir = std::env::temp_dir();
        let synthetic = context_dir.join("__compileBoth__.lykn");
        assert_eq!(synthetic.parent().unwrap(), context_dir.as_path());

        // compile_source with a synthetic path compiles normally
        let source = "(bind x 42)";
        let result = compile_source(source, Some(&synthetic), false, true).unwrap();
        assert!(result.contains("const"));
        assert!(result.contains("42"));
    }

    // --- DD-58 strict-mode default-on for .lykn (arc10/slice01) ---

    #[test]
    fn compile_source_strict_rejects_bare_kernel_in_lykn() {
        // A `.lykn` surface file must reject kernel-only declarations without
        // the `kernel:` prefix. Bare `let` now has a surface binding-list
        // form, so its legacy declaration shape gets a migration diagnostic.
        for form in ["(const x 1)", "(var x 1)", "(function f () 1)"] {
            let path = Path::new("surface.lykn");
            let result = compile_source(form, Some(path), false, false);
            assert!(
                result.is_err(),
                "bare {form} in .lykn must be rejected under strict"
            );
            let msg = format!("{}", result.unwrap_err());
            assert!(
                msg.contains("kernel-only"),
                "expected DD-58 kernel-only diagnostic for {form}, got: {msg}"
            );
        }

        let path = Path::new("surface.lykn");
        let error = compile_source("(let x 1)", Some(path), false, false)
            .expect_err("legacy bare kernel let is rejected");
        let message = format!("{error}");
        assert!(
            message.contains("legacy kernel declaration shape for 'let'")
                && message.contains("(kernel:let name value)"),
            "expected let migration diagnostic, got: {message}"
        );
    }

    #[test]
    fn check_strict_rejects_list_shaped_return_annotations() {
        let path = Path::new("surface.lykn");
        for source in [
            "(func bad :args () :returns (:number) :body 42)",
            "(func bad (:args () :returns (:number) :body 42))",
            "(genfunc bad :args () :returns (:number) :yields :number :body (yield 42))",
        ] {
            let error = check_strict(source, path).expect_err("list return annotation is invalid");
            let message = error.to_string();
            assert!(
                message.contains(":returns expects a type keyword, got a list"),
                "expected a located return annotation diagnostic for {source}, got: {message}"
            );
        }

        for source in [
            "(func valid :args () :returns :number :body 42)",
            "(func valid :args () :returns :Named :body Named:Value)",
            "(func valid :args () :body 42)",
        ] {
            check_strict(source, path).expect("keyword, named, and omitted returns remain valid");
        }
    }

    #[test]
    fn compile_source_strict_kernel_escape_compiles_in_lykn() {
        // The `(kernel:<form> …)` escape is the sanctioned resolution.
        let path = Path::new("surface.lykn");
        let result = compile_source("(kernel:var x 1)", Some(path), false, false);
        assert!(
            result.is_ok(),
            "(kernel:var …) must compile under strict: {:?}",
            result.err()
        );
        assert!(result.unwrap().contains("var x = 1"));
    }

    #[test]
    fn compile_source_none_path_is_strict() {
        // In-memory compilation (no path) defaults to strict surface mode.
        let result = compile_source("(var x 1)", None, false, false);
        assert!(
            result.is_err(),
            "bare (var …) with no path must be strict-rejected"
        );
    }

    #[test]
    fn compile_source_lyk_exempt_from_strict() {
        // `.lyk` kernel files are exempt — bare kernel forms compile.
        let path = Path::new("kernel.lyk");
        let result = compile_source("(var x 1)", Some(path), false, false);
        assert!(
            result.is_ok(),
            "bare (var …) in .lyk must compile (strict exemption): {:?}",
            result.err()
        );
        assert!(result.unwrap().contains("var x = 1"));
    }

    #[test]
    fn compile_source_lyk_preserves_raw_let_pattern_and_object_property_roles() {
        let source = "(let (array first) (array 42)) (const item (object (let 42))) (console:log first (get item \"let\"))";
        let emitted = compile_source(source, Some(Path::new("raw-kernel.lyk")), false, false)
            .expect("raw kernel declarations and object property keys compile");
        assert!(emitted.contains("let [first] = [42];"), "{emitted}");
        assert!(emitted.contains("let: 42"), "{emitted}");
    }

    #[test]
    fn compile_source_lykn_preserves_kernel_for_initializer_pattern() {
        let source =
            "(for (let (array index) (array 0)) (< index 2) (++ index) (console:log index))";
        let emitted = compile_source(source, Some(Path::new("raw-loop.lykn")), false, false)
            .expect("kernel for initializer pattern compiles");
        assert!(emitted.contains("let [index] = [0]"), "{emitted}");
    }

    #[test]
    fn compile_source_expands_macro_in_scoped_let_pattern_default() {
        let source = "(macro default-probe () `40) (console:log (let ((array (default x (default-probe))) #a()) x))";
        let emitted = compile_source(
            source,
            Some(Path::new("let-pattern-default.lykn")),
            false,
            false,
        )
        .expect("pattern default macro expands in scoped let");
        assert!(emitted.contains("x = 40"), "{emitted}");
        assert!(!emitted.contains("defaultProbe"), "{emitted}");
    }

    #[test]
    fn compile_source_strict_allows_operators_and_surface() {
        // DD-58 strict rejects ONLY the 5 declaration forms; operators
        // (`===`/`&&`/`==`) and surface forms stay legal.
        let path = Path::new("surface.lykn");
        for form in [
            "(bind x 1)",
            "(= 1 1)",
            "(=== 1 1)",
            "(&& 1 1)",
            "(fn (:number x) x)",
        ] {
            let result = compile_source(form, Some(path), false, false);
            assert!(
                result.is_ok(),
                "{form} must compile under strict (not kernel-only): {:?}",
                result.err()
            );
        }
    }

    #[test]
    fn compile_source_strip_assertions_preserves_fn_implicit_return() {
        let path = Path::new("surface.lykn");
        let source = "(bind f (fn (:number x) (bind y (+ x 1)) y))\n(console:log (f 1))";
        let result = compile_source(source, Some(path), true, false).unwrap();
        assert!(
            result.contains("return y;"),
            "stripped fn block must still return the final expression: {result}"
        );
        assert!(
            !result.contains("typeof x"),
            "strip_assertions should still omit runtime type checks: {result}"
        );
    }

    #[test]
    fn compile_source_rejects_nested_bare_parameter_fn() {
        let path = Path::new("surface.lykn");
        let source = "(bind f (fn (x) x))";
        let result = compile_source(source, Some(path), false, false);
        assert!(result.is_err(), "nested bare-parameter fn must reject");
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("expected type keyword"),
            "expected typed-param diagnostic, got: {msg}"
        );
        assert!(
            !msg.contains("fn(x(), x)"),
            "must reject before raw JS fallback: {msg}"
        );
    }

    #[test]
    fn check_strict_rejects_nested_bare_parameter_fn() {
        let path = Path::new("surface.lykn");
        let source = "(bind f (fn (x) x))";
        let result = check_strict(source, path);
        assert!(result.is_err(), "lykn check path must reject too");
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("expected type keyword"),
            "expected typed-param diagnostic, got: {msg}"
        );
    }

    #[test]
    fn reader_containers_are_rejected_in_native_grammar_groups() {
        let path = Path::new("reader-intent.lykn");
        for source in [
            "(type #a(T) :constructors ((Box :T value)))",
            "(type Signal :constructors #a(Ready))",
            "(type Signal :constructors 'Ready)",
            "(type Signal :constructors (#o(Ready)))",
            "(console:log (cond #a(42) (:else 0)))",
            "(console:log (match 1 #o(42)))",
            "(console:log (let #a(42) array))",
            "(bind f (fn #a() 42))",
            "(kernel:function f #a() (return 42))",
            "(class Sample () #a(() (return 42)))",
            "(class Sample () (method #a() (return 42)))",
            "(bind item #o(#a(42)))",
            "(export (func bad :args () :body (cond #a(42) (:else 0))))",
            "(macro bad #a() `42) (bad)",
        ] {
            let checked = check_strict(source, path).expect_err(source).to_string();
            assert!(checked.contains("syntax list"), "{source}: {checked}");
            for strip in [false, true] {
                let compiled = compile_source(source, Some(path), strip, false)
                    .expect_err(source)
                    .to_string();
                assert!(compiled.contains("syntax list"), "{source}: {compiled}");
            }
        }
    }

    #[test]
    fn reader_intent_preserves_native_value_and_group_controls() {
        let path = Path::new("reader-intent.lykn");
        for source in [
            "(type Signal :constructors (array Ready))",
            "(bind array true) (console:log (cond (array 42) (:else 0)))",
            "(console:log (match 1 (object 42)))",
            "(console:log (let (array 42) array))",
            "(class Sample () (array () (return 42)))",
            "(bind values #a(1 2)) (bind #a(first second) values)",
            "(bind data #o((array #a(1 2))))",
            "(macro fresh (x) `(type Signal :constructors (,@x))) (fresh #a(Ready))",
        ] {
            check_strict(source, path).expect(source);
            for strip in [false, true] {
                compile_source(source, Some(path), strip, false).expect(source);
            }
        }
    }

    #[test]
    fn named_imports_reject_reader_containers_before_lowering() {
        let path = Path::new("reader-intent.lykn");
        for literal in [
            "#a(Name)", "#o(Name)", "'Name", "`Name", ",Name", ",@Name", "#a()", "#o()",
        ] {
            for source in [
                format!(r#"(import "./missing.js" {literal})"#),
                format!(r#"(import "./missing.js" Default {literal})"#),
                format!(r#"(import "./missing.js" ({literal}))"#),
            ] {
                let checked = check_strict(&source, path).expect_err(&source).to_string();
                assert!(checked.contains("syntax list"), "{source}: {checked}");
                for strip in [false, true] {
                    let compiled = compile_source(&source, Some(path), strip, false)
                        .expect_err(&source)
                        .to_string();
                    assert!(compiled.contains("syntax list"), "{source}: {compiled}");
                }
            }
        }
        let source = r#"(macro identity (x) x) (identity (import "./missing.js" #a(Name)))"#;
        assert!(
            check_strict(source, path)
                .unwrap_err()
                .to_string()
                .contains("syntax list")
        );
        for strip in [false, true] {
            assert!(
                compile_source(source, Some(path), strip, false)
                    .unwrap_err()
                    .to_string()
                    .contains("syntax list")
            );
        }
    }

    #[test]
    fn named_imports_preserve_explicit_and_generated_groups() {
        let path = Path::new("reader-intent.lykn");
        for source in [
            r#"(import "./missing.js")"#,
            r#"(import "./missing.js" Default)"#,
            r#"(import "./missing.js" (array object Name (alias Other Local)))"#,
            r#"(import "./missing.js" Default (array object Name))"#,
            r#"(macro fresh (path x) `(import ,path (,@x))) (fresh "./missing.js" #a(Name))"#,
            r#"(macro fresh (path x) `(import ,path (,($first x) Name))) (fresh "./missing.js" #a())"#,
            r#"(quote (import "./missing.js" #a(Name)))"#,
            r#"(dynamic-import (get paths #a(0)))"#,
            r#"(bind data #o(((computed key) #a(1 2))))"#,
        ] {
            check_strict(source, path).expect(source);
            for strip in [false, true] {
                compile_source(source, Some(path), strip, false).expect(source);
            }
        }
    }

    #[test]
    fn module_discovery_rejects_reader_named_groups() {
        use lykn_lang::analysis::{producer_imports, source_imports};
        for literal in ["#a(Name)", "#o(Name)", "'Name", "`Name", ",Name", ",@Name"] {
            for source in [
                format!(r#"(import "./a.js" {literal}) (exports Name)"#),
                format!(r#"(import "./a.js" ({literal})) (exports Name)"#),
            ] {
                for error in [
                    source_imports(&source).unwrap_err(),
                    producer_imports(&source).unwrap_err(),
                ] {
                    assert!(error.contains("syntax list"), "{source}: {error}");
                }
            }
        }
        let source = r#"(import "./a.js" (array object Name (alias Other Local))) (exports Name)"#;
        assert_eq!(source_imports(source).unwrap(), ["./a.js"]);
        assert_eq!(producer_imports(source).unwrap(), ["./a.js"]);
    }

    #[test]
    fn compile_source_rejects_no_else_if_in_expression_position() {
        let path = Path::new("surface.lykn");
        let source = "(bind label (if (> 1 0) \"items\"))";
        let result = compile_source(source, Some(path), false, false);
        assert!(result.is_err(), "no-else if in bind value must reject");
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("if in expression position requires an else branch"),
            "expected DD-50 diagnostic, got: {msg}"
        );
        assert!(
            !msg.contains("const label = throw"),
            "must reject before emitting invalid JavaScript: {msg}"
        );
    }

    #[test]
    fn check_strict_rejects_no_else_if_in_expression_position() {
        let path = Path::new("surface.lykn");
        let source = "(bind label (if (> 1 0) \"items\"))";
        let result = check_strict(source, path);
        assert!(
            result.is_err(),
            "lykn check path must reject no-else if in bind value"
        );
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("if in expression position requires an else branch"),
            "expected DD-50 diagnostic, got: {msg}"
        );
    }

    #[test]
    fn compile_source_allows_no_else_if_in_statement_position() {
        let path = Path::new("surface.lykn");
        let source = "(if (> 1 0) (console:log \"items\"))";
        let result = compile_source(source, Some(path), false, false).unwrap();
        assert!(
            result.contains("if (1 > 0)"),
            "statement-position no-else if should compile as an if statement: {result}"
        );
    }

    #[test]
    fn compile_source_allows_if_expression_with_else_branch() {
        let path = Path::new("surface.lykn");
        let source = "(bind label (if (> 1 0) \"items\" \"none\"))";
        let result = compile_source(source, Some(path), false, false).unwrap();
        assert!(
            result.contains("const label = 1 > 0 ? \"items\" : \"none\";"),
            "both-branch if in expression position should compile to ternary: {result}"
        );
    }

    #[test]
    fn compile_source_exports_declaration() {
        let path = Path::new("surface.lykn");
        let source = r#"
(func valid-record? :args (:any record) :body (!= record null))
(func normalize-role :args (:string role) :body role)
(exports valid-record? normalize-role)
"#;
        let result = compile_source(source, Some(path), false, false).unwrap();
        assert!(
            result.contains("export {isValidRecord, normalizeRole};"),
            "exports declaration should emit named JS export list: {result}"
        );
    }

    #[test]
    fn compile_source_rejects_missing_exports_name() {
        let path = Path::new("surface.lykn");
        let result = compile_source("(exports missing)", Some(path), false, false);
        assert!(result.is_err(), "unknown export name must reject");
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("exports references unknown top-level binding 'missing'"),
            "expected missing export diagnostic, got: {msg}"
        );
    }

    #[test]
    fn reserved_binding_gate_covers_compile_check_and_stripped_modes() {
        let path = Path::new("surface.lykn");
        for stripped in [false, true] {
            let error = compile_source("(fn (:any package) package)", Some(path), stripped, false)
                .expect_err("reserved function parameter must reject");
            assert!(error.to_string().contains("package"), "{error}");
        }
        let error = check_strict("(fn (:any package) package)", path)
            .expect_err("check path must share the compile binding gate");
        assert!(error.to_string().contains("package"), "{error}");

        let restricted_macro =
            "(macro restricted (params) `(fn ,params 0)) (bind f (restricted (:any package)))";
        for stripped in [false, true] {
            let generated = compile_source(restricted_macro, Some(path), stripped, false)
                .expect_err("supported macro output with a reserved param must reject");
            assert!(generated.to_string().contains("package"), "{generated}");
        }
        let checked = check_strict(restricted_macro, path)
            .expect_err("check must validate supported macro-generated fn params");
        assert!(checked.to_string().contains("package"), "{checked}");

        let legal_macro = "(macro restricted-safe (params) `(fn ,params 0)) (bind f (restricted-safe (:any safe))) (console:log (f 7))";
        let generated = compile_source(legal_macro, Some(path), false, false)
            .expect("renamed supported macro output compiles");
        let directory = tempfile::tempdir().expect("create valid macro output fixture");
        let output_path = directory.path().join("macro-safe.mjs");
        std::fs::write(&output_path, generated).expect("write generated valid macro module");
        let executed = std::process::Command::new("deno")
            .args([
                "run",
                "--cached-only",
                "--no-config",
                "--no-prompt",
                "--no-npm",
            ])
            .arg(&output_path)
            .output()
            .expect("run valid supported macro output");
        assert!(
            executed.status.success(),
            "{}",
            String::from_utf8_lossy(&executed.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&executed.stdout), "0\n");
    }

    #[test]
    fn empty_source_function_headers_keep_classifier_errors_without_panicking() {
        let path = Path::new("surface.lykn");
        for (source, expected) in [
            ("(func)", "func requires at least a name"),
            ("(genfunc)", "genfunc requires at least a name"),
        ] {
            for stripped in [false, true] {
                let error = compile_source(source, Some(path), stripped, false)
                    .expect_err("empty source function header must fail normally");
                assert!(error.to_string().contains(expected), "{error}");
                assert!(!error.to_string().contains("panicked"), "{error}");
            }
            let error = check_strict(source, path)
                .expect_err("check must report the ordinary missing-header error");
            assert!(error.to_string().contains(expected), "{error}");
            assert!(!error.to_string().contains("panicked"), "{error}");
        }
    }

    #[test]
    fn non_atom_source_function_names_keep_located_classifier_errors() {
        let path = Path::new("surface.lykn");
        for (source, location) in [
            ("(func :args () :returns :number :body 1)", "1:7: error:"),
            (
                "(genfunc (f A) :args () :yields :number :body 1)",
                "1:10: error:",
            ),
            ("(genfunc :args () :yields :number :body 1)", "1:10: error:"),
        ] {
            let error = compile_source(source, Some(path), false, false)
                .expect_err("non-atom function name must be rejected");
            assert!(
                error
                    .to_string()
                    .contains("first argument must be a function name"),
                "{error}"
            );
            assert!(error.to_string().starts_with(location), "{error}");
            assert!(!error.to_string().contains("panicked"), "{error}");

            let error = check_strict(source, path).expect_err("check must reject non-atom names");
            assert!(
                error
                    .to_string()
                    .contains("first argument must be a function name"),
                "{error}"
            );
            assert!(error.to_string().starts_with(location), "{error}");
            assert!(!error.to_string().contains("panicked"), "{error}");
        }
    }

    #[test]
    fn malformed_parametric_function_head_has_located_error() {
        let path = Path::new("surface.lykn");
        let source = "(func (f) :args () :returns :number :body 1)";
        for error in [
            compile_source(source, Some(path), false, false).expect_err("empty binder head"),
            check_strict(source, path).expect_err("empty binder head"),
        ] {
            let message = error.to_string();
            assert!(message.starts_with("1:7: error:"), "{message}");
            assert!(
                message.contains("expected at least one parameter"),
                "{message}"
            );
        }
    }

    #[test]
    fn check_rejects_nested_named_function_header_errors_only_in_code() {
        let path = Path::new("surface.lykn");
        let invalid = [
            (
                "(func outer :args () :body (func (f A) :args () :body 1) 42)",
                "parametric functions are supported only as direct local top-level definitions",
            ),
            (
                "(func outer :args () :body (func f :args () :returns (:Reading :number) :body 1) 42)",
                "returns",
            ),
            (
                "(func outer :args () :body (genfunc (f A) :args () :body (yield 1)) 42)",
                "first argument must be a function name",
            ),
            (
                "(func outer :args () :body (func) 42)",
                "requires at least a name",
            ),
            (
                "(func outer :args () :body (genfunc) 42)",
                "requires at least a name",
            ),
            (
                "(class C () (run () (genfunc f :args () :returns (:Reading :number) :body (yield 1)) (return 42)))",
                "returns",
            ),
            (
                "(class C () (run () (func (f A) :args () :body 1) (return 42)))",
                "parametric functions are supported only as direct local top-level definitions",
            ),
            (
                "(class C () (run () (fn (x) x) (return 42)))",
                "expected type keyword",
            ),
        ];
        for (source, expected) in invalid {
            let error = match check_strict(source, path) {
                Err(error) => error,
                Ok(()) => panic!("nested function header unexpectedly passed: {source}"),
            };
            assert!(error.to_string().contains(expected), "{error}");
            assert!(!error.to_string().contains("panicked"), "{error}");
        }
        let with_adt = "(type Reading :constructors ((Reading :number value))) (func outer :args () :body (func (f A) :args () :body 1) 42)";
        let error = match check_strict(with_adt, path) {
            Err(error) => error,
            Ok(()) => panic!("nested invalid head with ADT unexpectedly passed"),
        };
        assert!(
            error.to_string().contains(
                "parametric functions are supported only as direct local top-level definitions"
            ),
            "{error}"
        );

        for source in [
            "(type Example :constructors ((func :number x) Missing))",
            "(kernel:function f (func) (return func))",
            "(let (func (+ 20 22)) (console:log func))",
            "(func outer :args () :body (quote (func)) 42)",
            "(class C () (func () (return 42))) (bind c (new C)) (console:log (c:func))",
            "(class C () (f (func) (return func))) (bind c (new C)) (console:log (c:f 42))",
            "(bind value #o((func (+ 20 22)))) (console:log value:func)",
            "(import \"./dependency.js\" (func)) (console:log func)",
            "(func outer :args () :body (func inner) 42)",
        ] {
            assert!(
                check_strict(source, path).is_ok(),
                "data form rejected: {source}"
            );
        }
    }

    #[test]
    fn unused_callable_type_parameter_is_rejected_in_all_modes() {
        let path = Path::new("surface.lykn");
        let source = "(func (f A) :args () :returns :number :body 1)";
        for error in [
            check_strict(source, path).expect_err("unused type parameter in check"),
            compile_source(source, Some(path), false, false)
                .expect_err("unused type parameter in checked output"),
            compile_source(source, Some(path), true, false)
                .expect_err("unused type parameter in stripped output"),
        ] {
            let message = error.to_string();
            assert!(
                message.contains("type parameter `A` does not occur in the signature of `f`"),
                "{message}"
            );
            assert!(!message.contains("panicked"), "{message}");
        }
    }

    #[test]
    fn binding_pattern_aliases_gate_loop_and_bind_outputs_in_all_modes() {
        use std::process::Command;

        let path = Path::new("surface.lykn");
        let pairs = [
            (
                "(for-of (object (alias :value package)) (array (obj :value 1)) (console:log 1))",
                "(for-of (object (alias :value local)) (array (obj :value 1)) (console:log 1))",
            ),
            (
                "(bind (object (alias :value package)) (obj :value 1)) (console:log 1)",
                "(bind (object (alias :value local)) (obj :value 1)) (console:log 1)",
            ),
        ];
        for (invalid, valid) in pairs {
            for stripped in [false, true] {
                let error = compile_source(invalid, Some(path), stripped, false)
                    .expect_err("reserved alias local must fail compile");
                assert!(error.to_string().contains("package"), "{error}");
            }
            let error =
                check_strict(invalid, path).expect_err("check must reject reserved alias local");
            assert!(error.to_string().contains("package"), "{error}");

            for stripped in [false, true] {
                let generated = compile_source(valid, Some(path), stripped, false)
                    .expect("renamed alias local must compile");
                assert!(check_strict(valid, path).is_ok());
                let directory = tempfile::tempdir().expect("create alias output fixture");
                let module = directory.path().join("alias-safe.mjs");
                std::fs::write(&module, format!("{generated}\nexport {{}};\n"))
                    .expect("write renamed alias module");
                let deno = std::env::var_os("LYKN_TEST_DENO").unwrap_or_else(|| "deno".into());
                let result = Command::new(deno)
                    .args([
                        "run",
                        "--no-config",
                        "--no-prompt",
                        "--no-npm",
                        "--cached-only",
                    ])
                    .arg(&module)
                    .output()
                    .expect("execute renamed alias module");
                assert!(
                    result.status.success(),
                    "alias module failed: {}",
                    String::from_utf8_lossy(&result.stderr)
                );
                assert_eq!(String::from_utf8_lossy(&result.stdout), "1\n");
                assert!(
                    result.stderr.is_empty(),
                    "{}",
                    String::from_utf8_lossy(&result.stderr)
                );
            }
        }
    }

    #[test]
    fn legal_property_eval_and_bound_bind_call_remain_valid() {
        use std::process::Command;

        let path = Path::new("surface.lykn");
        let source = "(console:log (typeof (obj :const eval))) (bind bind (fn (:any value) (typeof value))) (console:log (bind eval))";
        let generated = compile_source(source, Some(path), false, false)
            .expect("bound call to bind with global eval argument is legal");
        assert!(generated.contains("typeof"), "{generated}");
        assert!(check_strict(source, path).is_ok());

        let directory = tempfile::tempdir().expect("create native output fixture");
        let module = directory.path().join("compiled.mjs");
        std::fs::write(&module, format!("{generated}\nexport {{}};\n"))
            .expect("write compiled native output");
        let deno = std::env::var_os("LYKN_TEST_DENO").unwrap_or_else(|| "deno".into());
        let result = Command::new(deno)
            .args([
                "run",
                "--no-config",
                "--no-prompt",
                "--no-npm",
                "--cached-only",
            ])
            .arg(&module)
            .output()
            .expect("execute native output with Deno");
        assert!(
            result.status.success(),
            "native output failed: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&result.stdout),
            "object\nfunction\n"
        );
        assert!(
            result.stderr.is_empty(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }

    #[test]
    fn compile_source_rejects_duplicate_exports_name() {
        let path = Path::new("surface.lykn");
        let result = compile_source(
            "(func normalize :args (:any record) :body record)\n(exports normalize normalize)",
            Some(path),
            false,
            false,
        );
        assert!(result.is_err(), "duplicate export name must reject");
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("exports lists 'normalize' more than once"),
            "expected duplicate export diagnostic, got: {msg}"
        );
    }

    #[test]
    fn compile_source_grouped_bind_keeps_sequential_visibility() {
        let path = Path::new("surface.lykn");
        let source = r#"
(func normalize :args (:any record) :body
  (bind
    email record:email
    role email)
  role)
"#;
        let result = compile_source(source, Some(path), false, false).unwrap();
        assert!(result.contains("const email = record.email;"), "{result}");
        assert!(result.contains("const role = email;"), "{result}");
        assert!(result.contains("return role;"), "{result}");
    }

    #[test]
    fn compile_source_cond_expression() {
        let path = Path::new("surface.lykn");
        let source = r#"
(func role-label :args (:string role) :body
  (cond
    ((= role "admin") "Admin")
    (:else "User")))
"#;
        let result = compile_source(source, Some(path), false, false).unwrap();
        assert!(result.contains("if (role === \"admin\")"), "{result}");
        assert!(result.contains("return \"Admin\";"), "{result}");
        assert!(result.contains("return \"User\";"), "{result}");
    }

    #[test]
    fn compile_source_rejects_cond_expression_without_else() {
        let path = Path::new("surface.lykn");
        let source = "(bind label (cond ((= role \"admin\") \"Admin\")))";
        let result = compile_source(source, Some(path), false, false);
        assert!(
            result.is_err(),
            "cond in bind value without :else must reject"
        );
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("cond in expression position requires an :else clause"),
            "expected cond expression diagnostic, got: {msg}"
        );
    }

    #[test]
    fn compile_source_allows_bound_fn_head_call() {
        let path = Path::new("surface.lykn");
        let source = "(bind fn (=> (x) x))\n(bind _y (fn 1))";
        let result = compile_source(source, Some(path), false, false).unwrap();
        assert!(
            result.contains("const _y = fn(1);"),
            "bound fn head should remain an ordinary value call: {result}"
        );
    }

    #[test]
    fn compile_routes_reject_the_same_validation_inputs() {
        let path = Path::new("parity.lykn");
        let cases = [
            (
                "reserved binding",
                "(func default :args () :body 42)\n(exports default)\n",
                "'default' is a JavaScript reserved word",
            ),
            (
                "method on expression",
                "(bind r ((express parts):join \"\"))",
                "method call on a parenthesized expression is not supported",
            ),
            (
                "nested bare-parameter fn",
                "(bind f (fn (x) x))",
                "expected type keyword",
            ),
            (
                "no-else if expression",
                "(bind label (if (> 1 0) \"items\"))",
                "if in expression position requires an else branch",
            ),
            (
                "unknown export",
                "(exports missing)",
                "exports references unknown top-level binding 'missing'",
            ),
        ];

        let mut failures = Vec::new();
        for (name, source, expected) in cases {
            let result = compile_source(source, Some(path), false, false);
            let matched = match result {
                Ok(js) => {
                    eprintln!(
                        "COMPILE_VALIDATION_API route=stdout case={name:?} accepted_js={js:?}"
                    );
                    false
                }
                Err(error) => {
                    let diagnostic = error.to_string();
                    eprintln!(
                        "COMPILE_VALIDATION_API route=stdout case={name:?} diagnostic={diagnostic:?}"
                    );
                    diagnostic.contains(expected)
                }
            };
            if !matched {
                failures.push(format!(
                    "stdout route did not reject {name:?} with {expected:?}"
                ));
            }

            let result = compile_source_with_dts(source, Some(path), false, false);
            let matched = match result {
                Ok((js, dts, warnings)) => {
                    eprintln!(
                        "COMPILE_VALIDATION_API route=with_dts case={name:?} accepted_js={js:?} accepted_dts={dts:?} warnings={warnings:?}"
                    );
                    false
                }
                Err(error) => {
                    let diagnostic = error.to_string();
                    eprintln!(
                        "COMPILE_VALIDATION_API route=with_dts case={name:?} diagnostic={diagnostic:?}"
                    );
                    diagnostic.contains(expected)
                }
            };
            if !matched {
                failures.push(format!(
                    "with_dts route did not reject {name:?} with {expected:?}"
                ));
            }
        }

        assert!(
            failures.is_empty(),
            "validation parity failures: {failures:#?}"
        );
    }

    #[test]
    fn compile_with_dts_keeps_positive_output_contracts() {
        let typed = "(func inc :args (:number x) :returns :number :body (+ x 1))\n(exports inc)\n";
        let (typed_js, typed_dts, typed_warnings) =
            compile_source_with_dts(typed, Some(Path::new("positive.lykn")), false, false).unwrap();
        eprintln!(
            "COMPILE_VALIDATION_POSITIVE typed_js={typed_js:?} typed_dts={typed_dts:?} warnings={typed_warnings:?}"
        );
        assert!(typed_js.contains("function inc"));
        assert_eq!(
            typed_dts.as_deref(),
            Some("export function inc(x: number): number;\n")
        );
        assert!(typed_warnings.is_empty());

        let untyped = "(func loose :args (:number x) :body x)\n(exports loose)\n";
        let (untyped_js, untyped_dts, untyped_warnings) =
            compile_source_with_dts(untyped, Some(Path::new("untyped.lykn")), false, false)
                .unwrap();
        eprintln!(
            "COMPILE_VALIDATION_POSITIVE untyped_js={untyped_js:?} untyped_dts={untyped_dts:?} warnings={untyped_warnings:?}"
        );
        assert_eq!(
            untyped_dts.as_deref(),
            Some("export function loose(x: number): unknown;\n")
        );
        assert_eq!(untyped_warnings.len(), 1);
        assert!(
            untyped_warnings[0]
                .message
                .contains(".d.ts will use `unknown`")
        );

        let (empty_js, empty_dts, empty_warnings) =
            compile_source_with_dts("", None, false, false).unwrap();
        eprintln!(
            "COMPILE_VALIDATION_POSITIVE empty_js={empty_js:?} empty_dts={empty_dts:?} warnings={empty_warnings:?}"
        );
        assert!(empty_dts.is_none());
        assert!(empty_warnings.is_empty());

        let json = compile_source_with_dts(typed, None, false, true).unwrap();
        eprintln!("COMPILE_VALIDATION_POSITIVE kernel_json={json:?}");
        assert!(json.0.starts_with('['));
        assert_eq!(
            json.1.as_deref(),
            Some("export function inc(x: number): number;\n")
        );

        let with_assertions = compile_source(typed, None, false, true).unwrap();
        let without_assertions = compile_source(typed, None, true, true).unwrap();
        assert!(without_assertions.len() <= with_assertions.len());
        assert!(compile_source_lax("(var raw 1)", None, false, true).is_ok());
        assert!(compile_source("(var raw 1)", None, false, true).is_err());
    }

    #[test]
    fn strict_check_and_stripped_compile_validate_before_emission_but_lax_routes_do_not() {
        let source = "(type Label :constructors ((Text :string value)))\n(Label:Missing \"value\")";
        let strict_path = Path::new("qualified-call.lykn");
        for strip_assertions in [false, true] {
            let error = compile_source(source, Some(strict_path), strip_assertions, true)
                .expect_err("strict compile rejects an unknown local case");
            assert!(
                error
                    .to_string()
                    .contains("unknown case 'Missing' for type 'Label'"),
                "unexpected strict compile error: {error}"
            );
        }

        let first_failure = compile_source(source, Some(strict_path), false, true)
            .expect_err("first invalid compile fails");
        compile_source(
            "(type Label :constructors ((Text :string value)))\n(Label:Text \"valid\")",
            Some(strict_path),
            false,
            true,
        )
        .expect("valid compile recovers after a prior failure");
        let second_failure = compile_source(source, Some(strict_path), false, true)
            .expect_err("later invalid compile remains invalid");
        assert_eq!(first_failure.to_string(), second_failure.to_string());

        let error = check_strict(source, strict_path)
            .expect_err("lykn check shares strict semantic validation");
        assert!(
            error
                .to_string()
                .contains("unknown case 'Missing' for type 'Label'")
        );

        compile_source_lax(source, Some(strict_path), false, true)
            .expect("explicit lax route preserves legacy member behavior");
        compile_source(source, Some(Path::new("qualified-call.lyk")), false, true)
            .expect("legacy .lyk route preserves its exempt behavior");
    }

    #[test]
    fn strict_active_case_export_fails_in_check_and_both_compile_modes() {
        let source = "(type Outcome :constructors ((Accepted :number value) Rejected))\n\
                      (bind useOutcome (Outcome:Accepted 7))\n\
                      (exports Accepted)";
        let path = Path::new("active-case-export.lykn");
        let expected = "legacy case export 'Accepted' cannot be emitted for active ADT 'Outcome'";

        for strip_assertions in [false, true] {
            let error = compile_source(source, Some(path), strip_assertions, true)
                .expect_err("strict compile rejects the removed case export before emission");
            assert!(
                error.to_string().contains(expected),
                "unexpected error: {error}"
            );
        }
        let error = check_strict(source, path).expect_err("strict check shares export provenance");
        assert!(
            error.to_string().contains(expected),
            "unexpected error: {error}"
        );

        compile_source_lax(source, Some(path), false, true)
            .expect("explicit lax compilation retains legacy case exports");
        compile_source(
            source,
            Some(Path::new("active-case-export.lyk")),
            false,
            true,
        )
        .expect("whole-unit legacy kernel route retains its current behavior");
    }

    #[test]
    fn strict_parametric_declarations_validate_and_erase_across_check_and_compile_modes() {
        let path = Path::new("parametric-types.lykn");
        let source = concat!(
            "(type (List T) :constructors (Nil (Cons :T head (:List :T) tail)))\n",
            "(type (Option T) :constructors ((Some :T value) None))\n",
            "(type (Envelope T) :constructors ((Nested (:Option :T) value)))\n",
            "(type (Pair A B) :constructors ((Left :A value) (Right :B value)))",
            "\n(type (One X) :constructors ((Value :X value)))\n(type (Two Y) :constructors ((Value :Y value)))",
        );

        check_strict(source, path).expect("declaration-only generic module checks");
        for strip_assertions in [false, true] {
            let (javascript, declarations, warnings) =
                compile_source_with_dts(source, Some(path), strip_assertions, false)
                    .expect("strict compile accepts and erases generic declarations");
            assert!(javascript.trim().is_empty(), "unexpected JS: {javascript}");
            assert!(
                declarations.is_none(),
                "unexpected declarations: {declarations:?}"
            );
            assert!(
                warnings.is_empty(),
                "unexpected .d.ts warnings: {warnings:?}"
            );
        }
    }

    #[test]
    fn strict_parametric_validation_rejects_invalid_graphs_in_all_native_routes() {
        let path = Path::new("invalid-parametric-types.lykn");
        let cases = [
            (
                "duplicate binder",
                "(type (Pair T T) :constructors ((Both :T left :T right)))",
                "head",
            ),
            (
                "qualified binder",
                "(type (Box T.X) :constructors ((Wrap :number value)))",
                "head",
            ),
            (
                "built-in owner",
                "(type (number T) :constructors ((Wrap :T value)))",
                "head",
            ),
            (
                "built-in parameter",
                "(type (Box number) :constructors ((Wrap :number value)))",
                "head",
            ),
            (
                "wildcard binder",
                "(type (Box _) :constructors ((Wrap :number value)))",
                "head",
            ),
            (
                "unbound field",
                "(type (Box T) :constructors ((Wrap :U value)))",
                "field",
            ),
            (
                "bare generic owner",
                "(type (Option T) :constructors ((Some :T value) None)) (type (Box A) :constructors ((Wrap :Option value)))",
                "field",
            ),
            (
                "wrong arity",
                "(type (Pair T E) :constructors ((Both :T left :E right))) (type (Box A) :constructors ((Wrap (:Pair :A) value)))",
                "application",
            ),
            (
                "void field",
                "(type (Box T) :constructors ((Wrap :void value)))",
                "field",
            ),
            (
                "duplicate field",
                "(type (Box T) :constructors ((Wrap :T value :T value)))",
                "field",
            ),
            (
                "normalized case collision",
                "(type (Box T) :constructors ((Wrap-item :T x) (WrapItem :T y)))",
                "owner",
            ),
            (
                "primitive application",
                "(type (Box T) :constructors ((Wrap (:number :T) value)))",
                "application",
            ),
            (
                "parameter application",
                "(type (Box T) :constructors ((Wrap (:T :number) value)))",
                "application",
            ),
            (
                "nonregular recursion",
                "(type (Box T) :constructors ((Wrap (:Box :number) value)))",
                "recursion",
            ),
            (
                "mutual recursion",
                "(type (Left T) :constructors ((L (:Right :T) value))) (type (Right T) :constructors ((R (:Left :T) value)))",
                "cycle",
            ),
            (
                "inline export",
                "(export (type (Box T) :constructors ((Wrap :T value))))",
                "module",
            ),
            (
                "nested declaration",
                "(func outer :args () :body (type (Box T) :constructors ((Wrap :T value))) 42)",
                "module",
            ),
            (
                "macro-produced declaration",
                "(macro preserve (form) form) (preserve (type (Box T) :constructors ((Wrap :T value))))",
                "module",
            ),
            (
                "macro-produced declaration alongside direct owner",
                "(type (Box T) :constructors ((Wrap :T value))) (macro preserve (form) form) (preserve (type (Other U) (Another :U value)))",
                "module",
            ),
        ];

        for (label, source, category) in cases {
            let checked = match check_strict(source, path) {
                Err(error) => error,
                Ok(()) => {
                    panic!("{label}: invalid generic source unexpectedly passed strict check")
                }
            };
            assert!(
                checked
                    .to_string()
                    .contains(&format!("parametric type {category}:")),
                "{label}: unexpected check diagnostic: {checked}"
            );
            for strip_assertions in [false, true] {
                let compiled = compile_source(source, Some(path), strip_assertions, false)
                    .expect_err("invalid generic source must fail checked and stripped compile");
                assert!(
                    compiled
                        .to_string()
                        .contains(&format!("parametric type {category}:")),
                    "{label}: unexpected compile diagnostic: {compiled}"
                );
            }
        }

        let ordinary_macro_and_direct_owner = "(macro preserve (form) form)\n\
            (type (Box T) :constructors ((Wrap :T value)))\n\
            (bind box (Box:Wrap 42))\n\
            (console:log box:value)";
        check_strict(ordinary_macro_and_direct_owner, path)
            .expect("an unused macro definition may coexist with direct generic code");
        let javascript = compile_source(ordinary_macro_and_direct_owner, Some(path), false, false)
            .expect("direct generic code remains compilable with an unused macro");
        assert!(javascript.contains("Box.Wrap(42)"), "{javascript}");
        assert!(
            javascript.contains("console.log(box.value)"),
            "{javascript}"
        );
    }

    #[test]
    fn strict_parametric_modules_preserve_co_declared_monomorphic_types() {
        let path = Path::new("mixed-type-declarations.lykn");
        let source =
            "(type (Box T) :constructors ((Wrap :T value)))\n(type Color :constructors (Red Blue))";
        let (javascript, declarations, _) =
            compile_source_with_dts(source, Some(path), false, false)
                .expect("generic and monomorphic declarations coexist");
        assert!(
            javascript.contains("const Red"),
            "monomorphic type was erased: {javascript}"
        );
        assert!(
            javascript.contains("const Blue"),
            "monomorphic type was erased: {javascript}"
        );
        let declarations = declarations.expect("monomorphic declaration has .d.ts output");
        assert!(
            declarations.contains("Color"),
            "missing Color declaration: {declarations}"
        );
        assert!(
            !declarations.contains("Box"),
            "generic type leaked into .d.ts: {declarations}"
        );
        assert!(
            !declarations.contains("Wrap"),
            "generic case leaked into .d.ts: {declarations}"
        );
    }

    #[test]
    fn strict_parametric_module_keeps_ordinary_code_and_shadowed_bind() {
        let path = Path::new("mixed-parametric-source.lykn");
        let source = concat!(
            "(type (Option T) :constructors ((Some :T value) None))\n",
            "(bind (:Option :number) present (Option:Some 42))\n",
            "(func test :args (:function bind) :body (bind #a(42)))\n",
            "(console:log (test (fn (:array values) (get values 0))))",
        );
        check_strict(source, path)
            .expect("ordinary source coexists with a direct generic constructor");
        let (javascript, _, _) = compile_source_with_dts(source, Some(path), false, false)
            .expect("mixed source compiles through the strict native route");
        assert!(
            javascript.contains("Option.Some(42)"),
            "missing constructor: {javascript}"
        );
        assert!(
            javascript.contains("console.log"),
            "missing ordinary expression: {javascript}"
        );
        assert!(
            javascript.contains("function test"),
            "missing ordinary function: {javascript}"
        );
    }

    #[test]
    fn checked_applied_callable_parameters_keep_nominal_and_fixed_field_guards() {
        use std::process::Command;

        let source = "(type (Option T) :constructors ((Some :T value) None))\n\
                      (type (Result T E) :constructors ((Ok :T value) (Err :E error)))\n\
                      (type (Box T) :constructors ((Wrap :number id :T value)))\n\
                      (func accept-some :args ((:Option :number) item) :body item)\n\
                      (func accept-ok :args ((:Result :number :string) item) :body item)\n\
                      (func accept-err :args ((:Result :number :string) item) :body item)\n\
                      (func accept-box :args ((:Box :string) item) :body item)\n\
                      (console:log (get (accept-some (Option:Some 42)) \"value\")\n\
                                   (get (accept-ok (Result:Ok 43)) \"value\")\n\
                                   (get (accept-err (Result:Err \"missing\")) \"error\")\n\
                                   (get (accept-box (Box:Wrap 44 \"fixed\")) \"id\"))";
        let javascript = compile_source(
            source,
            Some(Path::new("parametric-callable.lykn")),
            false,
            false,
        )
        .expect("static contexts admit the checked generic arguments");
        assert!(javascript.contains("expected Option"), "{javascript}");
        assert!(javascript.contains("expected Result"), "{javascript}");
        assert!(javascript.contains("expected Box"), "{javascript}");
        assert!(
            javascript.contains("field 'id' expected number"),
            "{javascript}"
        );
        assert!(
            !javascript.contains("field 'value' expected T"),
            "{javascript}"
        );
        assert!(
            !javascript.contains("field 'error' expected E"),
            "{javascript}"
        );

        let directory = tempfile::tempdir().expect("create callable output fixture");
        let module = directory.path().join("parametric-callable.mjs");
        std::fs::write(&module, format!("{javascript}\nexport {{}};\n"))
            .expect("write checked callable module");
        let deno = std::env::var_os("LYKN_TEST_DENO").unwrap_or_else(|| "deno".into());
        let result = Command::new(deno)
            .args([
                "run",
                "--no-config",
                "--no-prompt",
                "--no-npm",
                "--cached-only",
            ])
            .arg(&module)
            .output()
            .expect("execute checked callable module with Deno");
        assert!(
            result.status.success(),
            "checked callable output failed: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&result.stdout),
            "42 43 missing 44\n"
        );
    }

    #[test]
    fn none_conditional_payload_conflict_remains_primary_in_all_native_routes() {
        let source = "(type (Option T) :constructors ((Some :T value) None))\n\
                      (bind (:Option :string) value (? (Boolean 1) Option:None (Option:Some 42)))";
        let path = Path::new("none-conflict.lykn");
        let checked =
            check_strict(source, path).expect_err("incompatible Some payload must fail check");
        assert!(checked.to_string().contains("Option.T"), "{checked}");
        assert!(
            !checked
                .to_string()
                .contains("no checked construction evidence"),
            "{checked}"
        );
        for strip_assertions in [false, true] {
            let compiled = compile_source(source, Some(path), strip_assertions, false)
                .expect_err("incompatible Some payload must fail checked and stripped compile");
            assert!(compiled.to_string().contains("Option.T"), "{compiled}");
            assert!(
                !compiled
                    .to_string()
                    .contains("no checked construction evidence"),
                "{compiled}"
            );
        }
    }

    #[test]
    fn strict_parametric_preflight_skips_ordinary_source_and_keeps_lax_legacy_rejection() {
        let path = Path::new("ordinary.lykn");
        assert!(
            !classifier::has_parametric_declaration_candidate(
                &reader::read("(bind answer 42)").expect("ordinary source reads")
            ),
            "ordinary source must bypass the pre-expansion resolver preflight"
        );
        let legacy = compile_source_lax(
            "(type (Box T) :constructors ((Wrap :T value)))",
            Some(path),
            false,
            false,
        )
        .expect_err("lax route retains the legacy generic-head rejection");
        assert!(
            legacy
                .to_string()
                .contains("type: first argument must be a type name")
        );
    }

    #[test]
    fn strict_parametric_nested_gate_respects_shadowing_quote_and_data_roles() {
        let path = Path::new("parametric-role-controls.lykn");
        let controls = [
            "(bind type (fn (:array head :number n) n)) (console:log (type #a(\"Box\" \"T\") 42))",
            "(macro keep (x) x) (bind type (fn (:number n) (console:log n))) (keep (type (+ 20 22)))",
            "(class C () (type (head) (return head))) (bind c (new C)) (console:log (c:type 42))",
            "(bind saved (quote (type (Box T) (Wrap :T value))))",
            "(let (type (+ 20 22)) (console:log type))",
        ];
        for source in controls {
            check_strict(source, path)
                .unwrap_or_else(|error| panic!("valid role control rejected: {source}: {error}"));
        }
    }

    #[test]
    fn default_freezes_flat_and_qualified_cases_with_lexical_aliases() {
        let path = Path::new("immutable-default.lykn");
        for source in [
            "(type Reading :constructors ((Recorded :number measurement))) (bind value (Recorded 1)) (bind alias value) (set! alias:measurement 2)",
            "(type Reading :constructors ((Recorded :number measurement))) (bind value (Reading:Recorded 1)) (bind alias value) (set! alias:measurement 2)",
            "(type Reading :constructors ((Recorded :number measurement))) (bind alias Reading) (set! alias:Recorded 2)",
            "(type Reading :constructors ((Recorded :number measurement) Missing)) (set! Reading:Missing:tag \"Other\")",
            "(type Reading :constructors ((Recorded :number measurement) Missing)) (bind empty Reading:Missing) (set! empty:tag \"Other\")",
            "(type Reading :constructors ((Recorded :number measurement) Missing)) (set! Missing:tag \"Other\")",
            "(type Reading :constructors ((Recorded :number measurement))) (set-symbol! (Recorded 1) \"measurement\" 2)",
            "(type Reading :constructors ((Recorded :number measurement))) (set-symbol! (Reading:Recorded 1) \"measurement\" 2)",
            "(type Box :constructors (Empty)) (bind item Empty) (delete item:tag)",
            "(type Box :constructors (Empty)) (bind item Box:Empty) (kernel:delete item:tag)",
            "(type Box :constructors ((Item :number value))) (bind item (Item 1)) (+= item:value 2)",
            "(type Box :constructors ((Item :number value))) (bind item (Box:Item 1)) (++ item:value)",
            "(type Box :constructors ((Item :number value))) (bind item (Box:Item 1)) (kernel:= item:value 2)",
            "(type Box :constructors ((Item :number value))) (bind item (Item 1)) (bind nested (fn () (delete item:value)))",
        ] {
            let error = check_strict(source, path).expect_err("known outer write is rejected");
            assert!(
                error.to_string().contains("forbids writes"),
                "{source}: {error}"
            );
        }
        let source = "(type Reading :constructors ((Recorded :object data) Missing)) (bind value (Recorded (object (x 1))))";
        for stripped in [false, true] {
            let js = compile_source(source, Some(path), stripped, true).unwrap();
            assert!(js.contains("ObjectFreeze"), "{js}");
        }
        let shadowed = "(type Reading :constructors ((Recorded :number measurement))) (bind value (Recorded 1)) (func change :args (:object value) :returns :void :body (set! value:measurement 2))";
        check_strict(shadowed, path).expect("shadowed foreign value remains writable");
        check_strict(
            "(type Reading :constructors ((Recorded :object data))) (bind value (Recorded (object (x 1)))) (set! value:data:x 2)",
            path,
        )
        .expect("nested foreign objects remain writable");
        check_strict(
            "(type Box :constructors ((Item :object value))) (bind item (Item (object (inner 1)))) (delete item:value:inner)",
            path,
        )
        .expect("deleting a nested foreign slot remains available");
        check_strict(
            "(type Box :constructors (Empty)) (bind item Empty) (func change :args (:object item) :returns :void :body (delete item:tag))",
            path,
        )
        .expect("a shadowed receiver remains foreign");
    }

    #[test]
    fn cell_writes_reject_frozen_receivers_and_preserve_nested_cells() {
        let path = Path::new("immutable-cell-targets.lykn");
        for receiver in ["(Item (obj))", "(Box:Item (obj))", "Empty", "Box:Empty"] {
            for operation in [
                "(swap! item (fn (:any previous) previous))",
                "(multi-swap! ((item (fn (:any previous) previous))))",
                "(reset! item 2)",
            ] {
                let source = format!(
                    "(type Box :constructors ((Item :object data) Empty)) (bind item {receiver}) {operation}"
                );
                let error = check_strict(&source, path).expect_err("frozen value is not a cell");
                assert!(
                    error.to_string().contains("forbids writes"),
                    "{source}: {error}"
                );
            }
        }
        for source in [
            "(bind cell-value (cell 1)) (swap! cell-value (fn (:number previous) previous)) (reset! cell-value 2)",
            "(type Box :constructors ((Item :object data))) (bind item (Box:Item (obj :value 1))) (swap! item:data (fn (:any previous) previous))",
            "(type Box :constructors (Empty)) (bind item Empty) (func change :args (:object item) :returns :void :body (swap! item (fn (:any previous) previous)))",
        ] {
            check_strict(source, path).expect("ordinary and nested cells remain writable");
        }
    }

    #[test]
    fn frozen_outer_profile_emits_freeze_only_for_the_selected_owner() {
        let path = Path::new("frozen-outer.lykn");
        let source = "(type Reading :constructors ((Recorded :number measurement)))";
        check_strict_with_frozen_outer(source, path, "Reading")
            .expect("a direct private monomorphic owner is eligible");

        let javascript = compile_source_with_frozen_outer(source, path, false, "Reading")
            .expect("profile compilation emits JavaScript");
        assert!(
            javascript.contains("ObjectFreeze0(adt_instance__gensym3)"),
            "{javascript}"
        );

        let default = compile_source(source, Some(path), false, true)
            .expect("the unprofiled route remains available");
        assert!(default.contains("ObjectFreeze0"), "{default}");
    }

    #[test]
    fn frozen_outer_profile_checks_and_erases_one_selected_generic_owner() {
        let path = Path::new("frozen-outer-generic.lykn");
        let source = concat!(
            "(type (Option T) :constructors ((Some :T value) None)) ",
            "(bind (:Option :number) number-value (Option:Some 42)) ",
            "(bind number-alias number-value) ",
            "(bind (:Option :number) checked-alias number-alias) ",
            "(bind (:Option :string) empty Option:None) ",
            "(bind (:Option :number) empty-again Option:None) ",
            "(type Mutable :constructors ((Cell :number value))) ",
            "(bind mutable (Mutable:Cell 1)) (set! mutable:value 2) ",
            "(console:log checked-alias empty empty-again)"
        );

        check_strict_with_frozen_outer(source, path, "Option")
            .expect("the selected direct generic owner uses the existing L2 application checks");

        for strip_assertions in [false, true] {
            let javascript =
                compile_source_with_frozen_outer(source, path, strip_assertions, "Option")
                    .expect("checked and stripped frozen-outer compile both succeed");
            assert_eq!(
                javascript.matches("const Option =").count(),
                1,
                "{javascript}"
            );
            assert!(javascript.contains("ObjectFreeze0"), "{javascript}");
            assert!(javascript.contains("Option.None"), "{javascript}");
            assert!(
                !javascript.contains("Some: field 'value' expected"),
                "generic field evidence must be erased from runtime output: {javascript}"
            );
        }

        let error = compile_source(source, Some(path), false, true)
            .expect_err("the default freezes both local owners");
        assert!(error.to_string().contains("forbids writes"), "{error}");
        let without_write = source.replace("(set! mutable:value 2)", "");
        let default = compile_source(&without_write, Some(path), false, true)
            .expect("the default route compiles without the write");
        assert!(
            default.contains("ObjectFreeze0"),
            "fielded generic values are frozen on the default route: {default}"
        );

        let generic_export = concat!(
            "(type (Option T) :constructors ((Some :T value) None)) ",
            "(exports (type Option))"
        );
        assert!(
            compile_source_with_exported_frozen_outer(generic_export, path, false, "Option")
                .is_err(),
            "generic owner exports remain deferred from the F1.2 package route"
        );

        let invalid_application = concat!(
            "(type (Option T) :constructors ((Some :T value) None)) ",
            "(bind (:Option :number) bad (Option:Some \"wrong\"))"
        );
        let error = check_strict_with_frozen_outer(invalid_application, path, "Option")
            .expect_err("frozen-outer selection retains all existing L2 checks");
        assert!(error.to_string().contains("Option.T"), "{error}");
    }

    #[test]
    fn frozen_outer_profile_rejects_generic_instance_writes_through_aliases() {
        let path = Path::new("frozen-outer-generic-write.lykn");
        let outer_write = concat!(
            "(type (Box T) :constructors ((Wrap :T value))) ",
            "(bind (:Box :number) box (Box:Wrap 1)) ",
            "(bind alias box) (set! alias:value 2)"
        );
        let error = check_strict_with_frozen_outer(outer_write, path, "Box")
            .expect_err("writes through an alias to a selected generic constructor value fail");
        assert!(
            error.to_string().contains("frozen-outer-v2 forbids writes"),
            "{error}"
        );
    }

    #[test]
    fn frozen_outer_profile_accepts_regular_recursive_generic_owners() {
        let path = Path::new("frozen-outer-recursive-generic.lykn");
        let source = concat!(
            "(type (List T) :constructors ((Nil) (Cons :T head (:List :T) tail))) ",
            "(bind (:List :number) values ",
            "(List:Cons 1 (List:Cons 2 List:Nil)))"
        );
        check_strict_with_frozen_outer(source, path, "List")
            .expect("regular self-recursion retains one ordered static instance");
        for strip_assertions in [false, true] {
            let javascript =
                compile_source_with_frozen_outer(source, path, strip_assertions, "List")
                    .expect("regular recursive owner compiles in checked and stripped modes");
            assert!(javascript.contains("const List ="), "{javascript}");
            assert!(javascript.contains("ObjectFreeze0"), "{javascript}");
        }
    }

    #[test]
    fn frozen_outer_profile_rejects_direct_and_aliased_outer_mutation() {
        let path = Path::new("frozen-outer-write.lykn");
        let cases = [
            "(type Reading :constructors ((Recorded :number measurement))) (set! Reading:Recorded 42)",
            "(type Reading :constructors ((Recorded :number measurement))) (bind reading (Reading:Recorded 42)) (bind alias reading) (set! alias:measurement 7)",
            "(type Reading :constructors ((Recorded :number measurement))) (bind reading (Reading:Recorded 42)) (Object:keys reading) (set! reading:measurement 7)",
        ];
        for source in cases {
            let error = check_strict_with_frozen_outer(source, path, "Reading")
                .expect_err("outer mutation must be rejected");
            assert!(
                error.to_string().contains("frozen-outer-v2 forbids writes"),
                "unexpected diagnostic for {source}: {error}"
            );
        }
    }

    #[test]
    fn frozen_outer_profile_allows_nested_referent_mutation_and_rebinding() {
        let path = Path::new("frozen-outer-controls.lykn");
        let source = concat!(
            "(type Reading :constructors ((Recorded :object measurement))) ",
            "(bind reading (Reading:Recorded (obj :grams 7))) ",
            "(set! reading:measurement:grams 8) ",
            "(bind alias reading) (Object:keys alias) ",
            "(bind other (obj :other 9))"
        );
        check_strict_with_frozen_outer(source, path, "Reading")
            .expect("nested referent writes and rebinding do not mutate the frozen outer");
    }

    #[test]
    fn frozen_outer_profile_respects_namespace_aliases_and_lexical_shadowing() {
        let path = Path::new("frozen-outer-identity.lykn");
        let aliased_namespace = concat!(
            "(type Reading :constructors ((Recorded :number measurement))) ",
            "(bind Reader Reading) (bind value (Reader:Recorded 1)) ",
            "(set! Reader:Recorded 2)"
        );
        let error = check_strict_with_frozen_outer(aliased_namespace, path, "Reading")
            .expect_err("an immutable namespace alias still identifies the selected owner");
        assert!(error.to_string().contains("frozen-outer-v2 forbids writes"));

        let shadowed_owner = concat!(
            "(type Reading :constructors ((Recorded :number measurement))) ",
            "(func f :args (:number Reading) :body (set! Reading:measurement 4))"
        );
        check_strict_with_frozen_outer(shadowed_owner, path, "Reading")
            .expect("a local parameter with the owner spelling shadows the namespace");
    }

    #[test]
    fn frozen_outer_profile_rejects_macro_invocations_but_not_unused_definitions() {
        let path = Path::new("frozen-outer-macros.lykn");
        let invoked = concat!(
            "(macro make-value () `(bind item (Reading:Recorded 3))) ",
            "(type Reading :constructors ((Recorded :number measurement))) (make-value)"
        );
        let error = check_strict_with_frozen_outer(invoked, path, "Reading")
            .expect_err("macro-generated executable source is outside the profile proof");
        assert!(
            error
                .to_string()
                .contains("does not accept user macro invocations")
        );

        let unused =
            reader::read("(macro unrelated () `42) (type Reading :constructors ((Recorded :number measurement)))")
                .expect("unused macro source parses");
        assert!(
            !contains_user_macro_invocation(&unused),
            "an unused macro definition is not an invocation"
        );
    }

    #[test]
    fn frozen_outer_facts_are_lexically_scoped_across_local_functions() {
        let path = Path::new("frozen-outer-function-scope.lykn");
        let nested_local = concat!(
            "(type Reading :constructors ((Recorded :object measurement) Missing)) ",
            "(bind recorded (obj :measurement (obj :grams 0))) ",
            "(func make :args () :returns :object :body ",
            "(bind recorded (Reading:Recorded (obj :grams 1))) recorded) ",
            "(set! recorded:measurement (obj :grams 23))"
        );
        check_strict_with_frozen_outer(nested_local, path, "Reading")
            .expect("a local constructor binding must not taint the outer ordinary binding");

        let outer_instance = concat!(
            "(type Reading :constructors ((Recorded :object measurement) Missing)) ",
            "(bind shared (obj :grams 0)) ",
            "(bind recorded (Reading:Recorded shared)) ",
            "(func inspect :args (:object recorded) :returns :object :body recorded) ",
            "(bind keys (Object:keys recorded)) ",
            "(set! recorded:measurement (obj :grams 23))"
        );
        let error = check_strict_with_frozen_outer(outer_instance, path, "Reading")
            .expect_err("a parameter shadow inside a local function cannot erase the outer fact");
        assert!(error.to_string().contains("frozen-outer-v2 forbids writes"));
    }

    #[test]
    fn frozen_outer_export_uses_v2_abi_and_readonly_payload_types() {
        let path = Path::new("frozen-outer-export.lykn");
        let source = concat!(
            "(type Reading :constructors ((Recorded :object measurement) Missing)) ",
            "(type Partner :constructors ((Made))) ",
            "(exports (type Reading) (type Partner))"
        );
        check_strict_with_frozen_outer(source, path, "Reading")
            .expect("explicit selected owner type export is accepted by check");
        let (javascript, declarations) =
            compile_source_with_exported_frozen_outer(source, path, false, "Reading")
                .expect("explicit type export compiles for isolated package output");
        assert!(
            javascript.contains("__lykn_adt_v2_owner_Reading"),
            "{javascript}"
        );
        assert!(
            javascript.contains("__lykn_adt_v2_case_Reading_Recorded"),
            "{javascript}"
        );
        assert!(
            !javascript.contains("__lykn_adt_v1_owner_Reading"),
            "{javascript}"
        );
        assert!(
            javascript.contains("__lykn_adt_v1_owner_Partner"),
            "{javascript}"
        );
        assert!(
            declarations.contains("__lykn_adt_v2_owner_Reading"),
            "{declarations}"
        );
        assert!(
            declarations.contains("readonly [\"measurement\"]: object"),
            "{declarations}"
        );
        assert!(
            !declarations.contains("__lykn_adt_v1_case_Reading_"),
            "{declarations}"
        );
        assert!(
            declarations.contains("__lykn_adt_v1_owner_Partner"),
            "{declarations}"
        );
        assert!(
            compile_source_with_frozen_outer(source, path, false, "Reading").is_err(),
            "the private stdout route does not publish v2 aliases"
        );
    }

    #[test]
    fn frozen_outer_export_collision_checks_use_the_selected_abi_version() {
        let path = Path::new("frozen-outer-export-collision.lykn");
        let v1_name_is_not_selected = concat!(
            "(type Reading :constructors ((Recorded :number measurement))) ",
            "(bind __lykn_adt_v1_owner_Reading 1) ",
            "(exports (type Reading))"
        );
        compile_source_with_exported_frozen_outer(v1_name_is_not_selected, path, false, "Reading")
            .expect("selected Reading emits v2 names, so its old v1 name is ordinary source");

        let v2_collision = concat!(
            "(type Reading :constructors ((Recorded :number measurement))) ",
            "(bind __lykn_adt_v2_owner_Reading 1) ",
            "(exports (type Reading))"
        );
        let error = compile_source_with_exported_frozen_outer(v2_collision, path, false, "Reading")
            .expect_err("a source binding cannot collide with the selected v2 ABI");
        assert!(error.to_string().contains("__lykn_adt_v2_owner_Reading"));
    }

    #[test]
    fn frozen_outer_package_writer_is_fresh_and_installs_metadata_last() {
        let root = tempfile::tempdir().expect("temporary root");
        let package = root.path().join("producer");
        write_frozen_outer_package(
            &package,
            "export const Reading = {};",
            "export type Reading = never;",
        )
        .expect("new trial package writes");
        assert_eq!(
            std::fs::read_to_string(package.join("mod.js")).expect("JS artifact"),
            "export const Reading = {};\n"
        );
        assert_eq!(
            std::fs::read_to_string(package.join("mod.d.ts")).expect("declaration artifact"),
            "export type Reading = never;\n"
        );
        let metadata: serde_json::Value = serde_json::from_slice(
            &std::fs::read(package.join("package.json")).expect("package metadata"),
        )
        .expect("valid package metadata");
        assert_eq!(metadata["name"], "@lykn-trial/frozen-outer");
        assert_eq!(metadata["version"], "0.0.0");
        assert_eq!(metadata["private"], true);
        assert_eq!(metadata["type"], "module");
        assert_eq!(metadata["exports"]["."]["types"], "./mod.d.ts");
        assert_eq!(metadata["exports"]["."]["import"], "./mod.js");

        let error = write_frozen_outer_package(&package, "changed", "changed")
            .expect_err("existing package destinations are never overwritten");
        assert!(
            matches!(&error, CompileError::TrialPackageIo { source, .. }
                if source.kind() == std::io::ErrorKind::AlreadyExists),
            "{error}"
        );
        assert_eq!(
            std::fs::read_to_string(package.join("mod.js")).expect("original JS remains"),
            "export const Reading = {};\n"
        );
    }

    #[test]
    fn frozen_outer_cleanup_preserves_a_foreign_file_after_create_new_refusal() {
        let root = tempfile::tempdir().expect("temporary root");
        let package = root.path().join("producer");
        std::fs::create_dir(&package).expect("fresh package directory");
        let owned_js = package.join("mod.js");
        let foreign_package_json = package.join("package.json");
        let foreign_bytes = b"foreign package state\n";
        let mut cleanup = TrialPackageCleanup {
            path: package.clone(),
            owned_files: Vec::new(),
            committed: false,
        };
        write_new_package_file(&owned_js, b"owned js", &mut cleanup)
            .expect("first artifact belongs to this writer");
        std::fs::write(&foreign_package_json, foreign_bytes).expect("concurrent foreign file");

        let error =
            write_new_package_file(&foreign_package_json, b"attempted metadata", &mut cleanup)
                .expect_err("create_new refuses the foreign metadata path");
        assert!(error.to_string().contains("File exists"), "{error}");
        drop(cleanup);

        assert!(!owned_js.exists(), "the first owned artifact is cleaned up");
        assert_eq!(
            std::fs::read(&foreign_package_json).expect("foreign bytes remain"),
            foreign_bytes
        );
        assert!(
            package.is_dir(),
            "non-recursive cleanup leaves foreign state"
        );
    }

    #[test]
    fn frozen_outer_package_writer_rejects_ordinary_build_and_dist_roots() {
        let root = tempfile::tempdir().expect("temporary root");
        let build = root.path().join("target/lykn/build/producer");
        std::fs::create_dir_all(build.parent().expect("build parent")).expect("build root");
        let error = write_frozen_outer_package(&build, "js", "dts")
            .expect_err("trial output cannot touch normal build output");
        assert!(error.to_string().contains("ordinary `target/lykn/build`"));
        assert!(!build.exists());
    }
}
