use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::{self, Command};

mod command_host;
mod compile;
mod doctest;
mod interface_sources;
mod lint;
mod plugins;
mod resolved_modules;
mod return_annotations;
mod test_compiler;
mod validation;

use command_host::{CommandCatalogue, CommandInvocation, CommandOrigin, NativeInvocation};
use lykn_cli::config;
use lykn_cli::dist;

#[derive(Parser)]
#[command(name = "lykn", version, about = "lykn language toolchain")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum AdtProducerProfile {
    FrozenOuterV2,
}

#[derive(Clone, Debug)]
struct AdtProducerSelection {
    profile: Option<AdtProducerProfile>,
    owner: Option<String>,
    output_dir: Option<PathBuf>,
    interfaces: Option<PathBuf>,
}

/// Options stop at FILE: even recognized flags after it belong to the program.
#[derive(Args)]
#[command(override_usage = "lykn run [OPTIONS] <FILE> [ARGS]...")]
struct RunArgs {
    /// File to run, followed by script arguments (optional -- separator)
    #[arg(required = true, num_args = 1.., trailing_var_arg = true, value_name = "FILE")]
    program: Vec<OsString>,
    #[command(flatten)]
    runtime: RunRuntime,
}

#[derive(Args)]
pub(crate) struct RunRuntime {
    /// Allow read access; optionally scope with =LIST (repeatable)
    #[arg(long, num_args = 0..=1, require_equals = true, value_name = "LIST")]
    pub(crate) allow_read: Option<Vec<String>>,
    /// Allow write access; optionally scope with =LIST (repeatable)
    #[arg(long, num_args = 0..=1, require_equals = true, value_name = "LIST")]
    pub(crate) allow_write: Option<Vec<String>>,
    /// Allow net access; optionally scope with =LIST (repeatable)
    #[arg(long, num_args = 0..=1, require_equals = true, value_name = "LIST")]
    pub(crate) allow_net: Option<Vec<String>>,
    /// Allow env access; optionally scope with =LIST (repeatable)
    #[arg(long, num_args = 0..=1, require_equals = true, value_name = "LIST")]
    pub(crate) allow_env: Option<Vec<String>>,
    /// Allow run access; optionally scope with =LIST (repeatable)
    #[arg(long, num_args = 0..=1, require_equals = true, value_name = "LIST")]
    pub(crate) allow_run: Option<Vec<String>>,
    /// Allow sys access; optionally scope with =LIST (repeatable)
    #[arg(long, num_args = 0..=1, require_equals = true, value_name = "LIST")]
    pub(crate) allow_sys: Option<Vec<String>>,
    /// Allow ffi access; optionally scope with =LIST (repeatable)
    #[arg(long, num_args = 0..=1, require_equals = true, value_name = "LIST")]
    pub(crate) allow_ffi: Option<Vec<String>>,
    /// Allow import access; optionally scope with =LIST (repeatable)
    #[arg(long, num_args = 0..=1, require_equals = true, value_name = "LIST")]
    pub(crate) allow_import: Option<Vec<String>>,
    /// Deny read access; optionally scope with =LIST (repeatable)
    #[arg(long, num_args = 0..=1, require_equals = true, value_name = "LIST")]
    pub(crate) deny_read: Option<Vec<String>>,
    /// Deny write access; optionally scope with =LIST (repeatable)
    #[arg(long, num_args = 0..=1, require_equals = true, value_name = "LIST")]
    pub(crate) deny_write: Option<Vec<String>>,
    /// Deny net access; optionally scope with =LIST (repeatable)
    #[arg(long, num_args = 0..=1, require_equals = true, value_name = "LIST")]
    pub(crate) deny_net: Option<Vec<String>>,
    /// Deny env access; optionally scope with =LIST (repeatable)
    #[arg(long, num_args = 0..=1, require_equals = true, value_name = "LIST")]
    pub(crate) deny_env: Option<Vec<String>>,
    /// Deny run access; optionally scope with =LIST (repeatable)
    #[arg(long, num_args = 0..=1, require_equals = true, value_name = "LIST")]
    pub(crate) deny_run: Option<Vec<String>>,
    /// Deny sys access; optionally scope with =LIST (repeatable)
    #[arg(long, num_args = 0..=1, require_equals = true, value_name = "LIST")]
    pub(crate) deny_sys: Option<Vec<String>>,
    /// Deny ffi access; optionally scope with =LIST (repeatable)
    #[arg(long, num_args = 0..=1, require_equals = true, value_name = "LIST")]
    pub(crate) deny_ffi: Option<Vec<String>>,
    /// Deny import access; optionally scope with =LIST (repeatable)
    #[arg(long, num_args = 0..=1, require_equals = true, value_name = "LIST")]
    pub(crate) deny_import: Option<Vec<String>>,
    /// Explicitly grant all Deno permissions
    #[arg(short = 'A', long)]
    pub(crate) allow_all: bool,
    /// Fail instead of prompting for missing permissions
    #[arg(long)]
    pub(crate) no_prompt: bool,
    /// Require remote dependencies to be cached
    #[arg(long)]
    pub(crate) cached_only: bool,
    /// Fail if the lockfile is out of date
    #[arg(long, num_args = 0..=1, require_equals = true, default_missing_value = "true")]
    pub(crate) frozen: Option<bool>,
}

impl RunRuntime {
    pub(crate) fn deno_args(&self) -> Vec<OsString> {
        let mut args = Vec::new();
        // Match Deno's repeated-scope semantics: scopes accumulate. A bare flag
        // grants/denies the whole category only when no scopes were supplied.
        // Keep explicit empty values as = so Deno rejects them, never widens them.
        for (name, scopes) in [
            ("--allow-read", &self.allow_read),
            ("--allow-write", &self.allow_write),
            ("--allow-net", &self.allow_net),
            ("--allow-env", &self.allow_env),
            ("--allow-run", &self.allow_run),
            ("--allow-sys", &self.allow_sys),
            ("--allow-ffi", &self.allow_ffi),
            ("--allow-import", &self.allow_import),
            ("--deny-read", &self.deny_read),
            ("--deny-write", &self.deny_write),
            ("--deny-net", &self.deny_net),
            ("--deny-env", &self.deny_env),
            ("--deny-run", &self.deny_run),
            ("--deny-sys", &self.deny_sys),
            ("--deny-ffi", &self.deny_ffi),
            ("--deny-import", &self.deny_import),
        ] {
            if let Some(scopes) = scopes {
                if scopes.is_empty() {
                    args.push(OsString::from(name));
                } else {
                    args.extend(
                        scopes
                            .iter()
                            .map(|scope| OsString::from(format!("{name}={scope}"))),
                    );
                }
            }
        }
        for (name, enabled) in [
            ("--allow-all", self.allow_all),
            ("--no-prompt", self.no_prompt),
            ("--cached-only", self.cached_only),
        ] {
            if enabled {
                args.push(OsString::from(name));
            }
        }
        if let Some(frozen) = self.frozen {
            args.push(OsString::from(format!("--frozen={frozen}")));
        }
        args
    }
}

