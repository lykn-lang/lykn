use clap::{ArgMatches, Args, Command, FromArgMatches};
use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command as ProcessCommand;

use super::super::{CommandOutcome, NativeInvocation};

#[derive(Debug, Args)]
pub(crate) struct TestArgs {
    /// Test file/directory patterns. Default when omitted: `test/` — but with
    /// `--docs` and no patterns, only the docs are tested (no corpus).
    patterns: Vec<String>,
    /// Test lykn code blocks in Markdown/HTML docs. Repeatable — all paths
    /// run under a single Deno invocation (e.g. `--docs docs/guides/
    /// --docs README.md`).
    #[arg(long)]
    docs: Vec<String>,
    /// Markdown fence tag(s) to treat as lykn in docs mode. Repeatable.
    /// Defaults to `lykn` when omitted.
    #[arg(long)]
    fence: Vec<String>,
    /// Directory for compiled JS test output (default: target/lykn/test/).
    /// Compiled `*_test.lykn`/`.lyk` files land here (wiped per run), never
    /// in the source tree.
    #[arg(long)]
    out_dir: Option<PathBuf>,
    /// Compile .lykn files but don't run tests
    #[arg(long)]
    compile_only: bool,
    /// Extra args passed through to Deno's test runner
    #[arg(last = true)]
    deno_args: Vec<String>,
}

pub(crate) fn command() -> Command {
    TestArgs::augment_args(Command::new("test").about("Run tests via Deno"))
}

pub(crate) fn handle(
    matches: &ArgMatches,
    context: &NativeInvocation,
) -> Result<CommandOutcome, clap::Error> {
    let args = TestArgs::from_arg_matches(matches)?;
    Ok(run(&args, context))
}

const DEFAULT_TEST_OUT_DIR: &str = "target/lykn/test";

#[derive(Debug)]
struct PlannedTest {
    logical_source: PathBuf,
    source_io: PathBuf,
    logical_output: PathBuf,
    output_io: PathBuf,
}

fn run(args: &TestArgs, context: &NativeInvocation) -> CommandOutcome {
    let out_dir = args
        .out_dir
        .clone()
        .unwrap_or_else(|| PathBuf::from(DEFAULT_TEST_OUT_DIR));
    let has_explicit_patterns = !args.patterns.is_empty();

    if !args.docs.is_empty() {
        if has_explicit_patterns {
            let files = discover_lykn_test_files(&args.patterns, &context.cwd);
            if !files.is_empty() {
                let plan = match plan_tests(&files, &out_dir, &context.cwd) {
                    Ok(plan) => plan,
                    Err(message) => return fail(message),
                };
                let config = dev_config(&context.cwd);
                if let Err(outcome) = wipe_test_out_dir(&resolve(&context.cwd, &out_dir), &out_dir)
                {
                    return outcome;
                }
                let compiled = match compile_lykn_test_files(&plan, &context.cwd, &config) {
                    Ok(compiled) => compiled,
                    Err(outcome) => return outcome,
                };
                if args.compile_only {
                    eprintln!(
                        "Compiled {} .lykn test file(s) to {}.",
                        compiled.len(),
                        out_dir.display()
                    );
                } else {
                    let paths = compiled
                        .iter()
                        .map(|p| p.to_string_lossy().into_owned())
                        .collect::<Vec<_>>();
                    let outcome = run_deno_test(&config, &paths, &args.deno_args, &context.cwd);
                    if outcome.exit_code() != 0 {
                        return outcome;
                    }
                }
            }
        }
        let config = dev_config(&context.cwd);
        return crate::doctest::run_doc_tests(
            &args.docs,
            &config,
            &args.fence,
            &args.deno_args,
            &context.cwd,
        );
    }

    let default_patterns = [String::from("test/")];
    let patterns = if has_explicit_patterns {
        &args.patterns[..]
    } else {
        &default_patterns[..]
    };
    let files = discover_lykn_test_files(patterns, &context.cwd);
    if files.is_empty() {
        if args.compile_only {
            eprintln!("No .lykn test files found to compile.");
            return CommandOutcome::new(0);
        }
        let config = dev_config(&context.cwd);
        return run_deno_test(&config, patterns, &args.deno_args, &context.cwd);
    }

    let plan = match plan_tests(&files, &out_dir, &context.cwd) {
        Ok(plan) => plan,
        Err(message) => return fail(message),
    };
    let config = dev_config(&context.cwd);
    if !args.compile_only
        && let Err(message) = check_cross_compiler_freshness(&context.cwd)
    {
        return fail(format!("\nerror: {message}\n"));
    }
    if let Err(outcome) = wipe_test_out_dir(&resolve(&context.cwd, &out_dir), &out_dir) {
        return outcome;
    }
    let compiled = match compile_lykn_test_files(&plan, &context.cwd, &config) {
        Ok(compiled) => compiled,
        Err(outcome) => return outcome,
    };
    eprintln!(
        "Compiled {} .lykn test file(s) to {}.",
        compiled.len(),
        out_dir.display()
    );
    if args.compile_only {
        return CommandOutcome::new(0);
    }

    let mut paths = patterns
        .iter()
        .filter(|pattern| resolve(&context.cwd, Path::new(pattern)).is_dir())
        .cloned()
        .collect::<Vec<_>>();
    if paths.is_empty() {
        paths = compiled
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
    } else {
        paths.push(out_dir.to_string_lossy().into_owned());
    }
    run_deno_test(&config, &paths, &args.deno_args, &context.cwd)
}

