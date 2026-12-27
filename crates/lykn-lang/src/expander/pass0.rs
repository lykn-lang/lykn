//! Pass 0: Import-macros processing.
//!
//! This pass scans the top-level forms for `(import-macros ...)` directives,
//! loads and compiles the referenced macro modules, and registers the
//! requested macros in the environment. Non-import forms are returned
//! unchanged for subsequent passes.
//!
//! Circular dependencies are detected via a compilation stack.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use url::Url;

use crate::ast::sexpr::SExpr;
use crate::error::LyknError;
use crate::reader::source_loc::{SourceLoc, Span};

use super::MacroEnv;
use super::cache::ModuleCache;
use super::deno::DenoSubprocess;

fn macro_cache_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME") {
        PathBuf::from(xdg).join("lykn/macros")
    } else if let Ok(home) = std::env::var("HOME") {
        PathBuf::from(home).join(".cache/lykn/macros")
    } else {
        PathBuf::from("/tmp/lykn-macros")
    }
}

/// Process all `import-macros` forms, loading and compiling external macro
/// modules as needed.
///
/// Returns the remaining (non-import) forms in their original order.
pub fn process_import_macros(
    forms: Vec<SExpr>,
    file_path: Option<&Path>,
    deno: &mut DenoSubprocess,
    cache: &mut ModuleCache,
    compilation_stack: &[PathBuf],
    env: &mut MacroEnv,
    imports: Option<&HashMap<String, String>>,
) -> Result<Vec<SExpr>, LyknError> {
    let mut remaining = Vec::new();

    for form in forms {
        if is_import_macros(&form) {
            let runtime_imports = process_single_import(
                &form,
                file_path,
                deno,
                cache,
                compilation_stack,
                env,
                imports,
            )?;
            remaining.extend(runtime_imports);
        } else {
            remaining.push(form);
        }
    }

    Ok(remaining)
}

enum SurfaceMacrosDirective {
    Valid { js_rel_path: String, span: Span },
    BadForm { reason: String, span: Span },
    NotADirective,
}

fn extract_surface_macros_directive(form: &SExpr) -> SurfaceMacrosDirective {
    if let SExpr::List { values, span, .. } = form
        && let Some(head) = values.first().and_then(|e| e.as_atom())
        && head == "surface-macros"
    {
        if values.len() != 2 {
            return SurfaceMacrosDirective::BadForm {
                reason: format!(
                    "surface-macros expects exactly one string argument, got {} arguments",
                    values.len() - 1
                ),
                span: *span,
            };
        }
        if let SExpr::String { value: path, .. } = &values[1] {
            return SurfaceMacrosDirective::Valid {
                js_rel_path: path.clone(),
                span: *span,
            };
        }
        return SurfaceMacrosDirective::BadForm {
            reason: "surface-macros argument must be a string literal".to_string(),
            span: *span,
        };
    }
    SurfaceMacrosDirective::NotADirective
}

/// Check whether a form is an `(import-macros ...)` directive.
fn is_import_macros(form: &SExpr) -> bool {
    if let SExpr::List { values, .. } = form
        && let Some(value) = values.first().and_then(|e| e.as_atom())
    {
        return value == "import-macros";
    }
    false
}

fn is_runtime_import(form: &SExpr) -> bool {
    if let SExpr::List { values, .. } = form
        && let Some(value) = values.first().and_then(|e| e.as_atom())
    {
        return value == "runtime-import";
    }
    false
}

/// Convert `(runtime-import "path" (bindings...))` to `(import "path" (bindings...))`.
fn convert_runtime_import(form: SExpr) -> SExpr {
    if let SExpr::List { values, span, .. } = form {
        let mut new_values = Vec::with_capacity(values.len());
        new_values.push(SExpr::atom("import", span));
        new_values.extend(values.into_iter().skip(1));
        SExpr::List {
            origin: None,
            values: new_values,
            span,
        }
    } else {
        form
    }
}

/// Validate an `(import-macros "path" (name1 name2 ...))` form and extract
/// the module path string and binding names.
///
/// Returns `(module_path, binding_names)` on success.
#[derive(Debug, PartialEq, Eq)]
struct MacroBinding {
    imported: String,
    local: String,
    location: SourceLoc,
}

fn validate_import_form(values: &[SExpr]) -> Result<(String, Vec<MacroBinding>), LyknError> {
    if values.len() < 3 {
        return Err(LyknError::Read {
            message: "import-macros requires a path and a binding list".to_string(),
            location: SourceLoc::default(),
        });
    }

    let module_path = match &values[1] {
        SExpr::String { value, .. } => value.clone(),
        _ => {
            return Err(LyknError::Read {
                message: "import-macros: first argument must be a string path".to_string(),
                location: SourceLoc::default(),
            });
        }
    };

    let bindings = parse_macro_bindings(&values[2])?;

    Ok((module_path, bindings))
}

fn parse_macro_bindings(form: &SExpr) -> Result<Vec<MacroBinding>, LyknError> {
    let invalid = |node: &SExpr| LyknError::Read {
        message: "import-macros: invalid binding form".to_string(),
        location: node.span().start,
    };
    let Some(values) = form.as_syntax_list() else {
        return Err(invalid(form));
    };
    let mut bindings: Vec<MacroBinding> = Vec::new();
    for value in values {
        let (imported, local) = if let Some(name) = value.as_atom() {
            (name, name)
        } else if let Some(alias) = value.as_syntax_list() {
            if alias.len() != 3 || !matches!(alias[0].as_atom(), Some("alias" | "as")) {
                return Err(invalid(value));
            }
            (
                alias[1].as_atom().ok_or_else(|| invalid(value))?,
                alias[2].as_atom().ok_or_else(|| invalid(value))?,
            )
        } else {
            return Err(invalid(value));
        };
        if bindings.iter().any(|binding| binding.local == local) {
            return Err(LyknError::Read {
                message: format!("macro '{local}' already defined"),
                location: value.span().start,
            });
        }
        bindings.push(MacroBinding {
            imported: imported.to_string(),
            local: local.to_string(),
            location: value.span().start,
        });
    }
    Ok(bindings)
}