#[derive(Subcommand)]
enum Commands {
    /// Check .lykn source semantics
    Check {
        /// Files to check
        files: Vec<PathBuf>,
        /// Check one source against an explicit v1 graph and its local JS dependencies
        #[arg(long, value_name = "PATH", conflicts_with_all = ["adt_producer_profile", "adt_producer_owner"])]
        type_interfaces: Option<PathBuf>,
        /// Check against rebuilt local producer modules from a manifest
        #[arg(long, value_name = "PATH", conflicts_with_all = ["type_interfaces", "adt_producer_profile", "adt_producer_owner"])]
        resolved_modules: Option<PathBuf>,
        /// Opt into an experimental ADT producer profile
        #[arg(long, value_enum)]
        adt_producer_profile: Option<AdtProducerProfile>,
        /// Exact direct local type owner selected by the producer profile
        #[arg(long)]
        adt_producer_owner: Option<String>,
    },
    /// Compile .lykn to JavaScript
    Compile {
        /// Input .lykn file
        file: PathBuf,
        /// Suggest proven :returns annotations on stderr. Leave source and output unchanged.
        #[arg(long, conflicts_with_all = ["type_interfaces", "resolved_modules", "producer_modules", "adt_producer_profile", "no_strict"])]
        add_missing_returns: bool,
        /// Resolve imported ADTs against a v1 graph and matching local JS dependencies
        #[arg(long, value_name = "PATH", conflicts_with_all = ["adt_producer_profile", "adt_producer_owner", "adt_producer_out_dir", "no_strict", "source_context_path"])]
        type_interfaces: Option<PathBuf>,
        /// Compile against rebuilt local producer modules from a manifest
        #[arg(long, value_name = "PATH", conflicts_with_all = ["type_interfaces", "producer_modules", "adt_producer_profile", "adt_producer_owner", "adt_producer_out_dir", "no_strict", "source_context_path", "kernel_json"])]
        resolved_modules: Option<PathBuf>,
        /// Stage one producer and its declaration using a local manifest
        #[arg(long, value_name = "PATH", conflicts_with_all = ["type_interfaces", "adt_producer_profile", "adt_producer_owner", "adt_producer_out_dir", "no_strict", "source_context_path", "kernel_json", "strip_assertions"])]
        producer_modules: Option<PathBuf>,
        /// Output file (default: stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Strip type checks and contracts
        #[arg(long)]
        strip_assertions: bool,
        /// Output kernel JSON instead of JS
        #[arg(long)]
        kernel_json: bool,
        /// Resolve relative imports as if the source lives at this path
        /// instead of its actual location. Used by cross-compiler testing
        /// (compileBoth) where source is in a temp file but should resolve
        /// imports relative to the project root.
        #[arg(long, value_name = "PATH")]
        source_context_path: Option<PathBuf>,
        /// Disable DD-58 strict-mode enforcement (lax: accept bare kernel
        /// forms). For the cross-compiler coherence harness (compileBoth),
        /// which must compile raw kernel forms to compare Rust vs JS codegen
        /// — the JS compiler has no strict concept. Not for authoring
        /// surface `.lykn`; the sanctioned per-form escape is `(kernel:… )`.
        #[arg(long)]
        no_strict: bool,
        /// Opt into an experimental ADT producer profile
        #[arg(long, value_enum)]
        adt_producer_profile: Option<AdtProducerProfile>,
        /// Exact direct local type owner selected by the producer profile
        #[arg(long)]
        adt_producer_owner: Option<String>,
        /// Write an isolated package for the explicitly exported selected owner
        #[arg(long, value_name = "PATH")]
        adt_producer_out_dir: Option<PathBuf>,
    },
    /// Run a .lykn or .js file
    Run(Box<RunArgs>),
    /// Build all workspace packages to target/lykn/build/
    Build {
        /// Build ordinary and compile-only module bundles in dist/
        #[arg(long)]
        browser: bool,
        /// Build the npm package [deprecated: use lykn dist]
        #[arg(long)]
        npm: bool,
        /// Stage all workspace packages for publishing [deprecated: use lykn dist]
        #[arg(long)]
        dist: bool,
    },
    /// Stage all workspace packages into target/lykn/dist/ for publishing
    Dist,
    /// Add an exact-pinned registry dependency to the root project.json
    Add {
        /// The dependency specifier: jsr:@scope/pkg[@version] or npm:pkg[@version]
        specifier: String,
    },
    /// Point a dependency at a local build for development (git-ignored overlay)
    Link {
        /// The dependency to override: a package name (resolved under the
        /// checkout's target/lykn/build/) OR a literal registry specifier
        /// `jsr:@scope/pkg@ver` / `npm:pkg` for a MACRO MODULE, resolved under
        /// target/lykn/dist/ where its `.lykn` source is staged. (A *runtime*
        /// import of a linked specifier is not yet redirected — it errors rather
        /// than silently using the published package; full runtime override is
        /// a 0.7.0 item.)
        package: String,
        /// The local project checkout to resolve the build against
        path: PathBuf,
    },
    /// Remove a local override, restoring the committed registry pin
    Unlink {
        /// The package name or registry specifier to unlink
        package: String,
    },
    /// Publish package(s)
    Publish {
        /// Publish to JSR (JavaScript Registry)
        #[arg(long)]
        jsr: bool,
        /// Build and publish to npm
        #[arg(long)]
        npm: bool,
        /// Dry run (don't actually publish)
        #[arg(long)]
        dry_run: bool,
        /// Skip the build step (assume target/lykn/dist/ is already staged)
        #[arg(long)]
        no_build: bool,
        /// Proceed even if the working tree has uncommitted changes
        #[arg(long)]
        allow_dirty: bool,
    },
    /// Inspect registered plugin commands
    Plugin {
        #[command(subcommand)]
        command: PluginCommands,
    },
    #[command(external_subcommand)]
    External(Vec<OsString>),
}

#[derive(Subcommand)]
enum PluginCommands {
    /// Add a local or exact-pin JSR package plugin
    #[command(
        long_about = "Add either a statically admitted local Lykn plugin or one exact JSR package pin to this consumer. Local providers are never built, imported, evaluated, or executed by add; build one separately with `lykn build` before invoking it. JSR providers are installed from the exact version's verified registry files and descriptor.\n\nUse --dependency to select a root project.json imports key and --offline only with that selected alias's committed package lock and verified cache. --dry-run may read bounded public metadata but writes no persistent consumer cache, package lock, or manifest. Existing manual registrations remain available. The consumer manifest editor accepts exact i64/u64 JSON integers; decimal, exponent, negative-zero, and out-of-range values anywhere in project.json are refused unchanged."
    )]
    Add {
        /// Provider project path, or one exact jsr: package pin
        source: PathBuf,
        /// Exact scoped package identity when a local provider is ambiguous
        #[arg(long)]
        package: Option<String>,
        /// Exact public export key when the package advertises multiple entries
        #[arg(long)]
        entrypoint: Option<String>,
        /// Provider-advertised installation command to select
        #[arg(long)]
        command: Option<String>,
        /// Command name to register (defaults to the selected declaration or package basename)
        #[arg(long = "as")]
        name: Option<String>,
        /// Explicitly acknowledge one exact requested capability (repeatable)
        #[arg(long = "grant", require_equals = true, num_args = 1, action = clap::ArgAction::Append)]
        grants: Vec<String>,
        /// Show the planned manifest change without writing
        #[arg(long)]
        dry_run: bool,
        /// Add one explicitly scoped runtime permission (repeatable, use =VALUE)
        #[arg(long = "runtime-arg", require_equals = true, num_args = 1, action = clap::ArgAction::Append)]
        runtime_args: Vec<String>,
        /// Consumer project imports key for a registry package dependency
        #[arg(long)]
        dependency: Option<String>,
        /// Prepare only from the selected dependency's committed lock and cache
        #[arg(long)]
        offline: bool,
    },
    /// Create a bundled source-only Lykn plugin project
    Create {
        /// New project name (lowercase kebab-case)
        #[arg(value_parser = plugins::scaffold::parse_name)]
        name: String,
        /// Existing parent directory (default: current directory)
        #[arg(long)]
        path: Option<PathBuf>,
    },
    /// List registered plugin commands
    List,
    /// Prepare registered package plugin commands
    Prepare {
        /// Package commands to prepare (default: all package commands)
        names: Vec<String>,
        /// Require existing exact locks and integrity pins
        #[arg(long)]
        frozen: bool,
        /// Require existing locks and cached package bytes; never use the network
        #[arg(long)]
        offline: bool,
    },
    /// Select a matching local source provider for a package command
    Link {
        /// Exact registered package command name
        name: String,
        /// Existing provider project, relative to the original caller directory
        project: PathBuf,
        /// Replace the committed runtime arguments (repeatable, use =VALUE)
        #[arg(long = "runtime-arg", require_equals = true, num_args = 1, action = clap::ArgAction::Append)]
        runtime_args: Vec<String>,
    },
    /// Remove a local source override and restore the committed package command
    Unlink {
        /// Exact registered command name, including a structurally valid orphan
        name: String,
    },
}