fn fail(message: String) -> CommandOutcome {
    eprintln!("{message}");
    CommandOutcome::new(1)
}

fn resolve(cwd: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    }
}

fn dev_config(cwd: &Path) -> String {
    lykn_cli::config::write_effective_deno_config_from(cwd)
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_else(|| {
            lykn_cli::util::walk_up_find(cwd, |dir| {
                dir.join("project.json").exists() || dir.join("deno.json").exists()
            })
            .and_then(|dir| {
                ["project.json", "deno.json"]
                    .iter()
                    .map(|name| dir.join(name))
                    .find(|p| p.exists())
            })
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_else(|| "project.json".to_string())
        })
}

fn discover_lykn_test_files(patterns: &[String], cwd: &Path) -> Vec<PathBuf> {
    let mut results = Vec::new();
    for pattern in patterns {
        let logical = PathBuf::from(pattern);
        let io_path = resolve(cwd, &logical);
        if io_path.is_file() {
            if is_lykn_test_file(&logical) {
                results.push(logical);
            }
        } else if io_path.is_dir() {
            collect_tests(&io_path, &logical, &mut results);
        }
    }
    results.sort();
    results
}

fn collect_tests(io_dir: &Path, logical_dir: &Path, results: &mut Vec<PathBuf>) {
    for source_io in lykn_cli::util::collect_files_recursive(io_dir, lykn_cli::util::has_lykn_ext) {
        let Ok(relative) = source_io.strip_prefix(io_dir) else {
            continue;
        };
        let logical = logical_dir.join(relative);
        if is_lykn_test_file(&logical) {
            results.push(logical);
        }
    }
}

fn is_lykn_test_file(path: &Path) -> bool {
    let name = path.file_name().and_then(OsStr::to_str).unwrap_or("");
    name.ends_with("_test.lykn")
        || name.ends_with(".test.lykn")
        || name.ends_with("_test.lyk")
        || name.ends_with(".test.lyk")
        || (lykn_cli::util::has_lykn_ext(path)
            && path
                .parent()
                .is_some_and(|parent| parent.components().any(|c| c.as_os_str() == "__tests__")))
}