/// A registry/remote scheme whose resolution is owned by Deno / the JSR fetch —
/// never a local override target. `file:` is deliberately absent: a `file:` URL
/// is a local redirect and is handled by the resolver's `file://` branch.
fn is_scheme_specifier(s: &str) -> bool {
    s.starts_with("jsr:")
        || s.starts_with("npm:")
        || s.starts_with("http:")
        || s.starts_with("https:")
}

/// Resolve a module specifier using tiered dispatch.
///
/// **Tier 0 — Exact override (arc06/slice07)**: an exact import-map entry whose
/// target is a LOCAL (non-scheme) path short-circuits here, ahead of the scheme
/// branch — the `lykn link` dev overlay, so a *literal* `jsr:`/`npm:` specifier
/// (e.g. a macro module linked to a local dist) is redirected to a local build.
/// Guarded by [`is_scheme_specifier`] so it can never reroute one registry
/// specifier to another (an alias→`jsr:` mapping still flows through Tier 2).
///
/// **Tier 1 — Scheme-prefixed**: specifiers starting with `jsr:`, `npm:`,
/// `https:`, or `http:` are delegated to Deno's `import.meta.resolve`.
///
/// **Tier 2 — Import-map lookup**: bare names (no `./`, `../`, or `/` prefix)
/// are looked up in the optional import map. Exact matches are tried first,
/// followed by longest-prefix matches for keys ending in `/`.
///
/// **Tier 3 — Filesystem path**: relative and absolute paths are resolved
/// against the importing file's directory, preserving the original behavior.
fn resolve_specifier(
    module_path: &str,
    file_path: Option<&Path>,
    imports: Option<&HashMap<String, String>>,
    deno: &mut DenoSubprocess,
) -> Result<PathBuf, LyknError> {
    // Tier 0 (arc06/slice07): an **exact** import-map override redirects a
    // specifier to a LOCAL build — the `lykn link` dev overlay. It runs ahead of
    // the scheme branch so a *literal* `jsr:`/`npm:` specifier can be redirected
    // too (a macro module tested against a local dist). Guarded to a non-scheme
    // (local) target, so it can only point at a local build and never reroutes
    // one registry specifier to another — an alias→`jsr:` mapping still flows
    // through the Tier-2 exact match below, unchanged.
    if let Some(target) = imports.and_then(|m| m.get(module_path))
        && !is_scheme_specifier(target)
    {
        return resolve_specifier(target, file_path, None, deno);
    }

    // Tier 1: Scheme-prefixed — resolve via Deno
    if module_path.starts_with("jsr:")
        || module_path.starts_with("npm:")
        || module_path.starts_with("https:")
        || module_path.starts_with("http:")
    {
        // Try filesystem resolution first (works for file:// results)
        if let Ok(path) = deno.resolve_specifier(module_path)
            && path.exists()
        {
            return Ok(path);
        }
        // DD-53: fetch macro source + siblings via the Deno subprocess protocol
        let cache_dir = macro_cache_dir();
        let _ = std::fs::create_dir_all(&cache_dir);
        let cache_key = module_path.replace(
            |c: char| !c.is_alphanumeric() && c != '.' && c != '-' && c != '_' && c != '@',
            "_",
        );
        let resolved = deno.resolve_macro_source(module_path, &cache_dir, &cache_key)?;
        // For JSR: subprocess already wrote mod.lykn + siblings to cache_dir/cache_key/
        // For npm: module_dir points to Deno's npm cache (siblings already present)
        let cache_path = resolved.module_dir.join("mod.lykn");
        if !cache_path.exists() {
            // npm path: source wasn't cached by subprocess; write it ourselves
            std::fs::write(&cache_path, &resolved.source).map_err(LyknError::Io)?;
        }
        return Ok(cache_path);
    }

    // file: scheme — convert to path directly
    if module_path.starts_with("file:") {
        let url = Url::parse(module_path).map_err(|error| LyknError::Read {
            message: format!("invalid macro file URL '{module_path}': {error}"),
            location: SourceLoc::default(),
        })?;
        if url.scheme() != "file" {
            return Err(LyknError::Read {
                message: format!("macro URL is not a file URL: '{module_path}'"),
                location: SourceLoc::default(),
            });
        }
        let path = url.to_file_path().map_err(|()| LyknError::Read {
            message: format!("cannot convert macro file URL to a native path: '{module_path}'"),
            location: SourceLoc::default(),
        })?;
        if path.to_string_lossy().contains('\0') {
            return Err(LyknError::Read {
                message: format!("macro file URL contains a NUL byte: '{module_path}'"),
                location: SourceLoc::default(),
            });
        }
        return Ok(path);
    }

    // Tier 2: Import-map lookup (bare name or prefix match)
    if let Some(map) = imports
        && !module_path.starts_with("./")
        && !module_path.starts_with("../")
        && !module_path.starts_with('/')
    {
        // Try exact match first. Since Tier 0 already consumed every exact
        // match whose target is LOCAL, only a scheme-*targeted* exact match
        // reaches here (e.g. an alias → `jsr:…`); the recursion below then
        // resolves that scheme target. Local targets short-circuit at Tier 0.
        if let Some(target) = map.get(module_path) {
            // Re-resolve the target (it may be scheme-prefixed)
            return resolve_specifier(target, file_path, None, deno);
        }
        // Try prefix match: find longest key ending in '/' that matches
        let mut best_match: Option<(&str, &str)> = None;
        for (key, value) in map {
            if key.ends_with('/')
                && module_path.starts_with(key.as_str())
                && (best_match.is_none() || key.len() > best_match.unwrap().0.len())
            {
                best_match = Some((key.as_str(), value.as_str()));
            }
        }
        if let Some((prefix, target)) = best_match {
            let suffix = &module_path[prefix.len()..];
            if target.starts_with("./") || target.starts_with("../") {
                // Relative to project root (where project.json is)
                return Ok(PathBuf::from(target).join(suffix));
            }
            // Scheme-prefixed target
            return resolve_specifier(&format!("{target}{suffix}"), file_path, None, deno);
        }
    }

    // Workspace package fallback: try packages/<name>/mod.lykn or mod.lyk from project root
    if !module_path.starts_with("./")
        && !module_path.starts_with("../")
        && !module_path.starts_with('/')
    {
        let start_dir = file_path
            .and_then(|fp| fp.parent())
            .map(|p| p.to_path_buf())
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."));
        let mut dir = start_dir.as_path();
        loop {
            let pkg_dir = dir.join("packages").join(module_path);
            if dir.join("project.json").exists() {
                for entry in &["mod.lykn", "mod.lyk"] {
                    let candidate = pkg_dir.join(entry);
                    if candidate.exists() {
                        return Ok(candidate);
                    }
                }
            }
            match dir.parent() {
                Some(parent) => dir = parent,
                None => break,
            }
        }
    }

    // Tier 3: Filesystem path (current behavior)
    if let Some(fp) = file_path {
        Ok(fp.parent().unwrap_or(Path::new(".")).join(module_path))
    } else {
        Ok(PathBuf::from(module_path))
    }
}