fn main() {
    let argv: Vec<OsString> = std::env::args_os().collect();
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut catalogue = CommandCatalogue::from_runtime(Cli::command());
    let discovery = plugins::discover(&cwd, catalogue.protected_names());
    catalogue.include_project_metadata(&discovery);

    if is_root_help(&argv) {
        print!("{}", catalogue.root_help());
        discovery.print_diagnostics();
        return;
    }

    let matches = match catalogue.runtime_command().try_get_matches_from(&argv) {
        Ok(matches) => matches,
        Err(error) => error.exit(),
    };
    if let Some((name, submatches)) = matches.subcommand()
        && !submatches.try_contains_id("").unwrap_or(false)
        && let Some(registration) = catalogue.native_registration(name)
    {
        let outcome = catalogue
            .execute(CommandInvocation::Native {
                registration,
                matches: submatches,
                context: NativeInvocation { cwd: cwd.clone() },
            })
            .unwrap_or_else(|error| error.exit());
        process::exit(outcome.exit_code());
    }
    let cli = Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit());
    dispatch(cli, &discovery, &argv, &cwd, &catalogue);
}

fn dispatch(
    cli: Cli,
    discovery: &plugins::Discovery,
    argv: &[OsString],
    cwd: &Path,
    catalogue: &CommandCatalogue,
) -> ! {
    match cli.command {
        Commands::Check {
            files,
            type_interfaces,
            resolved_modules,
            adt_producer_profile,
            adt_producer_owner,
        } => {
            if let Some(manifest) = resolved_modules {
                process::exit(resolved_modules::finish(resolved_modules::check(
                    &manifest, &files,
                )));
            }
            cmd_check(
                &files,
                AdtProducerSelection {
                    profile: adt_producer_profile,
                    owner: adt_producer_owner,
                    output_dir: None,
                    interfaces: type_interfaces,
                },
            )
        }
        Commands::Compile {
            file,
            add_missing_returns,
            type_interfaces,
            resolved_modules,
            producer_modules,
            output,
            strip_assertions,
            kernel_json,
            source_context_path,
            no_strict,
            adt_producer_profile,
            adt_producer_owner,
            adt_producer_out_dir,
        } => {
            if let Some(manifest) = producer_modules {
                process::exit(resolved_modules::finish(resolved_modules::stage_selected(
                    &manifest,
                    &file,
                    output.as_deref(),
                )));
            }
            if let Some(manifest) = resolved_modules {
                process::exit(resolved_modules::finish(
                    resolved_modules::compile_consumer(
                        &manifest,
                        &file,
                        output.as_deref(),
                        strip_assertions,
                    ),
                ));
            }
            cmd_compile(
                &file,
                CompileOutput {
                    output: output.as_deref(),
                    strip_assertions,
                    kernel_json,
                    add_missing_returns,
                },
                source_context_path.as_deref(),
                no_strict,
                AdtProducerSelection {
                    profile: adt_producer_profile,
                    owner: adt_producer_owner,
                    output_dir: adt_producer_out_dir,
                    interfaces: type_interfaces,
                },
            )
        }
        Commands::Run(run) => cmd_run(&run),
        Commands::Build { browser, npm, dist } => cmd_build(browser, npm, dist),
        Commands::Dist => cmd_dist(),
        Commands::Add { specifier } => cmd_add(&specifier),
        Commands::Link { package, path } => cmd_link(&package, &path),
        Commands::Unlink { package } => cmd_unlink(&package),
        Commands::Publish {
            jsr,
            npm,
            dry_run,
            no_build,
            allow_dirty,
        } => cmd_publish(jsr, npm, dry_run, no_build, allow_dirty),
        Commands::Plugin {
            command:
                PluginCommands::Add {
                    source,
                    package,
                    entrypoint,
                    command,
                    name,
                    dry_run,
                    runtime_args,
                    grants,
                    dependency,
                    offline,
                },
        } => process::exit(plugins::onboarding::add(
            discovery,
            cwd,
            catalogue.protected_names(),
            plugins::onboarding::AddOptions {
                source: &source,
                package_selector: package.as_deref(),
                entrypoint_selector: entrypoint.as_deref(),
                command_selector: command.as_deref(),
                name_selector: name.as_deref(),
                dry_run,
                explicit_runtime_args: &runtime_args,
                grants: &grants,
                dependency_selector: dependency.as_deref(),
                offline,
            },
        )),
        Commands::Plugin {
            command: PluginCommands::Create { name, path },
        } => {
            let context_root = discovery.root.as_deref().unwrap_or(cwd);
            let executable = match std::env::current_exe() {
                Ok(path) => path,
                Err(error) => {
                    eprintln!("error: cannot identify the running lykn executable: {error}");
                    process::exit(1);
                }
            };
            match plugins::scaffold::create(&name, path.as_deref(), cwd, context_root, &executable)
            {
                Ok(status) => match status.code() {
                    Some(code) => process::exit(code),
                    None => {
                        eprintln!(
                            "error: plugin command plugin terminated without a numeric exit status"
                        );
                        process::exit(1);
                    }
                },
                Err(error) => {
                    let code = error.exit_code();
                    eprintln!("error: {error}");
                    process::exit(code);
                }
            }
        }
        Commands::Plugin {
            command: PluginCommands::List,
        } => process::exit(discovery.list()),
        Commands::Plugin {
            command:
                PluginCommands::Prepare {
                    names,
                    frozen,
                    offline,
                },
        } => process::exit(discovery.prepare(&names, frozen, offline)),
        Commands::Plugin {
            command:
                PluginCommands::Link {
                    name,
                    project,
                    runtime_args,
                },
        } => process::exit(discovery.link(&name, &project, cwd, &runtime_args)),
        Commands::Plugin {
            command: PluginCommands::Unlink { name },
        } => process::exit(discovery.unlink(&name)),
        Commands::External(values) => {
            let mut values = values.into_iter();
            let Some(name) = values.next() else {
                process::exit(2);
            };
            let Some(name) = name.to_str() else {
                eprintln!("error: plugin command name is not valid UTF-8");
                process::exit(2);
            };
            if catalogue
                .entry(name)
                .is_some_and(|entry| entry.origin != CommandOrigin::Project)
            {
                dispatch(
                    parse_core_only(argv, catalogue),
                    discovery,
                    argv,
                    cwd,
                    catalogue,
                );
            }
            if discovery.is_disabled(name) {
                let diagnostics = discovery.diagnostics_for(name);
                for diagnostic in diagnostics {
                    eprintln!("error: {diagnostic}");
                }
                process::exit(2);
            }
            if !catalogue
                .entry(name)
                .is_some_and(|entry| entry.origin == CommandOrigin::Project)
            {
                dispatch(
                    parse_core_only(argv, catalogue),
                    discovery,
                    argv,
                    cwd,
                    catalogue,
                );
            }
            let Some(plugin) = discovery.get(name) else {
                dispatch(
                    parse_core_only(argv, catalogue),
                    discovery,
                    argv,
                    cwd,
                    catalogue,
                );
            };
            let Some(root) = discovery.root.as_deref() else {
                dispatch(
                    parse_core_only(argv, catalogue),
                    discovery,
                    argv,
                    cwd,
                    catalogue,
                );
            };
            let executable = match std::env::current_exe() {
                Ok(path) => path,
                Err(error) => {
                    eprintln!("error: cannot identify the running lykn executable: {error}");
                    process::exit(1);
                }
            };
            let tail: Vec<OsString> = values.collect();
            let outcome = catalogue
                .execute(CommandInvocation::Project {
                    name,
                    plugin,
                    root,
                    invocation_cwd: cwd,
                    executable: &executable,
                    tail: &tail,
                })
                .unwrap_or_else(|error| error.exit());
            process::exit(outcome.exit_code());
        }
    }
    process::exit(0)
}