fn plan_tests(files: &[PathBuf], out_dir: &Path, cwd: &Path) -> Result<Vec<PlannedTest>, String> {
    fs::canonicalize(cwd).map_err(|error| {
        format!(
            "error: cannot resolve test invocation directory '{}': {error}",
            cwd.display()
        )
    })?;
    let normalized_cwd = normalize_absolute(cwd).ok_or_else(|| {
        format!(
            "error: cannot resolve test invocation directory '{}': invalid path",
            cwd.display()
        )
    })?;
    let mut plan = Vec::with_capacity(files.len());
    let mut destinations: HashMap<PathBuf, (PathBuf, PathBuf)> = HashMap::new();
    for logical_source in files {
        let source_io = resolve(cwd, logical_source);
        let canonical_source = fs::canonicalize(&source_io).map_err(|error| {
            format!(
                "error: cannot resolve test source '{}': {error}",
                logical_source.display()
            )
        })?;
        let normalized_source =
            normalize_absolute(&resolve(cwd, logical_source)).ok_or_else(|| {
                format!(
                    "error: cannot stage test source '{}': unsafe output path",
                    logical_source.display()
                )
            })?;
        let relative = staging_relative(&normalized_cwd, &normalized_source, logical_source)?;
        if relative.as_os_str().is_empty()
            || relative
                .components()
                .any(|component| !matches!(component, Component::Normal(_)))
        {
            return Err(format!(
                "error: cannot stage test source '{}': unsafe output path",
                logical_source.display()
            ));
        }
        let logical_output = out_dir.join(relative).with_extension("js");
        let output_io = resolve(cwd, &logical_output);
        if let Some((first_source, first_logical)) = destinations.get(&logical_output) {
            if first_source != &canonical_source {
                return Err(format!(
                    "error: test sources '{}' and '{}' map to the same output '{}'",
                    first_logical.display(),
                    logical_source.display(),
                    logical_output.display()
                ));
            }
        } else {
            destinations.insert(
                logical_output.clone(),
                (canonical_source.clone(), logical_source.clone()),
            );
        }
        plan.push(PlannedTest {
            logical_source: logical_source.clone(),
            source_io,
            logical_output,
            output_io,
        });
    }
    Ok(plan)
}

fn staging_relative(
    cwd: &Path,
    normalized_source: &Path,
    logical: &Path,
) -> Result<PathBuf, String> {
    let relative = if let Ok(relative) = normalized_source.strip_prefix(cwd) {
        relative.to_path_buf()
    } else {
        let external = external_root_and_path(normalized_source, logical)?;
        PathBuf::from("__external__").join(external)
    };
    if relative
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(format!(
            "error: cannot stage test source '{}': unsafe output path",
            logical.display()
        ));
    }
    Ok(relative)
}

fn normalize_absolute(path: &Path) -> Option<PathBuf> {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => normalized.push(prefix.as_os_str()),
            Component::RootDir => normalized.push(component.as_os_str()),
            Component::CurDir => {}
            Component::Normal(part) => normalized.push(part),
            Component::ParentDir => {
                if !normalized.pop() {
                    return None;
                }
            }
        }
    }
    normalized.is_absolute().then_some(normalized)
}

fn external_root_and_path(source: &Path, logical: &Path) -> Result<PathBuf, String> {
    let mut components = source.components();
    let first = components.next();
    let mut root = match first {
        Some(Component::RootDir) => PathBuf::from("root"),
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            std::path::Prefix::Disk(letter) | std::path::Prefix::VerbatimDisk(letter) => {
                PathBuf::from(format!("drive-{}", (letter as char).to_ascii_uppercase()))
            }
            std::path::Prefix::UNC(server, share)
            | std::path::Prefix::VerbatimUNC(server, share) => {
                let server = single_normal_component(server).ok_or_else(|| {
                    format!(
                        "error: cannot stage test source '{}': unsupported source root",
                        logical.display()
                    )
                })?;
                let share = single_normal_component(share).ok_or_else(|| {
                    format!(
                        "error: cannot stage test source '{}': unsupported source root",
                        logical.display()
                    )
                })?;
                let mut unc = PathBuf::from("unc");
                unc.push(server);
                unc.push(share);
                unc
            }
            _ => {
                return Err(format!(
                    "error: cannot stage test source '{}': unsupported source root",
                    logical.display()
                ));
            }
        },
        _ => {
            return Err(format!(
                "error: cannot stage test source '{}': unsupported source root",
                logical.display()
            ));
        }
    };
    for component in components {
        match component {
            Component::Normal(value) => root.push(value),
            Component::RootDir => {}
            _ => {
                return Err(format!(
                    "error: cannot stage test source '{}': unsupported source root",
                    logical.display()
                ));
            }
        }
    }
    Ok(root)
}