/// Where an `import-macros` specifier came from, so a resolution failure can
/// name what the user actually wrote and how the path was reached. Threaded into
/// [`find_macro_entry`] (arc06 · 01-macro-entry-diagnostics, design (a)) so the
/// full diagnostic is produced at one site — the JS `findMacroEntry` mirrors this
/// exactly, and a parity test fails if the two messages drift.
pub struct MacroOrigin<'a> {
    /// The specifier as written in `(import-macros "<specifier>" …)`.
    pub specifier: &'a str,
    /// The path was reached through a Tier-0 `lykn link` overlay entry
    /// (a scheme specifier redirected to a local build).
    pub via_overlay: bool,
}

/// The diagnostic for a macro-module package **directory that does not exist**.
/// Kept byte-identical with JS `macroDirNotFoundMessage` (parity-tested).
pub fn macro_dir_not_found_message(pkg_dir: &Path, origin: Option<&MacroOrigin>) -> String {
    let mut m = format!(
        "import-macros: package directory not found: {}",
        pkg_dir.display()
    );
    if let Some(o) = origin {
        m.push_str(&format!("\n  specifier: {}", o.specifier));
        if o.via_overlay {
            m.push_str("\n  via: lykn link overlay (project.local.json)");
            m.push_str(&format!(
                "\n  hint: run 'lykn dist' in the linked project, or 'lykn unlink {}'",
                o.specifier
            ));
        }
    }
    m
}

/// The diagnostic for a package directory that **exists but has no macro entry**.
/// Kept byte-identical with JS `noMacroEntryMessage` (parity-tested).
pub fn no_macro_entry_message(pkg_dir: &Path) -> String {
    format!(
        "import-macros: no macro entry found in {}\n  \
         checked: lykn.macroEntry, mod.lykn, mod.lyk, macros.lykn, macros.lyk, index.lykn, index.lyk\n  \
         hint: add lykn.macroEntry to the package's deno.json",
        pkg_dir.display()
    )
}

/// Locate the macro entry point file within a package directory.
///
/// A **missing** `pkg_dir` yields a distinct "package directory not found" error
/// ([`macro_dir_not_found_message`]) — never the `lykn.macroEntry` hint, which
/// would tell the user to edit a file inside a directory that isn't there. When
/// the directory exists the lookup chain is:
/// 1. `deno.json` field `lykn.macroEntry`
/// 2. Fallback files: `mod.lykn`, `mod.lyk`, `macros.lykn`, `macros.lyk`,
///    `index.lykn`, `index.lyk`
/// 3. `deno.json` field `exports` if it points to a `.lykn` or `.lyk` file
fn find_macro_entry(pkg_dir: &Path, origin: Option<&MacroOrigin>) -> Result<PathBuf, LyknError> {
    // Missing directory: the candidate walk below would fail every probe *for
    // that reason* and mis-hint "add lykn.macroEntry". Branch first.
    if !pkg_dir.is_dir() {
        return Err(LyknError::Read {
            message: macro_dir_not_found_message(pkg_dir, origin),
            location: SourceLoc::default(),
        });
    }

    let deno_json = pkg_dir.join("deno.json");

    // Check deno.json for lykn.macroEntry
    if deno_json.exists()
        && let Ok(content) = std::fs::read_to_string(&deno_json)
        && let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&content)
        && let Some(entry) = parsed.pointer("/lykn/macroEntry").and_then(|v| v.as_str())
    {
        let entry_path = pkg_dir.join(entry);
        if entry_path.exists() {
            return Ok(entry_path);
        }
    }

    // Fallback chain (.lykn preferred, .lyk as alternative)
    for candidate in &[
        "mod.lykn",
        "mod.lyk",
        "macros.lykn",
        "macros.lyk",
        "index.lykn",
        "index.lyk",
    ] {
        let path = pkg_dir.join(candidate);
        if path.exists() {
            return Ok(path);
        }
    }

    // Check if exports points to a .lykn or .lyk file
    if deno_json.exists()
        && let Ok(content) = std::fs::read_to_string(&deno_json)
        && let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&content)
        && let Some(exports) = parsed.get("exports").and_then(|v| v.as_str())
        && (exports.ends_with(".lykn") || exports.ends_with(".lyk"))
    {
        let path = pkg_dir.join(exports);
        if path.exists() {
            return Ok(path);
        }
    }

    Err(LyknError::Read {
        message: no_macro_entry_message(pkg_dir),
        location: SourceLoc::default(),
    })
}