fn is_root_help(argv: &[OsString]) -> bool {
    argv.len() == 2 && matches!(argv[1].to_str(), Some("--help" | "-h" | "help"))
}

fn parse_core_only(argv: &[OsString], catalogue: &CommandCatalogue) -> Cli {
    let command = catalogue.builtins_only_command();
    match command.try_get_matches_from(argv) {
        Ok(matches) => Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit()),
        Err(error) => error.exit(),
    }
}

fn cmd_check(files: &[PathBuf], mut selection: AdtProducerSelection) {
    let interfaces = selection.interfaces.take();
    if interfaces.is_some() && files.len() != 1 {
        eprintln!("error: --type-interfaces requires exactly one source file");
        process::exit(1);
    }
    let selected_owner = match resolve_adt_producer_owner(selection) {
        Ok(owner) => owner,
        Err(message) => {
            eprintln!("error: {message}");
            process::exit(1);
        }
    };
    if files.is_empty() {
        eprintln!("Usage: lykn check <file.lykn>");
        process::exit(1);
    }
    if selected_owner.is_some() && files.len() != 1 {
        eprintln!("error: frozen-outer-v2 check requires exactly one source file");
        process::exit(1);
    }

    for path in files {
        let source = match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("error reading {}: {e}", path.display());
                process::exit(1);
            }
        };

        match lykn_cli::reader::read(&source) {
            Ok(exprs) => {
                // DD-58 strict validation for `.lykn` surface files (`.lyk`
                // exempt): reject bare kernel-only declaration forms.
                let checked = if let Some(graph) = &interfaces {
                    interface_sources::analyze(graph, path, None, &source).map(|_| ())
                } else if let Some(owner) = &selected_owner {
                    compile::check_strict_with_frozen_outer(&source, path, owner)
                } else {
                    compile::check_strict(&source, path)
                };
                if let Err(e) = checked {
                    eprintln!("{}: error: {e}", path.display());
                    process::exit(1);
                }
                if exprs.is_empty() && !source.trim().is_empty() {
                    eprintln!(
                        "{}: warning: source is non-empty but parsed to zero expressions",
                        path.display()
                    );
                } else {
                    eprintln!(
                        "{}: ok ({} top-level expressions)",
                        path.display(),
                        exprs.len()
                    );
                }
            }
            Err(e) => {
                eprintln!("{}: error: {e}", path.display());
                process::exit(1);
            }
        }
    }
}

fn resolve_adt_producer_owner(selection: AdtProducerSelection) -> Result<Option<String>, String> {
    match (selection.profile, selection.owner) {
        (None, None) => Ok(None),
        (Some(AdtProducerProfile::FrozenOuterV2), Some(owner)) if !owner.trim().is_empty() => {
            Ok(Some(owner))
        }
        (Some(AdtProducerProfile::FrozenOuterV2), Some(_)) => {
            Err("frozen-outer-v2 requires a non-empty --adt-producer-owner".to_owned())
        }
        (Some(AdtProducerProfile::FrozenOuterV2), None) => {
            Err("--adt-producer-profile requires --adt-producer-owner".to_owned())
        }
        (None, Some(_)) => Err("--adt-producer-owner requires --adt-producer-profile".to_owned()),
    }
}

struct CompileOutput<'a> {
    output: Option<&'a Path>,
    strip_assertions: bool,
    kernel_json: bool,
    add_missing_returns: bool,
}

fn cmd_compile(
    file: &std::path::Path,
    options: CompileOutput<'_>,
    source_context_path: Option<&std::path::Path>,
    no_strict: bool,
    mut selection: AdtProducerSelection,
) {
    let CompileOutput {
        output,
        strip_assertions,
        kernel_json,
        add_missing_returns,
    } = options;
    let interfaces = selection.interfaces.take();
    // Synthetic-path routing for --source-context-path.
    //
    // The expander resolves relative imports via file_path.parent()
    // (see pass0.rs resolve_specifier, Tier 3). When source lives in a
    // temp file (e.g., compileBoth writes to $TMPDIR), its parent is the
    // wrong directory for relative import resolution.
    //
    // When --source-context-path is set, we construct a synthetic path
    // whose parent() is the context directory. The basename
    // (__compileBoth__.lykn) is irrelevant — only the parent matters
    // because pass0's file_path.parent().unwrap_or(Path::new(".")) is
    // what determines the resolution base.
    //
    // When source_context_path is None, the actual file's path is used
    // unchanged — default behaviour preserved.
    let resolve_path: std::path::PathBuf = match source_context_path {
        Some(ctx) => ctx.join("__compileBoth__.lykn"),
        None => file.to_path_buf(),
    };

    let output_dir = selection.output_dir.clone();
    let selected_owner = match resolve_adt_producer_owner(selection) {
        Ok(owner) => owner,
        Err(message) => {
            eprintln!("error: {message}");
            process::exit(1);
        }
    };
    if output_dir.is_some() && selected_owner.is_none() {
        eprintln!(
            "error: --adt-producer-out-dir requires --adt-producer-profile and --adt-producer-owner"
        );
        process::exit(1);
    }
    if let Some(owner_name) = selected_owner.as_deref() {
        if output.is_some() || kernel_json || no_strict {
            eprintln!(
                "error: frozen-outer-v2 compile requires strict JavaScript output; -o, --kernel-json, and --no-strict are unsupported"
            );
            process::exit(1);
        }
        let source = match std::fs::read_to_string(file) {
            Ok(source) => source,
            Err(error) => {
                eprintln!("error reading {}: {error}", file.display());
                process::exit(1);
            }
        };
        if let Some(output_dir) = output_dir {
            match compile::compile_source_with_exported_frozen_outer(
                &source,
                &resolve_path,
                strip_assertions,
                owner_name,
            ) {
                Ok((javascript, declarations)) => {
                    if let Err(error) =
                        compile::write_frozen_outer_package(&output_dir, &javascript, &declarations)
                    {
                        eprintln!("{error}");
                        process::exit(1);
                    }
                    eprintln!("wrote frozen-outer-v2 package to {}", output_dir.display());
                }
                Err(error) => {
                    eprintln!("{error}");
                    process::exit(1);
                }
            }
        } else {
            match compile::compile_source_with_frozen_outer(
                &source,
                &resolve_path,
                strip_assertions,
                owner_name,
            ) {
                Ok(javascript) => {
                    if std::io::stdout().is_terminal() {
                        eprintln!("note: frozen-outer-v2 compiled output is going to stdout");
                    }
                    print!("{javascript}");
                }
                Err(error) => {
                    eprintln!("{error}");
                    process::exit(1);
                }
            }
        }
        process::exit(0);
    }

    let source = std::fs::read_to_string(file).unwrap_or_else(|e| {
        eprintln!("error reading {}: {e}", file.display());
        process::exit(1);
    });
    if let Some(out_path) = output {
        let compiled = if let Some(graph) = &interfaces {
            interface_sources::analyze(graph, file, Some(out_path), &source).and_then(|unit| {
                compile::emit_with_dts(&unit, Some(file), strip_assertions, kernel_json)
            })
        } else {
            compile::compile_source_with_dts(
                &source,
                Some(&resolve_path),
                strip_assertions,
                kernel_json,
            )
        };
        match compiled {
            Ok((js, dts_opt, dts_warnings)) => {
                for w in &dts_warnings {
                    eprintln!("{w}");
                }
                if let Err(e) = std::fs::write(out_path, &js) {
                    eprintln!("error writing {}: {e}", out_path.display());
                    process::exit(1);
                }
                if let Some(dts) = dts_opt {
                    let dts_path = out_path.with_extension("d.ts");
                    if let Err(e) = std::fs::write(&dts_path, &dts) {
                        eprintln!("error writing {}: {e}", dts_path.display());
                        process::exit(1);
                    }
                }
            }
            Err(e) => {
                eprintln!("{e}");
                process::exit(1);
            }
        }
    } else {
        let compiled = if let Some(graph) = &interfaces {
            interface_sources::analyze(graph, file, None, &source).and_then(|unit| {
                compile::emit_with_dts(&unit, Some(file), strip_assertions, kernel_json)
                    .map(|(output, _, _)| output)
            })
        } else if no_strict {
            compile::compile_source_lax(&source, Some(&resolve_path), strip_assertions, kernel_json)
        } else {
            compile::compile_source(&source, Some(&resolve_path), strip_assertions, kernel_json)
        };
        match compiled {
            Ok(result) => {
                if std::io::stdout().is_terminal() {
                    eprintln!("note: compiled output is going to stdout. Use `-o <file>` to write");
                    eprintln!("to disk, or use `lykn dist` to stage for publishing.");
                }
                print!("{result}");
            }
            Err(e) => {
                eprintln!("{e}");
                process::exit(1);
            }
        }
    }
    if add_missing_returns {
        return_annotations::report(&source, file);
    }
}