#[cfg(windows)]
fn single_normal_component(value: &OsStr) -> Option<&OsStr> {
    let mut components = Path::new(value).components();
    match (components.next(), components.next()) {
        (Some(Component::Normal(component)), None) => Some(component),
        _ => None,
    }
}

#[cfg(not(windows))]
fn single_normal_component(_value: &OsStr) -> Option<&OsStr> {
    None
}

fn wipe_test_out_dir(out_dir: &Path, display: &Path) -> Result<(), CommandOutcome> {
    let _ = fs::remove_dir_all(out_dir);
    fs::create_dir_all(out_dir).map_err(|error| {
        eprintln!("error creating {}: {error}", display.display());
        CommandOutcome::new(1)
    })
}

fn compile_lykn_test_files(
    plan: &[PlannedTest],
    cwd: &Path,
    config: &str,
) -> Result<Vec<PathBuf>, CommandOutcome> {
    let local_compiler = cwd.join("packages/lang/mod.js").exists();
    let compiler_import = if local_compiler {
        "lang/mod.js"
    } else {
        "jsr:@lykn/lang"
    };
    let external_compiler = if local_compiler {
        None
    } else {
        Some(
            crate::test_compiler::TestCompiler::new(&resolve(cwd, Path::new(config))).map_err(
                |error| {
                    eprintln!("cannot prepare current-host JavaScript compiler: {error}");
                    CommandOutcome::new(error.exit_code())
                },
            )?,
        )
    };
    let imports =
        lykn_cli::config::read_effective_project_config_optional_from(cwd).map(|config| {
            config
                .imports
                .into_iter()
                .collect::<std::collections::HashMap<String, String>>()
        });
    let mut compiled = Vec::new();
    for item in plan {
        if let Some(parent) = item.output_io.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                let display = item.logical_output.parent().unwrap_or(Path::new("."));
                eprintln!("error creating directory {}: {error}", display.display());
                CommandOutcome::new(1)
            })?;
        }
        if let Ok(source) = fs::read_to_string(&item.source_io)
            && let Ok(forms) = lykn_lang::reader::read(&source)
            && let Ok(expanded) =
                lykn_lang::expander::expand(forms, Some(&item.source_io), imports.as_ref())
        {
            let is_lyk = item
                .logical_source
                .extension()
                .is_some_and(|ext| ext == "lyk");
            let diags = expanded
                .iter()
                .filter_map(|form| {
                    let result = if is_lyk {
                        lykn_lang::classifier::classify_expr_kernel_only(form)
                    } else {
                        lykn_lang::classifier::classify_expr_strict(form)
                    };
                    result.err()
                })
                .collect::<Vec<_>>();
            if !diags.is_empty() {
                for diagnostic in diags {
                    eprintln!("{diagnostic}");
                }
                let mode = if is_lyk { "kernel-only" } else { "strict-mode" };
                eprintln!(
                    "error: {} failed DD-58 {mode} validation",
                    item.logical_source.display()
                );
                return Err(CommandOutcome::new(1));
            }
        }
        let is_lyk = item
            .logical_source
            .extension()
            .is_some_and(|ext| ext == "lyk");
        if let Some(compiler) = &external_compiler {
            if let Err(error) =
                compiler.compile_file(&item.source_io, &item.output_io, !is_lyk, cwd)
            {
                eprintln!("error compiling {}: {error}", item.logical_source.display());
                return Err(CommandOutcome::new(error.exit_code()));
            }
        } else {
            let output = item.output_io.to_string_lossy();
            let call = if is_lyk {
                "lykn(source, { strict: false })"
            } else {
                "lykn(source)"
            };
            let script = format!(
                "import {{ lykn }} from '{compiler_import}';\nconst source = Deno.readTextFileSync({:?});\nlet js;\ntry {{ js = {call}; }} catch (e) {{\n console.error(e && e.message ? e.message : String(e));\n Deno.exit(1);\n}}\nDeno.writeTextFileSync({:?}, js);\n",
                item.source_io.to_string_lossy(),
                output.as_ref()
            );
            let status = ProcessCommand::new("deno")
                .args(["eval", "--config", config, &script])
                .current_dir(cwd)
                .status()
                .map_err(|error| {
                    eprintln!("failed to run deno: {error}");
                    CommandOutcome::new(1)
                })?;
            if !status.success() {
                eprintln!("error compiling {}", item.logical_source.display());
                return Err(CommandOutcome::new(status.code().unwrap_or(1)));
            }
        }
        eprintln!(
            "  {} -> {}",
            item.logical_source.display(),
            item.logical_output.display()
        );
        compiled.push(item.logical_output.clone());
    }
    Ok(compiled)
}