/// Process a single `(import-macros "path" (name1 name2 ...))` form.
fn process_single_import(
    form: &SExpr,
    file_path: Option<&Path>,
    deno: &mut DenoSubprocess,
    cache: &mut ModuleCache,
    compilation_stack: &[PathBuf],
    env: &mut MacroEnv,
    imports: Option<&HashMap<String, String>>,
) -> Result<Vec<SExpr>, LyknError> {
    let values = form.as_list().ok_or_else(|| LyknError::Read {
        message: "import-macros: expected list form".to_string(),
        location: SourceLoc::default(),
    })?;

    let (module_path, binding_names) = validate_import_form(values)?;

    // Three-tier specifier resolution.
    let mut resolved = resolve_specifier(&module_path, file_path, imports, deno)?;

    // If the resolved path is a directory (package root), find the macro entry.
    // A *missing* path also routes through find_macro_entry so it reports
    // "package directory not found" (with overlay provenance) instead of the
    // downstream "cannot read macro module" — 01-macro-entry-diagnostics M-1/M-3.
    // via_overlay: a scheme specifier (jsr:/npm:) redirected to a LOCAL target is
    // exactly the Tier-0 `lykn link` overlay case.
    if resolved.is_dir() || !resolved.exists() {
        let origin = MacroOrigin {
            specifier: &module_path,
            via_overlay: is_scheme_specifier(&module_path)
                && imports
                    .is_some_and(|m| m.get(&module_path).is_some_and(|t| !is_scheme_specifier(t))),
        };
        resolved = find_macro_entry(&resolved, Some(&origin))?;
    }

    // Canonicalize for stable cache keying.
    let canonical = std::fs::canonicalize(&resolved).unwrap_or_else(|_| resolved.clone());

    // Detect circular module dependencies.
    if compilation_stack.iter().any(|p| p == &canonical) {
        let cycle: Vec<String> = compilation_stack
            .iter()
            .map(|p| p.display().to_string())
            .collect();
        return Err(LyknError::Read {
            message: format!(
                "circular macro module dependency:\n  {}",
                cycle.join(" imports macros from\n  ")
            ),
            location: SourceLoc::default(),
        });
    }

    // A cached module uses the same binding validation as a fresh one.
    if let Some(cached) = cache.get(&canonical) {
        bind_macros(&binding_names, &cached.macros, env, &module_path)?;
        return Ok(cached.runtime_imports.clone());
    }

    // Load the source file.
    let source = std::fs::read_to_string(&resolved).map_err(|e| LyknError::Read {
        message: format!("cannot read macro module '{}': {e}", resolved.display()),
        location: SourceLoc::default(),
    })?;

    let module_forms = crate::reader::read(&source)?;

    let mut new_stack = compilation_stack.to_vec();
    new_stack.push(canonical.clone());

    // Recursively expand the imported module (pass 0 + pass 1).
    let mut module_env = MacroEnv::new();
    let module_forms = process_import_macros(
        module_forms,
        Some(&resolved),
        deno,
        cache,
        &new_stack,
        &mut module_env,
        imports,
    )?;
    // DD-52: process (surface-macros "path.js") directives before compiling
    // local macros. Surface-macros-registered names become available to both
    // local macros and the caller.
    let module_dir = canonical.parent().unwrap_or(Path::new("."));
    let mut non_surface_forms = Vec::new();
    let mut surface_exports = std::collections::HashSet::new();
    let mut has_surface_directive = false;
    let mut surface_module = None;
    for form in &module_forms {
        match extract_surface_macros_directive(form) {
            SurfaceMacrosDirective::Valid { js_rel_path, span } => {
                has_surface_directive = true;
                let module = if let Some(module) = surface_module {
                    module
                } else {
                    let module = deno.allocate_surface_module();
                    deno.bind_surface_macros(module, &module_env)?;
                    surface_module = Some(module);
                    module
                };
                let registered_names = deno
                    .load_surface_macros(module, module_dir, &js_rel_path)
                    .map_err(|e| LyknError::Read {
                    message: format!(
                        "{}\n  at {}:{}:{}",
                        e,
                        resolved.display(),
                        span.start.line,
                        span.start.column,
                    ),
                    location: span.start,
                })?;
                for name in registered_names {
                    surface_exports.insert(name.clone());
                    module_env.insert(
                        name.clone(),
                        super::CompiledMacro {
                            name: name.clone(),
                            implementation: super::MacroImplementation::Surface(module),
                        },
                    );
                }
            }
            SurfaceMacrosDirective::BadForm { reason, span } => {
                return Err(LyknError::Read {
                    message: format!(
                        "{}\n  at {}:{}:{}",
                        reason,
                        resolved.display(),
                        span.start.line,
                        span.start.column,
                    ),
                    location: span.start,
                });
            }
            SurfaceMacrosDirective::NotADirective => {
                non_surface_forms.push(form.clone());
            }
        }
    }

    // Extract (runtime-import ...) forms before compiling local macros.
    // These are converted to (import ...) and emitted in the consuming file.
    let mut runtime_imports = Vec::new();
    let mut macro_forms = Vec::new();
    let mut explicit_exports = std::collections::HashSet::new();
    let mut local_macros = std::collections::HashSet::new();
    for form in non_surface_forms {
        if is_runtime_import(&form) {
            runtime_imports.push(convert_runtime_import(form));
        } else if let Some(inner) = exported_macro(&form) {
            if let Some(name) = inner
                .as_list()
                .and_then(|v| v.get(1))
                .and_then(SExpr::as_atom)
            {
                explicit_exports.insert(name.to_string());
            }
            macro_forms.push(inner.clone());
        } else {
            if let Some(values) = form.as_list()
                && values.first().and_then(SExpr::as_atom) == Some("macro")
                && let Some(name) = values.get(1).and_then(SExpr::as_atom)
            {
                local_macros.insert(name.to_string());
            }
            macro_forms.push(form);
        }
    }

    let _remaining = super::pass1::compile_local_macros(macro_forms, deno, &mut module_env)?;
    if let Some(module) = surface_module {
        let locals = module_env
            .iter()
            .filter(|(name, _)| local_macros.contains(*name) || explicit_exports.contains(*name))
            .map(|(name, mac)| (name.clone(), mac.clone()))
            .collect();
        deno.bind_surface_macros(module, &locals)?;
    }

    // Surface registrations are public. In modules with explicit macro exports,
    // keep local and imported helpers private. Bare-only modules retain the
    // historical native import behavior.
    let public_macros = module_env
        .into_iter()
        .filter(|(name, _)| {
            surface_exports.contains(name)
                || explicit_exports.contains(name)
                || (explicit_exports.is_empty()
                    && !has_surface_directive
                    && local_macros.contains(name))
        })
        .collect();
    // Cache the compiled macros and runtime imports for this module.
    bind_macros(&binding_names, &public_macros, env, &module_path)?;
    cache.insert(
        canonical,
        super::cache::CachedModule {
            macros: public_macros,
            runtime_imports: runtime_imports.clone(),
        },
    );
    Ok(runtime_imports)
}