// ---------------------------------------------------------------------------
// Deno wrapper subcommands
// ---------------------------------------------------------------------------

/// Find the project config path by walking up from the current directory.
fn find_config_in(start: &Path, filenames: &[&str]) -> Option<PathBuf> {
    let fnames = filenames.to_vec();
    lykn_cli::util::walk_up_find(start, |dir| fnames.iter().any(|f| dir.join(f).exists()))
        .and_then(|dir| filenames.iter().map(|f| dir.join(f)).find(|p| p.exists()))
}

fn find_config() -> String {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    find_config_in(&cwd, &["project.json", "deno.json"])
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "project.json".to_string())
}

/// The `--config` deno should use for **dev** (`run`/`test`): the git-ignored
/// `target/lykn/project.effective.json` when a `project.local.json` overlay
/// exists (so a linked dep resolves locally), else the raw `project.json`
/// (`find_config`). `dist`/`publish` deliberately do **not** call this — they
/// read raw, so a linked dep never reaches published output (DD-63 §3(a)).
fn dev_config() -> String {
    config::write_effective_deno_config()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(find_config)
}

/// Execute a deno command, returning its exit code.
fn run_deno(args: &[impl AsRef<OsStr>]) -> i32 {
    let status = Command::new("deno")
        .args(args)
        .status()
        .unwrap_or_else(|e| {
            eprintln!("failed to run deno: {e}");
            eprintln!("is deno installed? try: brew install deno");
            process::exit(1);
        });
    status.code().unwrap_or(1)
}

/// Execute a deno command, exiting with its status code.
fn exec_deno(args: &[impl AsRef<OsStr>]) {
    process::exit(run_deno(args));
}

fn cmd_run(run: &RunArgs) {
    // Clap requires at least FILE and starts trailing capture at that first value.
    let file = Path::new(&run.program[0]);
    let args = &run.program[1..];
    let args = if args.first().is_some_and(|arg| arg == "--") {
        &args[1..]
    } else {
        args
    };
    let config = dev_config();

    let run_file = if file.extension().is_some_and(lykn_cli::util::is_lykn_ext) {
        match workspace_build_output_for_source(file) {
            Some((root, out_path)) => {
                if let Err(e) = dist::build_project(&root) {
                    eprintln!("error: {e}");
                    process::exit(1);
                }
                out_path
            }
            None => {
                let has_unsupported_source_import =
                    std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                let observed_source_import = std::sync::Arc::clone(&has_unsupported_source_import);
                let resolver: lykn_lang::codegen::format::ModuleSpecifierResolver =
                    std::sync::Arc::new(move |specifier: &str, _span| {
                        if (specifier.starts_with("./") || specifier.starts_with("../"))
                            && (specifier.ends_with(".lykn") || specifier.ends_with(".lyk"))
                        {
                            observed_source_import
                                .store(true, std::sync::atomic::Ordering::Relaxed);
                        }
                        Ok(None)
                    });
                let compiled = compile::compile_file_with_module_specifier_resolver(
                    file, false, false, resolver,
                );
                if has_unsupported_source_import.load(std::sync::atomic::Ordering::Relaxed) {
                    eprintln!(
                        "error: standalone `lykn run` cannot resolve relative `.lykn` or `.lyk` module imports; run this entrypoint from a workspace member or change the import to a runtime-resolvable `.js` module"
                    );
                    process::exit(1);
                }
                let out_path = fallback_run_output(file);
                match compiled {
                    Ok(js) => {
                        if let Some(parent) = out_path.parent()
                            && let Err(e) = std::fs::create_dir_all(parent)
                        {
                            eprintln!("error creating {}: {e}", parent.display());
                            process::exit(1);
                        }
                        if let Err(e) = std::fs::write(&out_path, &js) {
                            eprintln!("error writing {}: {e}", out_path.display());
                            process::exit(1);
                        }
                    }
                    Err(e) => {
                        eprintln!("{e}");
                        process::exit(1);
                    }
                }
                out_path
            }
        }
    } else {
        file.to_path_buf()
    };
    let mut deno_args = vec![
        OsString::from("run"),
        OsString::from("--config"),
        config.into(),
    ];
    deno_args.extend(run.runtime.deno_args());
    // Deno 2.9.6 needs SCRIPT_ARG before any `--`. Protect option-like local
    // names with a relative prefix, leaving stdin (`-`) and specifiers intact.
    // Do not canonicalize: that could change symlink/relative-import behavior.
    let run_file = if run_file.as_os_str() != "-"
        && run_file.as_os_str().as_encoded_bytes().starts_with(b"-")
    {
        Path::new(".").join(run_file)
    } else {
        run_file
    };
    deno_args.push(run_file.into_os_string());
    deno_args.extend_from_slice(args);
    exec_deno(&deno_args);
}

fn absolute_from_cwd(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}

fn workspace_build_output_for_source(file: &Path) -> Option<(PathBuf, PathBuf)> {
    let root = config::find_project_root()?;
    let project_config = config::read_project_config(&root.join("project.json")).ok()?;
    let file_abs = absolute_from_cwd(file).canonicalize().ok()?;

    let mut members = config::workspace_members(&project_config);
    members.sort_by(|left, right| {
        Path::new(right)
            .components()
            .count()
            .cmp(&Path::new(left).components().count())
    });
    for member in members {
        let pkg_path = root.join(&member).canonicalize().ok()?;
        if !file_abs.starts_with(&pkg_path) {
            continue;
        }

        let pkg_config = config::read_package_config(&pkg_path.join("deno.json")).ok()?;
        let short_name = config::short_name(&pkg_config.name);
        let relative = file_abs.strip_prefix(&pkg_path).ok()?;
        let out_path = root
            .join("target/lykn/build")
            .join(short_name)
            .join(relative)
            .with_extension("js");
        return Some((root, out_path));
    }

    None
}