fn run_deno_test(config: &str, paths: &[String], extra: &[String], cwd: &Path) -> CommandOutcome {
    let mut args = vec!["test", "--config", config, "--no-check", "-A"];
    args.extend(paths.iter().map(String::as_str));
    args.extend(extra.iter().map(String::as_str));
    match ProcessCommand::new("deno")
        .args(&args)
        .current_dir(cwd)
        .status()
    {
        Ok(status) => CommandOutcome::new(status.code().unwrap_or(1)),
        Err(error) => {
            eprintln!("failed to run deno: {error}");
            eprintln!("is deno installed? try: brew install deno");
            CommandOutcome::new(1)
        }
    }
}

fn check_cross_compiler_freshness(cwd: &Path) -> Result<(), String> {
    if !cwd.join("crates").is_dir() || !cwd.join("packages").is_dir() {
        return Ok(());
    }
    let bin = std::env::var("LYKN_BIN").unwrap_or_else(|_| "./bin/lykn".to_string());
    let bin_path = resolve(cwd, Path::new(&bin));
    let bin_mtime = fs::metadata(&bin_path)
        .and_then(|metadata| metadata.modified())
        .ok();
    let rust_mtime = lykn_cli::util::collect_files_recursive(&cwd.join("crates"), |p| {
        p.extension().is_some_and(|e| e == "rs")
    })
    .iter()
    .filter_map(|p| fs::metadata(p).and_then(|m| m.modified()).ok())
    .max();
    if let (Some(binary), Some(source)) = (bin_mtime, rust_mtime)
        && binary < source
    {
        return Err(format!(
            "stale compiler binary: {} is older than crates/ sources.\n  The compile-both corpus would report phantom divergences.\n  Rebuild: cargo build --release && cp target/release/lykn bin/lykn\n  (or run with LYKN_BIN=\"$(pwd)/target/release/lykn\")",
            bin
        ));
    }
    let build = cwd.join("target/lykn/build");
    if build.is_dir() {
        let build_mtime = lykn_cli::util::collect_files_recursive(&build, |_| true)
            .iter()
            .filter_map(|p| fs::metadata(p).and_then(|m| m.modified()).ok())
            .max();
        let pkg_mtime = lykn_cli::util::collect_files_recursive(&cwd.join("packages"), |p| {
            p.extension().is_some_and(|e| e == "js" || e == "lykn")
        })
        .iter()
        .filter_map(|p| fs::metadata(p).and_then(|m| m.modified()).ok())
        .max();
        if let (Some(build), Some(source)) = (build_mtime, pkg_mtime)
            && build < source
        {
            return Err("stale build dir: target/lykn/build/ is older than packages/ sources.\n  The test import map ('lang/', 'testing/') resolves there, so the corpus\n  would run against stale JS (e.g. an out-of-date compile-both normalizer).\n  Rebuild: lykn build".to_string());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_parses_repeated_fence_flags() {
        let matches = TestArgs::augment_args(Command::new("test"))
            .try_get_matches_from([
                "test", "--docs", "src", "--fence", "lisp", "--fence", "lykn",
            ])
            .unwrap();
        let args = TestArgs::from_arg_matches(&matches).unwrap();
        assert_eq!(args.docs, ["src"]);
        assert_eq!(args.fence, ["lisp", "lykn"]);
    }

    #[test]
    fn registered_test_handler_returns_after_empty_compile_only_run() {
        use clap::CommandFactory;
        let temp = tempfile::tempdir().unwrap();
        let catalogue = crate::command_host::CommandCatalogue::from_runtime(crate::Cli::command());
        let registration = catalogue.native_registration("test").unwrap();
        let matches = catalogue
            .runtime_command()
            .try_get_matches_from(["lykn", "test", "--compile-only"])
            .unwrap();
        let (_, test_matches) = matches.subcommand().unwrap();
        let outcome = catalogue
            .execute(crate::command_host::CommandInvocation::Native {
                registration,
                matches: test_matches,
                context: NativeInvocation {
                    cwd: temp.path().to_path_buf(),
                },
            })
            .unwrap();
        assert_eq!(outcome.exit_code(), 0);

        let collision_dir = temp.path().join("test");
        std::fs::create_dir_all(&collision_dir).unwrap();
        let first = collision_dir.join("same_test.lykn");
        let second = collision_dir.join("same_test.lyk");
        std::fs::write(&first, "").unwrap();
        std::fs::write(&second, "").unwrap();
        let out_dir = temp.path().join("out");
        let matches = catalogue
            .runtime_command()
            .try_get_matches_from([
                "lykn",
                "test",
                "--compile-only",
                "--out-dir",
                out_dir.to_str().unwrap(),
                first.to_str().unwrap(),
                second.to_str().unwrap(),
            ])
            .unwrap();
        let (_, test_matches) = matches.subcommand().unwrap();
        let outcome = catalogue
            .execute(crate::command_host::CommandInvocation::Native {
                registration,
                matches: test_matches,
                context: NativeInvocation {
                    cwd: temp.path().to_path_buf(),
                },
            })
            .unwrap();
        assert_eq!(outcome.exit_code(), 1);
    }

    #[test]
    fn existing_test_names_and_nested_classification_are_preserved() {
        for path in [
            "foo_test.lykn",
            "foo.test.lykn",
            "foo_test.lyk",
            "foo.test.lyk",
            "__tests__/anything.lykn",
            "__tests__/anything.lyk",
        ] {
            assert!(is_lykn_test_file(Path::new(path)), "{path}");
        }
        assert!(!is_lykn_test_file(Path::new("foo.lykn")));
        assert!(!is_lykn_test_file(Path::new("foo.js")));
        assert!(!is_lykn_test_file(Path::new("__tests__/anything.js")));
    }

    #[test]
    fn staging_keeps_nested_sources_and_rejects_distinct_stem_collision() {
        let temp = tempfile::tempdir().unwrap();
        let one = temp.path().join("test/a/foo_test.lykn");
        let two = temp.path().join("test/a/foo_test.lyk");
        let dot_prefix = temp.path().join("test/bar.lykn");
        fs::create_dir_all(one.parent().unwrap()).unwrap();
        fs::create_dir_all(two.parent().unwrap()).unwrap();
        fs::create_dir_all(dot_prefix.parent().unwrap()).unwrap();
        fs::write(&one, "").unwrap();
        fs::write(&two, "").unwrap();
        fs::write(&dot_prefix, "").unwrap();
        let plan = plan_tests(
            &[PathBuf::from("test/a/foo_test.lykn")],
            Path::new("out"),
            temp.path(),
        )
        .unwrap();
        assert_eq!(
            plan[0].logical_output,
            PathBuf::from("out/test/a/foo_test.js")
        );
        let lyk_plan = plan_tests(
            &[PathBuf::from("test/a/foo_test.lyk")],
            Path::new("out"),
            temp.path(),
        )
        .unwrap();
        assert_eq!(
            lyk_plan[0].logical_output,
            PathBuf::from("out/test/a/foo_test.js")
        );
        let dot_plan = plan_tests(
            &[PathBuf::from("./test/bar.lykn")],
            Path::new("out"),
            temp.path(),
        )
        .unwrap();
        assert_eq!(dot_plan[0].logical_output, PathBuf::from("out/test/bar.js"));
        let error = plan_tests(
            &[
                PathBuf::from("test/a/foo_test.lykn"),
                PathBuf::from("test/a/foo_test.lyk"),
            ],
            Path::new("out"),
            temp.path(),
        )
        .unwrap_err();
        assert!(error.contains("map to the same output"));
    }
}