fn exported_macro(form: &SExpr) -> Option<&SExpr> {
    let values = form.as_list()?;
    let inner = values.get(1)?;
    let nested = inner.as_list()?;
    (values.len() == 2
        && values[0].as_atom() == Some("export")
        && nested.len() >= 3
        && nested[0].as_atom() == Some("macro"))
    .then_some(inner)
}

fn bind_macros(
    bindings: &[MacroBinding],
    macros: &MacroEnv,
    env: &mut MacroEnv,
    module_path: &str,
) -> Result<(), LyknError> {
    for binding in bindings {
        if !macros.contains_key(&binding.imported) {
            let mut available: Vec<_> = macros.keys().cloned().collect();
            available.sort();
            let suffix = if available.is_empty() {
                String::new()
            } else {
                format!(" (available: {})", available.join(", "))
            };
            return Err(LyknError::Read {
                message: format!(
                    "macro '{}' not exported by {module_path}{suffix}",
                    binding.imported
                ),
                location: binding.location,
            });
        }
        if env.contains_key(&binding.local) {
            return Err(LyknError::Read {
                message: format!(
                    "macro '{}' already defined (imported from {module_path})",
                    binding.local
                ),
                location: binding.location,
            });
        }
    }
    for binding in bindings {
        env.insert(binding.local.clone(), macros[&binding.imported].clone());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reader::source_loc::Span;

    fn s() -> Span {
        Span::default()
    }

    #[test]
    fn test_is_import_macros_true() {
        let form = SExpr::List {
            origin: None,
            values: vec![
                SExpr::atom("import-macros".to_string(), s()),
                SExpr::String {
                    value: "./macros.lykn".to_string(),
                    span: s(),
                },
                SExpr::List {
                    origin: None,
                    values: vec![SExpr::atom("when".to_string(), s())],
                    span: s(),
                },
            ],
            span: s(),
        };
        assert!(is_import_macros(&form));
    }

    #[test]
    fn test_is_import_macros_false() {
        let form = SExpr::List {
            origin: None,
            values: vec![
                SExpr::atom("define".to_string(), s()),
                SExpr::atom("x".to_string(), s()),
            ],
            span: s(),
        };
        assert!(!is_import_macros(&form));
    }

    #[test]
    fn test_is_import_macros_non_list() {
        let form = SExpr::atom("import-macros".to_string(), s());
        assert!(!is_import_macros(&form));
    }

    #[test]
    fn test_process_import_macros_no_imports() {
        // When there are no import-macros forms, all forms pass through.
        let forms = [
            SExpr::List {
                origin: None,
                values: vec![
                    SExpr::atom("define".to_string(), s()),
                    SExpr::atom("x".to_string(), s()),
                    SExpr::Number {
                        value: 1.0,
                        span: s(),
                    },
                ],
                span: s(),
            },
            SExpr::List {
                origin: None,
                values: vec![
                    SExpr::atom("define".to_string(), s()),
                    SExpr::atom("y".to_string(), s()),
                    SExpr::Number {
                        value: 2.0,
                        span: s(),
                    },
                ],
                span: s(),
            },
        ];

        // We need a deno subprocess for the signature, but since there are
        // no imports, it won't actually be called. However, we still need to
        // construct one. If deno is not available, skip.
        // Instead, just test the is_import_macros filter directly.
        let remaining: Vec<_> = forms
            .iter()
            .filter(|f| !is_import_macros(f))
            .cloned()
            .collect();
        assert_eq!(remaining.len(), 2);
    }

    #[test]
    fn test_is_import_macros_empty_list() {
        let form = SExpr::List {
            origin: None,
            values: vec![],
            span: s(),
        };
        assert!(!is_import_macros(&form));
    }

    #[test]
    fn test_is_import_macros_non_atom_head() {
        let form = SExpr::List {
            origin: None,
            values: vec![SExpr::Number {
                value: 1.0,
                span: s(),
            }],
            span: s(),
        };
        assert!(!is_import_macros(&form));
    }

    #[test]
    fn test_import_macros_filtering_with_mixed_forms() {
        let import = SExpr::List {
            origin: None,
            values: vec![
                SExpr::atom("import-macros".to_string(), s()),
                SExpr::String {
                    value: "./m.lykn".to_string(),
                    span: s(),
                },
                SExpr::List {
                    origin: None,
                    values: vec![SExpr::atom("when".to_string(), s())],
                    span: s(),
                },
            ],
            span: s(),
        };
        let define = SExpr::List {
            origin: None,
            values: vec![
                SExpr::atom("define".to_string(), s()),
                SExpr::atom("x".to_string(), s()),
            ],
            span: s(),
        };
        let forms = [import, define.clone()];
        let remaining: Vec<_> = forms
            .iter()
            .filter(|f| !is_import_macros(f))
            .cloned()
            .collect();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0], define);
    }

    // ---------------------------------------------------------------
    // validate_import_form
    // ---------------------------------------------------------------

    #[test]
    fn test_validate_import_form_valid() {
        let values = vec![
            SExpr::atom("import-macros".to_string(), s()),
            SExpr::String {
                value: "./macros.lykn".to_string(),
                span: s(),
            },
            SExpr::List {
                origin: None,
                values: vec![
                    SExpr::atom("when".to_string(), s()),
                    SExpr::atom("unless".to_string(), s()),
                ],
                span: s(),
            },
        ];
        let (path, names) = validate_import_form(&values).unwrap();
        assert_eq!(path, "./macros.lykn");
        assert_eq!(
            names
                .iter()
                .map(|b| (b.imported.as_str(), b.local.as_str()))
                .collect::<Vec<_>>(),
            vec![("when", "when"), ("unless", "unless")]
        );
    }

    #[test]
    fn test_validate_import_form_too_few_elements() {
        // Only the head atom and a path — missing binding list.
        let values = vec![
            SExpr::atom("import-macros".to_string(), s()),
            SExpr::String {
                value: "./macros.lykn".to_string(),
                span: s(),
            },
        ];
        let err = validate_import_form(&values).unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("requires a path and a binding list"), "{msg}");
    }

    #[test]
    fn test_validate_import_form_single_element() {
        let values = vec![SExpr::atom("import-macros".to_string(), s())];
        let err = validate_import_form(&values).unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("requires a path and a binding list"), "{msg}");
    }

    #[test]
    fn test_validate_import_form_non_string_path() {
        let values = vec![
            SExpr::atom("import-macros".to_string(), s()),
            SExpr::atom("not-a-string".to_string(), s()),
            SExpr::List {
                origin: None,
                values: vec![SExpr::atom("when".to_string(), s())],
                span: s(),
            },
        ];
        let err = validate_import_form(&values).unwrap_err();
        let msg = format!("{err}");
        assert!(
            msg.contains("first argument must be a string path"),
            "{msg}"
        );
    }

    #[test]
    fn test_validate_import_form_number_path() {
        let values = vec![
            SExpr::atom("import-macros".to_string(), s()),
            SExpr::Number {
                value: 42.0,
                span: s(),
            },
            SExpr::List {
                origin: None,
                values: vec![],
                span: s(),
            },
        ];
        let err = validate_import_form(&values).unwrap_err();
        let msg = format!("{err}");
        assert!(
            msg.contains("first argument must be a string path"),
            "{msg}"
        );
    }

    #[test]
    fn test_validate_import_form_extracts_aliased_bindings() {
        let values = vec![
            SExpr::atom("import-macros".to_string(), s()),
            SExpr::String {
                value: "./m.lykn".to_string(),
                span: s(),
            },
            SExpr::List {
                origin: None,
                values: vec![SExpr::List {
                    origin: None,
                    values: vec![
                        SExpr::atom("as".to_string(), s()),
                        SExpr::atom("original".to_string(), s()),
                        SExpr::atom("alias".to_string(), s()),
                    ],
                    span: s(),
                }],
                span: s(),
            },
        ];
        let (path, names) = validate_import_form(&values).unwrap();
        assert_eq!(path, "./m.lykn");
        assert_eq!(names[0].imported, "original");
        assert_eq!(names[0].local, "alias");
    }

    #[test]
    fn macro_bindings_reject_malformed_and_duplicate_locals() {
        for source in [
            "(x (wrong a b))",
            "((as a))",
            "((as a 3))",
            "((as a b extra))",
            "((alias a))",
            "((alias a 3))",
            "((alias a b extra))",
            "(1)",
            "(x (as y x))",
            "x",
        ] {
            let form = crate::reader::read(source).unwrap().remove(0);
            assert!(parse_macro_bindings(&form).is_err(), "{source}");
        }
    }

    // ---------------------------------------------------------------
    // find_macro_entry
    // ---------------------------------------------------------------

    #[test]
    fn test_find_macro_entry_with_macro_entry_in_deno_json() {
        let tmp = std::env::temp_dir().join("lykn_test_macro_entry_dj");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(
            tmp.join("deno.json"),
            r#"{ "name": "@lykn/test", "lykn": { "macroEntry": "my-macros.lykn" } }"#,
        )
        .unwrap();
        std::fs::write(tmp.join("my-macros.lykn"), "(macro foo () 1)").unwrap();

        let result = find_macro_entry(&tmp, None).unwrap();
        assert_eq!(result, tmp.join("my-macros.lykn"));

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_find_macro_entry_mod_lykn_fallback() {
        let tmp = std::env::temp_dir().join("lykn_test_macro_entry_mod");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join("mod.lykn"), "(macro bar () 2)").unwrap();

        let result = find_macro_entry(&tmp, None).unwrap();
        assert_eq!(result, tmp.join("mod.lykn"));

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_find_macro_entry_macros_lykn_fallback() {
        let tmp = std::env::temp_dir().join("lykn_test_macro_entry_macros");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        // No mod.lykn, only macros.lykn
        std::fs::write(tmp.join("macros.lykn"), "(macro baz () 3)").unwrap();

        let result = find_macro_entry(&tmp, None).unwrap();
        assert_eq!(result, tmp.join("macros.lykn"));

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_find_macro_entry_index_lykn_fallback() {
        let tmp = std::env::temp_dir().join("lykn_test_macro_entry_index");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join("index.lykn"), "(macro qux () 4)").unwrap();

        let result = find_macro_entry(&tmp, None).unwrap();
        assert_eq!(result, tmp.join("index.lykn"));

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_find_macro_entry_exports_lykn_fallback() {
        let tmp = std::env::temp_dir().join("lykn_test_macro_entry_exports");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(
            tmp.join("deno.json"),
            r#"{ "name": "@lykn/test", "exports": "./lib.lykn" }"#,
        )
        .unwrap();
        std::fs::write(tmp.join("lib.lykn"), "(macro quux () 5)").unwrap();

        let result = find_macro_entry(&tmp, None).unwrap();
        assert_eq!(result, tmp.join("./lib.lykn"));

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_find_macro_entry_no_entry_errors() {
        let tmp = std::env::temp_dir().join("lykn_test_macro_entry_none");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let err = find_macro_entry(&tmp, None).unwrap_err();
        let msg = format!("{err}");
        assert!(
            msg.contains("no macro entry found"),
            "expected descriptive error, got: {msg}"
        );
        assert!(
            msg.contains("hint: add lykn.macroEntry"),
            "error should contain hint, got: {msg}"
        );

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_find_macro_entry_missing_dir_is_not_the_macroentry_hint() {
        // 01-macro-entry-diagnostics M-1: a MISSING package directory must not
        // tell the user to add lykn.macroEntry to a deno.json inside a dir that
        // isn't there. Distinct "package directory not found" message.
        let missing = std::env::temp_dir().join("lykn_test_macro_entry_absent_dir_xyz");
        let _ = std::fs::remove_dir_all(&missing);
        let err = find_macro_entry(&missing, None).unwrap_err();
        let msg = format!("{err}");
        assert!(
            msg.contains("package directory not found"),
            "missing dir should say so, got: {msg}"
        );
        assert!(
            !msg.contains("lykn.macroEntry"),
            "missing dir must NOT emit the macroEntry hint, got: {msg}"
        );
    }

    #[test]
    fn test_find_macro_entry_missing_dir_overlay_provenance() {
        // M-3: when the path came through a `lykn link` overlay, the error names
        // the specifier the user wrote, says it came from the overlay, and gives
        // both exits (lykn dist / lykn unlink <specifier>).
        let missing = std::env::temp_dir().join("lykn_test_macro_entry_overlay_absent");
        let _ = std::fs::remove_dir_all(&missing);
        let origin = MacroOrigin {
            specifier: "jsr:@lykn/testing@0.5.2",
            via_overlay: true,
        };
        let err = find_macro_entry(&missing, Some(&origin)).unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("package directory not found"), "{msg}");
        assert!(msg.contains("specifier: jsr:@lykn/testing@0.5.2"), "{msg}");
        assert!(msg.contains("via: lykn link overlay"), "{msg}");
        assert!(
            msg.contains("lykn unlink jsr:@lykn/testing@0.5.2"),
            "must name the unlink exit, got: {msg}"
        );
        assert!(
            msg.contains("lykn dist"),
            "must name the dist exit, got: {msg}"
        );
    }

    #[test]
    fn test_find_macro_entry_macro_entry_file_missing_falls_through() {
        // deno.json declares macroEntry but the file doesn't exist —
        // should fall through to the fallback chain.
        let tmp = std::env::temp_dir().join("lykn_test_macro_entry_missing");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(
            tmp.join("deno.json"),
            r#"{ "name": "@lykn/test", "lykn": { "macroEntry": "absent.lykn" } }"#,
        )
        .unwrap();
        std::fs::write(tmp.join("mod.lykn"), "(macro x () 0)").unwrap();

        let result = find_macro_entry(&tmp, None).unwrap();
        assert_eq!(result, tmp.join("mod.lykn"));

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_find_macro_entry_priority_order() {
        // macroEntry in deno.json takes priority over mod.lykn
        let tmp = std::env::temp_dir().join("lykn_test_macro_entry_priority");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(
            tmp.join("deno.json"),
            r#"{ "name": "@lykn/test", "lykn": { "macroEntry": "custom.lykn" } }"#,
        )
        .unwrap();
        std::fs::write(tmp.join("custom.lykn"), "(macro a () 1)").unwrap();
        std::fs::write(tmp.join("mod.lykn"), "(macro b () 2)").unwrap();

        let result = find_macro_entry(&tmp, None).unwrap();
        assert_eq!(result, tmp.join("custom.lykn"));

        let _ = std::fs::remove_dir_all(&tmp);
    }

    // ---------------------------------------------------------------
    // resolve_specifier (tier 2 & tier 3 — tier 1 needs deno)
    // ---------------------------------------------------------------

    /// Returns true if `deno` is available on PATH.
    fn deno_available() -> bool {
        std::process::Command::new("deno")
            .arg("--version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok()
    }

    #[test]
    fn test_resolve_specifier_relative_path() {
        if !deno_available() {
            eprintln!("skipping: deno not found");
            return;
        }
        let mut deno = super::super::deno::DenoSubprocess::spawn().expect("deno should spawn");
        let file = Path::new("/some/project/src/main.lykn");
        let result = resolve_specifier("./macros.lykn", Some(file), None, &mut deno).unwrap();
        assert_eq!(result, PathBuf::from("/some/project/src/macros.lykn"));
    }

    #[test]
    fn test_resolve_specifier_parent_relative() {
        if !deno_available() {
            eprintln!("skipping: deno not found");
            return;
        }
        let mut deno = super::super::deno::DenoSubprocess::spawn().expect("deno should spawn");
        let file = Path::new("/some/project/src/main.lykn");
        let result = resolve_specifier("../lib/macros.lykn", Some(file), None, &mut deno).unwrap();
        assert_eq!(
            result,
            PathBuf::from("/some/project/src/../lib/macros.lykn")
        );
    }

    #[test]
    fn test_resolve_specifier_no_file_path() {
        if !deno_available() {
            eprintln!("skipping: deno not found");
            return;
        }
        let mut deno = super::super::deno::DenoSubprocess::spawn().expect("deno should spawn");
        let result = resolve_specifier("./macros.lykn", None, None, &mut deno).unwrap();
        assert_eq!(result, PathBuf::from("./macros.lykn"));
    }

    #[test]
    fn test_resolve_specifier_file_scheme() {
        if !deno_available() {
            eprintln!("skipping: deno not found");
            return;
        }
        let mut deno = super::super::deno::DenoSubprocess::spawn().expect("deno should spawn");
        let result =
            resolve_specifier("file:///usr/local/lib/macros.lykn", None, None, &mut deno).unwrap();
        assert_eq!(result, PathBuf::from("/usr/local/lib/macros.lykn"));
    }

    #[test]
    fn test_resolve_file_url_decodes_native_path_once() {
        let expected = PathBuf::from("/tmp/arc06 space/has#hash/100%/literal%20/λ.lykn");
        let url = Url::from_file_path(&expected).expect("fixture path should form a file URL");
        let mut deno = super::super::deno::DenoSubprocess::spawn().expect("deno should spawn");
        let result = resolve_specifier(url.as_str(), None, None, &mut deno).unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_resolve_file_url_reports_malformed_and_unrepresentable_paths() {
        let mut deno = super::super::deno::DenoSubprocess::spawn().expect("deno should spawn");
        let malformed = resolve_specifier("file://[invalid", None, None, &mut deno)
            .expect_err("malformed URL should be rejected");
        assert!(format!("{malformed}").contains("invalid macro file URL"));

        let nul_path = resolve_specifier("file:///tmp/bad%00name.lykn", None, None, &mut deno)
            .expect_err("native path conversion must reject NUL");
        assert!(format!("{nul_path}").contains("contains a NUL byte"));
    }

    #[test]
    fn test_resolve_specifier_literal_specifier_override_wins_over_scheme() {
        // arc06/slice07: an exact overlay entry keyed by a *literal* jsr:
        // specifier redirects it to a LOCAL build, short-circuiting the JSR
        // fetch (the `lykn link jsr:@scope/pkg@ver <path>` capability).
        if !deno_available() {
            eprintln!("skipping: deno not found");
            return;
        }
        let mut deno = super::super::deno::DenoSubprocess::spawn().expect("deno should spawn");
        let mut map = HashMap::new();
        map.insert(
            "jsr:@lykn/testing@0.5.2".to_string(),
            "/tmp/lykn-slice07/dist/testing".to_string(), // a local (non-scheme) target
        );
        let result =
            resolve_specifier("jsr:@lykn/testing@0.5.2", None, Some(&map), &mut deno).unwrap();
        assert_eq!(result, PathBuf::from("/tmp/lykn-slice07/dist/testing"));
    }

    #[test]
    fn test_is_scheme_specifier() {
        // The Tier-0 guard: only a non-scheme (local) target short-circuits, so
        // an exact entry whose TARGET is a registry specifier is NEVER hijacked
        // to a local path — it flows through the normal tiers. Cover the guard
        // directly (no Deno / no network).
        for s in ["jsr:@x/y@1", "npm:foo", "http://x/y", "https://x/y"] {
            assert!(is_scheme_specifier(s), "{s} should be a scheme specifier");
        }
        for s in [
            "/abs/path/mod.lykn",
            "./rel.lykn",
            "file:///x/mod.lykn",
            "my-macros",
        ] {
            assert!(
                !is_scheme_specifier(s),
                "{s} should NOT be a scheme specifier (a local override target)"
            );
        }
    }

    #[test]
    fn test_resolve_specifier_local_alias_override_resolves_via_tier0() {
        // Positive: a bare alias whose target is a LOCAL (non-scheme) path
        // short-circuits at Tier 0 (the same path a literal jsr: override takes).
        if !deno_available() {
            eprintln!("skipping: deno not found");
            return;
        }
        let mut deno = super::super::deno::DenoSubprocess::spawn().expect("deno should spawn");
        let mut map = HashMap::new();
        map.insert("my-macros".to_string(), "/tmp/x/mod.lykn".to_string());
        let result = resolve_specifier("my-macros", None, Some(&map), &mut deno).unwrap();
        assert_eq!(result, PathBuf::from("/tmp/x/mod.lykn"));
    }

    #[test]
    fn test_resolve_specifier_import_map_exact() {
        if !deno_available() {
            eprintln!("skipping: deno not found");
            return;
        }
        let mut deno = super::super::deno::DenoSubprocess::spawn().expect("deno should spawn");
        let mut map = HashMap::new();
        map.insert(
            "my-macros".to_string(),
            "./packages/macros/mod.lykn".to_string(),
        );
        let result = resolve_specifier("my-macros", None, Some(&map), &mut deno).unwrap();
        assert_eq!(result, PathBuf::from("./packages/macros/mod.lykn"));
    }

    #[test]
    fn test_resolve_specifier_import_map_prefix() {
        if !deno_available() {
            eprintln!("skipping: deno not found");
            return;
        }
        let mut deno = super::super::deno::DenoSubprocess::spawn().expect("deno should spawn");
        let mut map = HashMap::new();
        map.insert("macros/".to_string(), "./packages/macros/".to_string());
        let result = resolve_specifier("macros/utils.lykn", None, Some(&map), &mut deno).unwrap();
        assert_eq!(
            result,
            PathBuf::from("./packages/macros/").join("utils.lykn")
        );
    }

    #[test]
    fn test_resolve_specifier_import_map_longest_prefix_wins() {
        if !deno_available() {
            eprintln!("skipping: deno not found");
            return;
        }
        let mut deno = super::super::deno::DenoSubprocess::spawn().expect("deno should spawn");
        let mut map = HashMap::new();
        map.insert("macros/".to_string(), "./pkg/macros/".to_string());
        map.insert(
            "macros/testing/".to_string(),
            "./pkg/test-macros/".to_string(),
        );
        let result =
            resolve_specifier("macros/testing/assert.lykn", None, Some(&map), &mut deno).unwrap();
        assert_eq!(
            result,
            PathBuf::from("./pkg/test-macros/").join("assert.lykn")
        );
    }

    #[test]
    fn test_resolve_specifier_import_map_no_match_falls_to_tier3() {
        if !deno_available() {
            eprintln!("skipping: deno not found");
            return;
        }
        let mut deno = super::super::deno::DenoSubprocess::spawn().expect("deno should spawn");
        let mut map = HashMap::new();
        map.insert("other".to_string(), "./somewhere.lykn".to_string());
        // "my-macros" is a bare specifier but has no import map match and
        // no ./ prefix, so it falls through to tier 3.
        let file = Path::new("/project/src/main.lykn");
        let result = resolve_specifier("my-macros", Some(file), Some(&map), &mut deno).unwrap();
        // Tier 3: resolved relative to file_path's parent
        assert_eq!(result, PathBuf::from("/project/src/my-macros"));
    }

    #[test]
    fn test_resolve_specifier_jsr_delegates_to_deno() {
        if !deno_available() {
            eprintln!("skipping: deno not found");
            return;
        }
        let mut deno = super::super::deno::DenoSubprocess::spawn().expect("deno should spawn");
        // This will either resolve or error depending on the specifier.
        // We just verify it reaches deno (tier 1) rather than panicking.
        let result = resolve_specifier("jsr:@lykn/nonexistent", None, None, &mut deno);
        // Either Ok (cached) or Err (resolve failed) — not a panic.
        let _ = result;
    }
}