fn fallback_run_output(file: &Path) -> PathBuf {
    if let Some(root) = config::find_project_root() {
        let relative = absolute_from_cwd(file)
            .strip_prefix(&root)
            .map(Path::to_path_buf)
            .unwrap_or_else(|_| {
                file.file_name()
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("lykn_run.lykn"))
            });
        return root
            .join("target/lykn/run")
            .join(relative)
            .with_extension("js");
    }

    std::env::temp_dir().join("lykn_run.js")
}

fn resolve_publish_targets(jsr: bool, npm: bool) -> (bool, bool) {
    (jsr || !npm, npm)
}

fn validate_dist_exports() {
    let dist = Path::new("target/lykn/dist");
    if !dist.exists() {
        return;
    }
    let entries = match fs::read_dir(dist) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let pkg_dir = entry.path();
        if !pkg_dir.is_dir() {
            continue;
        }
        let deno_json = pkg_dir.join("deno.json");
        if !deno_json.exists() {
            continue;
        }
        let content = match fs::read_to_string(&deno_json) {
            Ok(c) => c,
            Err(_) => continue,
        };
        let parsed: serde_json::Value = match serde_json::from_str(&content) {
            Ok(v) => v,
            Err(_) => continue,
        };
        let exports_files: Vec<String> = match &parsed["exports"] {
            serde_json::Value::String(s) => vec![s.clone()],
            serde_json::Value::Object(map) => map
                .values()
                .filter_map(|v| v.as_str().map(String::from))
                .collect(),
            _ => continue,
        };
        for export_path in &exports_files {
            let target = pkg_dir.join(export_path.trim_start_matches("./"));
            if !target.exists() {
                let pkg_name = pkg_dir.file_name().unwrap_or_default().to_string_lossy();
                eprintln!(
                    "lykn publish: target/lykn/dist/{}/{} not found.\n\
                     Did `lykn dist` complete successfully? The exports field\n\
                     in {}'s deno.json points to {} but no such file was staged.",
                    pkg_name,
                    export_path.trim_start_matches("./"),
                    pkg_name,
                    export_path,
                );
                process::exit(1);
            }
        }
    }
}

fn check_working_tree_clean() -> Result<(), String> {
    let output = Command::new("git").args(["status", "--porcelain"]).output();
    match output {
        Ok(out) if out.status.success() => {
            let status_output = String::from_utf8_lossy(&out.stdout);
            if status_output.is_empty() {
                Ok(())
            } else {
                Err(status_output.to_string())
            }
        }
        Ok(_) => Ok(()),
        Err(_) => Ok(()),
    }
}

fn cmd_publish(jsr: bool, npm: bool, dry_run: bool, no_build: bool, allow_dirty: bool) {
    if !allow_dirty && let Err(dirty_files) = check_working_tree_clean() {
        eprintln!("error: lykn publish: working tree has uncommitted changes");
        eprintln!();
        eprintln!("The following files have uncommitted modifications:");
        eprintln!();
        for line in dirty_files.lines() {
            eprintln!("  {line}");
        }
        eprintln!();
        eprintln!("Commit or stash these changes, or pass --allow-dirty to proceed anyway.");
        process::exit(1);
    }

    let (do_jsr, do_npm) = resolve_publish_targets(jsr, npm);

    if !no_build && (do_jsr || do_npm) {
        match dist::build_dist(Path::new(".")) {
            Ok(packages) => {
                for pkg in &packages {
                    eprintln!(
                        "{} staged in target/lykn/dist/{}/",
                        pkg.name, pkg.short_name
                    );
                }
            }
            Err(e) => {
                eprintln!("error: {e}");
                process::exit(1);
            }
        }
    }

    validate_dist_exports();

    if do_jsr {
        let config = "target/lykn/dist/project.json".to_string();
        let mut args = vec!["publish", "--config", &config, "--allow-slow-types"];
        if dry_run {
            args.push("--dry-run");
        }
        eprintln!("Publishing to JSR...");
        let status = Command::new("deno")
            .args(&args)
            .status()
            .unwrap_or_else(|e| {
                eprintln!("failed to run deno: {e}");
                process::exit(1);
            });
        if !status.success() {
            eprintln!("JSR publish failed");
            process::exit(status.code().unwrap_or(1));
        }
    }

    if do_npm {
        let npm_dirs: Vec<_> = fs::read_dir("target/lykn/dist")
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| {
                e.file_type().is_ok_and(|t| t.is_dir()) && e.path().join("package.json").exists()
            })
            .map(|e| e.path().to_string_lossy().into_owned())
            .collect();
        for dir in &npm_dirs {
            if dry_run {
                eprintln!("npm dry run -- checking {dir}...");
                let status = Command::new("npm")
                    .args(["pack", "--dry-run"])
                    .current_dir(dir)
                    .status()
                    .unwrap_or_else(|e| {
                        eprintln!("failed to run npm: {e}");
                        process::exit(1);
                    });
                if !status.success() {
                    process::exit(status.code().unwrap_or(1));
                }
            } else {
                eprintln!("Publishing {dir} to npm...");
                let status = Command::new("npm")
                    .args(["publish", "--access", "public"])
                    .current_dir(dir)
                    .status()
                    .unwrap_or_else(|e| {
                        eprintln!("failed to run npm: {e}");
                        process::exit(1);
                    });
                if !status.success() {
                    process::exit(status.code().unwrap_or(1));
                }
            }
        }
    }

    eprintln!("Done.");
}

// ---------------------------------------------------------------------------
// lykn build — build artifacts
// ---------------------------------------------------------------------------

fn cmd_build(browser: bool, npm: bool, dist_flag: bool) {
    if browser {
        build_browser_bundle();
        return;
    }
    if npm {
        eprintln!("warning: --npm is deprecated; use `lykn dist` instead");
        cmd_dist();
        return;
    }
    if dist_flag {
        eprintln!(
            "warning: `lykn build --dist` is deprecated; use `lykn dist` instead.\n\
             \x20        This alias will be removed in lykn 0.7.0."
        );
        cmd_dist();
        return;
    }
    match dist::build_project(Path::new(".")) {
        Ok(packages) => {
            for pkg in &packages {
                eprintln!(
                    "{} built in target/lykn/build/{}/",
                    pkg.name, pkg.short_name
                );
            }
        }
        Err(e) => {
            eprintln!("error: {e}");
            process::exit(1);
        }
    }
}

fn cmd_dist() {
    match dist::build_dist(Path::new(".")) {
        Ok(packages) => {
            for pkg in &packages {
                eprintln!(
                    "{} staged in target/lykn/dist/{}/",
                    pkg.name, pkg.short_name
                );
            }
        }
        Err(e) => {
            eprintln!("error: {e}");
            process::exit(1);
        }
    }
}

/// `lykn add <specifier>` — add an exact-pinned registry dependency to the root
/// `project.json` (DD-63 / arc06 slice03). Resolution shells to deno; the local
/// overlay (`lykn link`) is slice04.
fn cmd_add(specifier: &str) {
    use lykn_cli::add;

    let spec = match add::parse_specifier(specifier) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: {e}");
            process::exit(2);
        }
    };

    // The root project.json (walk up from cwd).
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let project_json = match find_config_in(&cwd, &["project.json"]) {
        Some(p) => p,
        None => {
            eprintln!("error: not in a lykn project (no project.json found)");
            process::exit(2);
        }
    };

    // Exact version: use the given one, else resolve the latest published.
    let version = match &spec.version {
        Some(v) => v.clone(),
        None => {
            eprintln!("Resolving latest version of {}…", spec.name);
            match add::resolve_latest_version(&spec, &project_json) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("error: could not resolve {}: {e}", spec.name);
                    process::exit(1);
                }
            }
        }
    };

    let pair = add::import_pair(&spec, &version);
    if let Err(e) = add::upsert_imports(&project_json, &pair) {
        eprintln!("error: {e}");
        process::exit(1);
    }

    // Validate at add-time: cache the pinned specifier so a bad add fails now,
    // not mid-build. (The macro axis: a MacroModule's bare key is the macro
    // specifier, so `import-macros` resolves via the same pair.)
    let bare = &pair[0].1;
    if let Err(e) = add::cache_specifier(bare, &project_json) {
        eprintln!(
            "warning: added {bare} to project.json, but it did not resolve: {e}\n\
             fix the specifier or re-run `lykn add`."
        );
        process::exit(1);
    }

    let kind = add::detect_kind(&spec, &version, &project_json);
    let kind_note = match kind {
        lykn_cli::config::PackageKind::MacroModule => " (macro module — usable via import-macros)",
        lykn_cli::config::PackageKind::Tooling => " (tooling)",
        lykn_cli::config::PackageKind::Runtime => "",
    };
    eprintln!(
        "✓ added {}@{version} to {}{kind_note}\n  {} = {}\n  {} = {}",
        spec.name,
        project_json.display(),
        pair[0].0,
        pair[0].1,
        pair[1].0,
        pair[1].1,
    );
}

/// `lykn link <package> <path>` — point `<package>` at a local build for
/// development, via the git-ignored `project.local.json` overlay (DD-63 §3(a) /
/// arc06 slice04). Non-destructive: the committed `project.json` pin is never
/// touched, and `lykn dist`/`publish` ignore the overlay.
fn cmd_link(package: &str, path: &Path) {
    let root = match config::find_project_root() {
        Some(r) => r,
        None => {
            eprintln!("error: not in a lykn project (no project.json found)");
            process::exit(2);
        }
    };

    // arc06/slice07: a *literal* registry specifier (`jsr:@scope/pkg@ver` /
    // `npm:pkg`) is redirected to a local **dist** staging — the macro source
    // (`mod.lykn`) lives there, not in the build dir. The resolver's Tier-0 exact
    // override (pass0) honors the overlay entry keyed by the literal specifier.
    if package.starts_with("jsr:") || package.starts_with("npm:") {
        cmd_link_specifier(package, path, &root);
        return;
    }

    // Build-dir resolution (DD-63 §3(d)) — the *built* output, never packages/
    // source. Require-built: we do not auto-build another project.
    let build_dir = path.join("target").join("lykn").join("build").join(package);
    if !build_dir.is_dir() {
        eprintln!(
            "error: {} is not built ({} missing)\n       run 'lykn build' in {} first",
            package,
            build_dir.display(),
            path.display()
        );
        process::exit(1);
    }

    // Reuse slice03's bare+slash shape: bare key → the built mod.js entry,
    // slash key → the build directory. Values are the local paths as given
    // (relative overrides are absolutized when the effective config is written).
    let bare_dir = path.join("target").join("lykn").join("build").join(package);
    let bare_val = bare_dir.join("mod.js").to_string_lossy().into_owned();
    let mut slash_val = bare_dir.to_string_lossy().into_owned();
    if !slash_val.ends_with('/') {
        slash_val.push('/');
    }
    let entries = [
        (package.to_string(), bare_val),
        (format!("{package}/"), slash_val),
    ];

    if let Err(e) = config::write_overlay(&root, &entries) {
        eprintln!("error: {e}");
        process::exit(1);
    }
    eprintln!(
        "✓ linked {package} → {} (dev only; project.json unchanged)\n  {} = {}\n  {} = {}",
        build_dir.display(),
        entries[0].0,
        entries[0].1,
        entries[1].0,
        entries[1].1,
    );
}

/// `lykn link jsr:@scope/pkg@ver <path>` (arc06/slice07) — redirect a literal
/// registry specifier to a local **dist** staging, so a downstream can develop
/// against a current-source library (esp. a macro module, whose `mod.lykn`
/// source is copied into `target/lykn/dist/<pkg>/` but NOT the build dir). The
/// overlay entry is keyed by the *exact* specifier; the resolver's Tier-0 override
/// honors it ahead of the JSR/npm fetch. `dist`/`publish` still read the raw
/// `project.json`, so the linked path can never reach a published package.
fn cmd_link_specifier(specifier: &str, path: &Path, root: &Path) {
    use lykn_cli::add;
    let spec = match add::parse_specifier(specifier) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: {e}");
            process::exit(2);
        }
    };
    // The local dir name is the package's unscoped last segment
    // (`@lykn/testing` → `testing`, `astring` → `astring`) — the same name
    // `lykn dist` stages under.
    let dir_name = spec.name.rsplit('/').next().unwrap_or(&spec.name);

    // Require **dist** (not build): the macro source `mod.lykn` is staged there.
    let dist_dir = path.join("target").join("lykn").join("dist").join(dir_name);
    if !dist_dir.is_dir() {
        eprintln!(
            "error: {specifier} is not staged for dev ({} missing)\n       \
             run 'lykn dist' in {} first",
            dist_dir.display(),
            path.display()
        );
        process::exit(1);
    }

    // Exact-key overlay: the literal specifier → the local dist dir. A dir value
    // lets the macro resolver's find_macro_entry pick up mod.lykn + siblings.
    let mut val = dist_dir.to_string_lossy().into_owned();
    if !val.ends_with('/') {
        val.push('/');
    }
    let entries = [(specifier.to_string(), val)];
    if let Err(e) = config::write_overlay(root, &entries) {
        eprintln!("error: {e}");
        process::exit(1);
    }
    eprintln!(
        "✓ linked {specifier} → {} (dev only; project.json unchanged)\n  {} = {}",
        dist_dir.display(),
        entries[0].0,
        entries[0].1,
    );
}

/// `lykn unlink <package|specifier>` — remove the local override, restoring the
/// committed registry pin (which was never touched). A literal registry
/// specifier (`jsr:`/`npm:`) is an exact key with no slash variant.
fn cmd_unlink(package: &str) {
    let root = match config::find_project_root() {
        Some(r) => r,
        None => {
            eprintln!("error: not in a lykn project (no project.json found)");
            process::exit(2);
        }
    };
    let keys: Vec<String> = if package.starts_with("jsr:") || package.starts_with("npm:") {
        vec![package.to_string()]
    } else {
        vec![package.to_string(), format!("{package}/")]
    };
    match config::remove_from_overlay(&root, &keys) {
        Ok(()) => eprintln!("✓ unlinked {package} (restored the committed pin)"),
        Err(e) => {
            eprintln!("error: {e}");
            process::exit(1);
        }
    }
}

/// Build the browser bundle by invoking esbuild via Deno.
/// The build script is embedded in the binary.
fn build_browser_bundle() {
    eprintln!("Building browser bundle...");

    let script = r#"
import * as esbuild from "npm:esbuild";
const astringMeta = import.meta.resolve("astring");
const astringPkg = astringMeta.replace("file://", "").replace(/\/dist\/.*$/, "");
const nodePathShimPlugin = {
  name: "node-path-shim",
  setup(build) {
    build.onResolve({ filter: /^node:path$/ }, () => ({
      path: "node:path", namespace: "node-path-shim",
    }));
    build.onLoad({ filter: /.*/, namespace: "node-path-shim" }, () => ({
      contents: `
        export function resolve() { throw new Error("import-macros not available in browser"); }
        export function dirname() { throw new Error("import-macros not available in browser"); }
      `, loader: "js",
    }));
  },
};
const lyknImportPlugin = {
  name: "lykn-import-map",
  setup(build) {
    build.onResolve({ filter: /^(?:lang\/|\.\/expander\.js$)/ }, (args) => {
      const fromModule = args.path === "./expander.js";
      if (fromModule && args.importer !== Deno.cwd() + "/packages/lang/mod.js") return;
      if (fromModule || (args.path === "lang/expander.js" &&
          args.importer === Deno.cwd() + "/packages/browser/compiler.js")) {
        const browserExpander = Deno.cwd() + "/packages/lang/expander-browser.js";
        try {
          Deno.statSync(browserExpander);
          return { path: browserExpander };
        } catch (error) {
          if (!(error instanceof Deno.errors.NotFound)) throw error;
          if (fromModule) return;
          /* legacy source tree: retain the historical expander route */
        }
      }
      const rel = args.path.replace(/^lang\//, "packages/lang/");
      return { path: Deno.cwd() + "/" + rel };
    });
    build.onResolve({ filter: /^\.\/host-invocation\.js$/ }, (args) => {
      if (args.importer !== Deno.cwd() + "/packages/lang/compiler.js") return;
      const browserInvocation = Deno.cwd() + "/packages/lang/host-invocation-browser.js";
      try {
        Deno.statSync(browserInvocation);
        return { path: browserInvocation };
      } catch (error) {
        if (!(error instanceof Deno.errors.NotFound)) throw error;
        /* historical source tree: retain the private invocation bridge */
      }
    });
  },
};
const shared = {
  bundle: true, format: "iife",
  alias: { "astring": astringPkg },
  plugins: [nodePathShimPlugin, lyknImportPlugin],
};
await Deno.mkdir("dist", { recursive: true });
for (const [entry, globalName, stem] of [
  ["mod", "lykn", "dist/lykn-browser"],
  ["modules", "lyknModules", "dist/lykn-browser-modules"],
]) {
  const options = { ...shared, entryPoints: [`packages/browser/${entry}.js`], globalName };
  await esbuild.build({ ...options, outfile: stem + ".js", minify: true });
  await esbuild.build({ ...options, outfile: stem + ".dev.js", minify: false });
  console.log(`Build complete: ${stem}.js and ${stem}.dev.js`);
}
esbuild.stop();
"#;

    let config = find_config();
    let status = Command::new("deno")
        .args(["eval", "--config", &config, "--ext=js", script])
        .status()
        .unwrap_or_else(|e| {
            eprintln!("failed to run deno: {e}");
            process::exit(1);
        });
    if !status.success() {
        eprintln!("Browser build failed");
        process::exit(status.code().unwrap_or(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn frozen_outer_cli_options_require_the_explicit_profile_and_owner_pair() {
        let parsed = Cli::try_parse_from([
            "lykn",
            "check",
            "source.lykn",
            "--adt-producer-profile",
            "frozen-outer-v2",
            "--adt-producer-owner",
            "Reading",
        ])
        .expect("the documented check spelling parses");
        let Commands::Check {
            adt_producer_profile,
            adt_producer_owner,
            ..
        } = parsed.command
        else {
            panic!("expected check command");
        };
        assert_eq!(
            resolve_adt_producer_owner(AdtProducerSelection {
                profile: adt_producer_profile,
                owner: adt_producer_owner,
                output_dir: None,
                interfaces: None,
            }),
            Ok(Some("Reading".to_owned()))
        );
        assert!(
            resolve_adt_producer_owner(AdtProducerSelection {
                profile: Some(AdtProducerProfile::FrozenOuterV2),
                owner: None,
                output_dir: None,
                interfaces: None,
            })
            .is_err()
        );

        let compiled = Cli::try_parse_from([
            "lykn",
            "compile",
            "source.lykn",
            "--adt-producer-profile",
            "frozen-outer-v2",
            "--adt-producer-owner",
            "Reading",
            "--adt-producer-out-dir",
            "target/f1-export-trial/producer",
        ])
        .expect("the explicit package route spelling parses");
        let Commands::Compile {
            adt_producer_profile,
            adt_producer_owner,
            adt_producer_out_dir,
            ..
        } = compiled.command
        else {
            panic!("expected compile command");
        };
        assert_eq!(
            adt_producer_profile,
            Some(AdtProducerProfile::FrozenOuterV2)
        );
        assert_eq!(adt_producer_owner.as_deref(), Some("Reading"));
        assert_eq!(
            adt_producer_out_dir.as_deref(),
            Some(Path::new("target/f1-export-trial/producer"))
        );
    }

    #[test]
    fn core_only_command_build_clears_external_parser_and_setting() {
        let catalogue = CommandCatalogue::from_runtime(Cli::command());
        let command = catalogue.builtins_only_command();
        assert!(!command.is_allow_external_subcommands_set());
        assert!(command.get_external_subcommand_value_parser().is_none());
    }

    #[test]
    fn reserved_names_follow_built_clap_commands_aliases_and_synthetic_help() {
        let catalogue = CommandCatalogue::from_runtime(Cli::command());
        let actual = catalogue
            .runtime_command()
            .get_subcommands()
            .flat_map(|subcommand| {
                std::iter::once(subcommand.get_name().to_owned())
                    .chain(subcommand.get_all_aliases().map(str::to_owned))
            })
            .collect::<BTreeSet<_>>();

        assert!(actual.contains("build"));
        assert!(actual.contains("compile"));
        assert!(actual.contains("plugin"));
        assert!(actual.contains("help"), "Clap's synthetic help is reserved");
        assert_eq!(catalogue.protected_names(), &actual);
    }

    // -- resolve_publish_targets --

    #[test]
    fn publish_defaults_to_jsr() {
        assert_eq!(resolve_publish_targets(false, false), (true, false));
    }

    #[test]
    fn publish_jsr_only() {
        assert_eq!(resolve_publish_targets(true, false), (true, false));
    }

    #[test]
    fn publish_npm_only() {
        assert_eq!(resolve_publish_targets(false, true), (false, true));
    }

    #[test]
    fn publish_both() {
        assert_eq!(resolve_publish_targets(true, true), (true, true));
    }

    // -- find_config_in --

    #[test]
    fn find_config_in_returns_none_for_empty() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(find_config_in(tmp.path(), &["project.json", "deno.json"]).is_none());
    }

    #[test]
    fn find_config_in_finds_project_json() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(tmp.path().join("project.json"), "{}").unwrap();
        let result = find_config_in(tmp.path(), &["project.json", "deno.json"]);
        assert_eq!(result, Some(tmp.path().join("project.json")));
    }

    #[test]
    fn find_config_in_prefers_first_filename() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(tmp.path().join("project.json"), "{}").unwrap();
        std::fs::write(tmp.path().join("deno.json"), "{}").unwrap();
        let result = find_config_in(tmp.path(), &["project.json", "deno.json"]);
        assert_eq!(result, Some(tmp.path().join("project.json")));
    }

    #[test]
    fn find_config_in_walks_parents() {
        let tmp = tempfile::tempdir().unwrap();
        let child = tmp.path().join("packages/app");
        std::fs::create_dir_all(&child).unwrap();
        std::fs::write(tmp.path().join("project.json"), "{}").unwrap();
        let result = find_config_in(&child, &["project.json"]);
        assert_eq!(result, Some(tmp.path().join("project.json")));
    }
}
