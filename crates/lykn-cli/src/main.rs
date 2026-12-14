use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand};
use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::IsTerminal;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::{self, Command};

mod compile;
mod doctest;
mod lint;
mod plugins;
mod test_compiler;
mod validation;

use lykn_cli::config;
use lykn_cli::dist;

#[derive(Parser)]
#[command(name = "lykn", version, about = "lykn language toolchain")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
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
    /// Format .lykn files
    Fmt {
        /// Files to format
        files: Vec<PathBuf>,
        /// Write formatted output back to file
        #[arg(short, long)]
        write: bool,
        /// Check formatting without writing (exit 1 if unformatted)
        #[arg(short, long)]
        check: bool,
        /// Maximum display columns (overrides fmt.lineWidth in project.json)
        #[arg(long, value_name = "N")]
        line_width: Option<NonZeroUsize>,
    },
    /// Check .lykn source semantics
    Check {
        /// Files to check
        files: Vec<PathBuf>,
    },
    /// Compile .lykn to JavaScript
    Compile {
        /// Input .lykn file
        file: PathBuf,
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
    },
    /// Run a .lykn or .js file
    Run(Box<RunArgs>),
    /// Run tests via Deno
    Test {
        /// Test file/directory patterns. Default when omitted: `test/` — but
        /// with `--docs` and no patterns, only the docs are tested (no corpus).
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
    },
    /// Lint lykn source (.lykn) for idiom/style issues
    Lint {
        /// Files or directories to lint (`.lykn` discovered recursively;
        /// `.lyk` kernel files are exempt)
        paths: Vec<String>,
        /// Output format: `json` for machine-readable findings (default: text)
        #[arg(long)]
        format: Option<String>,
    },
    /// Create a new lykn project
    New {
        /// Project name (kebab-case)
        name: String,
        /// Parent directory (default: current directory)
        #[arg(long)]
        path: Option<PathBuf>,
    },
    /// Build all workspace packages to target/lykn/build/
    Build {
        /// Build the browser bundle (dist/lykn-browser.js)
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
    let mut command = Cli::command();
    command.build();
    let reserved = core_command_names(&command);
    let discovery = plugins::discover(&cwd, &reserved);

    if is_root_help(&argv) {
        print!("{}", command.render_help());
        print!("{}", discovery.catalogue_text());
        discovery.print_diagnostics();
        return;
    }

    let cli = match Cli::try_parse_from(&argv) {
        Ok(cli) => cli,
        Err(error) => error.exit(),
    };
    dispatch(cli, &discovery, &argv, &cwd, &reserved);
}

fn dispatch(
    cli: Cli,
    discovery: &plugins::Discovery,
    argv: &[OsString],
    cwd: &Path,
    reserved: &BTreeSet<String>,
) -> ! {
    match cli.command {
        Commands::Fmt {
            files,
            write,
            check,
            line_width,
        } => cmd_fmt(&files, write, check, line_width),
        Commands::Check { files } => cmd_check(&files),
        Commands::Compile {
            file,
            output,
            strip_assertions,
            kernel_json,
            source_context_path,
            no_strict,
        } => cmd_compile(
            &file,
            output.as_deref(),
            strip_assertions,
            kernel_json,
            source_context_path.as_deref(),
            no_strict,
        ),
        Commands::Run(run) => cmd_run(&run),
        Commands::Test {
            patterns,
            docs,
            fence,
            out_dir,
            compile_only,
            deno_args,
        } => cmd_test(
            &patterns,
            &docs,
            &fence,
            out_dir.as_deref(),
            compile_only,
            &deno_args,
        ),
        Commands::Lint { paths, format } => cmd_lint(&paths, format.as_deref()),
        Commands::New { name, path } => cmd_new(&name, path.as_deref()),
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
            reserved,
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
            if reserved.contains(name) {
                dispatch(parse_core_only(argv), discovery, argv, cwd, reserved);
            }
            if discovery.is_disabled(name) {
                let diagnostics = discovery.diagnostics_for(name);
                for diagnostic in diagnostics {
                    eprintln!("error: {diagnostic}");
                }
                process::exit(2);
            }
            let Some(plugin) = discovery.get(name) else {
                dispatch(parse_core_only(argv), discovery, argv, cwd, reserved);
            };
            let Some(root) = discovery.root.as_deref() else {
                dispatch(parse_core_only(argv), discovery, argv, cwd, reserved);
            };
            let executable = match std::env::current_exe() {
                Ok(path) => path,
                Err(error) => {
                    eprintln!("error: cannot identify the running lykn executable: {error}");
                    process::exit(1);
                }
            };
            let tail: Vec<OsString> = values.collect();
            match plugins::launch(plugin, root, cwd, &executable, &tail) {
                Ok(status) => match status.code() {
                    Some(code) => process::exit(code),
                    None => {
                        eprintln!(
                            "error: plugin command {name} terminated without a numeric exit status"
                        );
                        process::exit(1);
                    }
                },
                Err(error) => {
                    eprintln!("error: {error}");
                    let code = match error {
                        plugins::PluginError::ContextPath { .. }
                        | plugins::PluginError::Configuration { .. } => 2,
                        plugins::PluginError::Spawn { .. }
                        | plugins::PluginError::Wait { .. }
                        | plugins::PluginError::BuildSpawn { .. }
                        | plugins::PluginError::BuildWait { .. }
                        | plugins::PluginError::BuildStatus { .. }
                        | plugins::PluginError::PackageInfrastructure { .. } => 1,
                    };
                    process::exit(code);
                }
            }
        }
    }
    process::exit(0)
}

fn is_root_help(argv: &[OsString]) -> bool {
    argv.len() == 2 && matches!(argv[1].to_str(), Some("--help" | "-h"))
}

fn core_command_names(command: &clap::Command) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for subcommand in command.get_subcommands() {
        names.insert(subcommand.get_name().to_owned());
        names.extend(subcommand.get_all_aliases().map(str::to_owned));
    }
    names
}

fn parse_core_only(argv: &[OsString]) -> Cli {
    let command = core_only_command();
    match command.try_get_matches_from(argv) {
        Ok(matches) => Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit()),
        Err(error) => error.exit(),
    }
}

fn core_only_command() -> clap::Command {
    let mut command = Cli::command()
        .external_subcommand_value_parser(None::<clap::builder::ValueParser>)
        .allow_external_subcommands(false);
    command.build();
    debug_assert!(command.get_external_subcommand_value_parser().is_none());
    command
}

fn cmd_fmt(files: &[PathBuf], write: bool, check: bool, line_width: Option<NonZeroUsize>) {
    if files.is_empty() {
        eprintln!("Usage: lykn fmt <file.lykn>");
        process::exit(1);
    }

    let width = match resolve_fmt_width(line_width) {
        Ok(width) => width,
        Err(message) => {
            eprintln!("error: {message}");
            process::exit(1);
        }
    };

    let mut unformatted = 0;

    for path in files {
        let source = match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("error reading {}: {e}", path.display());
                process::exit(1);
            }
        };

        let formatted = match lykn_cli::formatter::format_source_with_width(&source, width) {
            Ok(formatted) => formatted,
            Err(e) => {
                eprintln!("{}: {e}", path.display());
                process::exit(1);
            }
        };

        if check {
            if source != formatted {
                eprintln!("{}: not formatted", path.display());
                unformatted += 1;
            }
        } else if write {
            if let Err(e) = std::fs::write(path, &formatted) {
                eprintln!("error writing {}: {e}", path.display());
                process::exit(1);
            }
            eprintln!("{}: formatted", path.display());
        } else {
            print!("{formatted}");
        }
    }

    if check && unformatted > 0 {
        eprintln!("{unformatted} file(s) not formatted");
        process::exit(1);
    }
}

fn resolve_fmt_width(cli_width: Option<NonZeroUsize>) -> Result<NonZeroUsize, String> {
    if let Some(width) = cli_width {
        return Ok(width);
    }
    let Some(root) = config::find_project_root() else {
        return Ok(lykn_cli::formatter::DEFAULT_LINE_WIDTH);
    };
    let path = root.join("project.json");
    let project: serde_json::Value =
        lykn_cli::util::read_json_file(&path).map_err(|error| error.to_string())?;
    let Some(project) = project.as_object() else {
        return Err(format!("{}: expected a JSON object", path.display()));
    };
    let Some(fmt) = project.get("fmt") else {
        return Ok(lykn_cli::formatter::DEFAULT_LINE_WIDTH);
    };
    let Some(fmt) = fmt.as_object() else {
        return Err(format!("{}: fmt must be a JSON object", path.display()));
    };
    let Some(value) = fmt.get("lineWidth") else {
        return Ok(lykn_cli::formatter::DEFAULT_LINE_WIDTH);
    };
    value
        .as_u64()
        .and_then(|value| usize::try_from(value).ok())
        .and_then(NonZeroUsize::new)
        .ok_or_else(|| {
            format!(
                "{}: fmt.lineWidth must be a positive machine-representable integer",
                path.display()
            )
        })
}

fn cmd_check(files: &[PathBuf]) {
    if files.is_empty() {
        eprintln!("Usage: lykn check <file.lykn>");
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
                if let Err(e) = compile::check_strict(&source, path) {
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

fn cmd_compile(
    file: &std::path::Path,
    output: Option<&std::path::Path>,
    strip_assertions: bool,
    kernel_json: bool,
    source_context_path: Option<&std::path::Path>,
    no_strict: bool,
) {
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

    if let Some(out_path) = output {
        let source = match std::fs::read_to_string(file) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("error reading {}: {e}", file.display());
                process::exit(1);
            }
        };
        match compile::compile_source_with_dts(
            &source,
            Some(&resolve_path),
            strip_assertions,
            kernel_json,
        ) {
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
        let source = match std::fs::read_to_string(file) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("error reading {}: {e}", file.display());
                process::exit(1);
            }
        };
        let compiled = if no_strict {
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

/// Default directory for compiled `.lykn`/`.lyk` test output. Under
/// `target/lykn/` (arc01-aligned with `build`/`dist`), gitignored, and wiped
/// per run — so generated `.js` never lands in the source tree at any moment
/// (philosophy.md commitment #1; mirrors the doctest runner's
/// `target/lykn/test/doctest` discipline).
const DEFAULT_TEST_OUT_DIR: &str = "target/lykn/test";

fn cmd_test(
    patterns: &[String],
    docs: &[String],
    fence_tags: &[String],
    out_dir: Option<&Path>,
    compile_only: bool,
    extra_deno_args: &[String],
) {
    let config = dev_config();
    let out_dir: PathBuf = out_dir
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from(DEFAULT_TEST_OUT_DIR));

    // arc12/slice01: `patterns` is un-defaulted. Bare `lykn test` → `test/`;
    // bare `lykn test --docs X` → docs only (no corpus run — the redundancy
    // fix). Explicit patterns are honored in both modes.
    let has_explicit_patterns = !patterns.is_empty();

    // Handle --docs mode: extract and test Markdown/HTML code blocks
    if !docs.is_empty() {
        // Only compile + run the `.lykn` corpus when the user explicitly passed
        // test patterns alongside `--docs`. Bare `--docs` tests docs only.
        if has_explicit_patterns {
            let lykn_files = discover_lykn_test_files(patterns);
            if !lykn_files.is_empty() {
                wipe_test_out_dir(&out_dir);
                let compiled = compile_lykn_test_files(&lykn_files, Some(&out_dir));
                if compile_only {
                    eprintln!(
                        "Compiled {} .lykn test file(s) to {}.",
                        compiled.len(),
                        out_dir.display()
                    );
                } else {
                    let test_paths: Vec<String> = compiled
                        .iter()
                        .map(|p| p.to_string_lossy().into_owned())
                        .collect();
                    run_deno_test(&config, &test_paths, extra_deno_args);
                }
            }
        }
        // All doc paths run under one Deno invocation. run_doc_tests exits.
        doctest::run_doc_tests(docs, &config, fence_tags, extra_deno_args);
    }

    // Non-docs path: default to `test/` when no patterns were given.
    let default_patterns = [String::from("test/")];
    let patterns: &[String] = if has_explicit_patterns {
        patterns
    } else {
        &default_patterns
    };

    // Discover .lykn test files in the given patterns
    let lykn_files = discover_lykn_test_files(patterns);

    if lykn_files.is_empty() {
        // No .lykn test files found — delegate directly to Deno
        if compile_only {
            eprintln!("No .lykn test files found to compile.");
            return;
        }
        let mut deno_args = vec!["test", "--config", &config, "--no-check", "-A"];
        let refs: Vec<&str> = patterns.iter().map(|s| s.as_str()).collect();
        deno_args.extend(refs);
        let extra_refs: Vec<&str> = extra_deno_args.iter().map(|s| s.as_str()).collect();
        deno_args.extend(extra_refs);
        exec_deno(&deno_args);
    } else {
        // F-7 (slice11): the cross-compiler corpus is about to run. Refuse to
        // run against stale artifacts (binary / build dir) — they manufacture
        // false divergences.
        if !compile_only && let Err(msg) = check_cross_compiler_freshness() {
            eprintln!("\nerror: {msg}\n");
            process::exit(1);
        }

        // Compile .lykn test files into the (wiped) out-dir — never the source
        // tree (arc11/slice01; philosophy.md #1).
        wipe_test_out_dir(&out_dir);
        let compiled = compile_lykn_test_files(&lykn_files, Some(&out_dir));
        eprintln!(
            "Compiled {} .lykn test file(s) to {}.",
            compiled.len(),
            out_dir.display()
        );

        if compile_only {
            return;
        }

        // Run paths: the original directory patterns (hand-written `*.test.js`)
        // plus the out-dir (compiled `*_test.js`). For specific-file patterns,
        // run just the compiled outputs.
        let mut paths: Vec<String> = patterns
            .iter()
            .filter(|p| Path::new(p).is_dir())
            .cloned()
            .collect();
        if paths.is_empty() {
            paths = compiled
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect();
        } else {
            paths.push(out_dir.to_string_lossy().into_owned());
        }

        let path_refs: Vec<&str> = paths.iter().map(|s| s.as_str()).collect();
        let mut deno_args = vec!["test", "--config", &config, "--no-check", "-A"];
        deno_args.extend(path_refs);
        let extra_refs: Vec<&str> = extra_deno_args.iter().map(|s| s.as_str()).collect();
        deno_args.extend(extra_refs);
        let exit_code = run_deno(&deno_args);
        process::exit(exit_code);
    }
}

/// Wipe and recreate the compiled-test output directory (doctest-runner
/// pattern, `doctest.rs`): each run starts from a clean dir, so a crashed or
/// interrupted prior run leaves no stale `.js` to be discovered or re-run.
fn wipe_test_out_dir(out_dir: &Path) {
    let _ = fs::remove_dir_all(out_dir);
    if let Err(e) = fs::create_dir_all(out_dir) {
        eprintln!("error creating {}: {e}", out_dir.display());
        process::exit(1);
    }
}

/// Newest modification time of files under `dir` matching `pred`.
fn newest_mtime<F>(dir: &Path, pred: F) -> Option<std::time::SystemTime>
where
    F: Fn(&Path) -> bool,
{
    lykn_cli::util::collect_files_recursive(dir, pred)
        .iter()
        .filter_map(|p| fs::metadata(p).and_then(|m| m.modified()).ok())
        .max()
}

/// F-7 (arc03/slice11): guard against the stale-artifact trap. The
/// cross-compiler `compile-both` corpus shells out to the Rust binary
/// (`LYKN_BIN` / `./bin/lykn`) and imports the built JS packages from
/// `target/lykn/build/` (the test import map points there). If either is older
/// than its sources, the run reports phantom divergences — a stale binary plus a
/// stale build dir produced 16 false failures during the arc03 A-2 run. Fail
/// loudly with remediation rather than silently testing stale artifacts.
///
/// Returns an error message when a staleness is detected; `Ok(())` when fresh or
/// when not run from the workspace root (where `crates/` and `packages/` live).
fn check_cross_compiler_freshness() -> Result<(), String> {
    if !Path::new("crates").is_dir() || !Path::new("packages").is_dir() {
        return Ok(());
    }

    // (1) Rust binary (the one compile-both invokes) vs crates/**/*.rs
    let bin = std::env::var("LYKN_BIN").unwrap_or_else(|_| "./bin/lykn".to_string());
    let bin_mtime = fs::metadata(&bin).and_then(|m| m.modified()).ok();
    let rust_src_mtime = newest_mtime(Path::new("crates"), |p| {
        p.extension().is_some_and(|e| e == "rs")
    });
    if let (Some(bin_t), Some(src_t)) = (bin_mtime, rust_src_mtime)
        && bin_t < src_t
    {
        return Err(format!(
            "stale compiler binary: {bin} is older than crates/ sources.\n  \
             The compile-both corpus would report phantom divergences.\n  \
             Rebuild: cargo build --release && cp target/release/lykn bin/lykn\n  \
             (or run with LYKN_BIN=\"$(pwd)/target/release/lykn\")"
        ));
    }

    // (2) Built JS packages vs packages/**/*.{js,lykn}
    let build_dir = Path::new("target/lykn/build");
    if build_dir.is_dir() {
        let build_mtime = newest_mtime(build_dir, |_| true);
        let pkg_src_mtime = newest_mtime(Path::new("packages"), |p| {
            p.extension().is_some_and(|e| e == "js" || e == "lykn")
        });
        if let (Some(build_t), Some(pkg_t)) = (build_mtime, pkg_src_mtime)
            && build_t < pkg_t
        {
            return Err(
                "stale build dir: target/lykn/build/ is older than packages/ sources.\n  \
                 The test import map ('lang/', 'testing/') resolves there, so the corpus\n  \
                 would run against stale JS (e.g. an out-of-date compile-both normalizer).\n  \
                 Rebuild: lykn build"
                    .to_string(),
            );
        }
    }

    Ok(())
}

/// Discover `.lykn` test files matching `*_test.lykn` or `*.test.lykn` in the
/// given patterns. Patterns may be files or directories (searched recursively).
fn discover_lykn_test_files(patterns: &[String]) -> Vec<PathBuf> {
    let mut results = Vec::new();
    for pattern in patterns {
        let path = Path::new(pattern);
        if path.is_file() {
            if is_lykn_test_file(path) {
                results.push(path.to_path_buf());
            }
        } else if path.is_dir() {
            results.extend(lykn_cli::util::collect_files_recursive(path, |p| {
                is_lykn_test_file(p)
            }));
        }
    }
    results.sort();
    results
}

/// Check whether a path matches lykn test file naming conventions.
///
/// Matches: `*_test.lykn`, `*.test.lykn`, `*_test.lyk`, `*.test.lyk`,
/// and any `.lykn`/`.lyk` file inside a `__tests__` directory.
fn is_lykn_test_file(path: &Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if name.ends_with("_test.lykn")
        || name.ends_with(".test.lykn")
        || name.ends_with("_test.lyk")
        || name.ends_with(".test.lyk")
    {
        return true;
    }
    if lykn_cli::util::has_lykn_ext(path)
        && let Some(parent) = path.parent()
    {
        return parent.components().any(|c| c.as_os_str() == "__tests__");
    }
    false
}

/// Compile a list of `.lykn` test files to JavaScript.
///
/// Returns the list of compiled `.js` file paths.
fn compute_compiled_path(lykn_path: &Path, out_dir: Option<&Path>) -> PathBuf {
    if let Some(od) = out_dir {
        let relative = lykn_path.strip_prefix(".").unwrap_or(lykn_path);
        od.join(relative).with_extension("js")
    } else {
        lykn_path.with_extension("js")
    }
}

fn compile_lykn_test_files(files: &[PathBuf], out_dir: Option<&Path>) -> Vec<PathBuf> {
    let mut compiled = Vec::new();

    // Determine the compiler import: use local packages/lang if available
    // (lykn project itself), otherwise use the published JSR package
    let local_compiler = Path::new("packages/lang/mod.js").exists();
    let compiler_import = if local_compiler {
        "lang/mod.js"
    } else {
        "jsr:@lykn/lang"
    };
    let external_compiler = if local_compiler {
        None
    } else {
        let config = dev_config();
        let compiler = match test_compiler::TestCompiler::new(Path::new(&config)) {
            Ok(compiler) => compiler,
            Err(error) => {
                eprintln!("cannot prepare current-host JavaScript compiler: {error}");
                process::exit(error.exit_code());
            }
        };
        Some(compiler)
    };

    for lykn_path in files {
        let js_path = compute_compiled_path(lykn_path, out_dir);
        if let Some(parent) = js_path.parent()
            && let Some(od) = out_dir
            && js_path.starts_with(od)
            && let Err(e) = fs::create_dir_all(parent)
        {
            eprintln!("error creating directory {}: {e}", parent.display());
            process::exit(1);
        }

        // DD-58 syntax preflight for test files:
        // - .lykn files: strict-mode (M19-4) — rejects kernel-only forms
        //   without kernel: prefix
        // - .lyk files: kernel-only mode (M20-3) — rejects surface forms
        //   at the top level. The public JS compiler owns its source-name
        //   policy, so this per-expression preflight does not select native
        //   whole-unit host lookup.
        if let Ok(source) = std::fs::read_to_string(lykn_path)
            && let Ok(forms) = lykn_lang::reader::read(&source)
        {
            let imports: Option<std::collections::HashMap<String, String>> =
                crate::config::read_effective_project_config_optional()
                    .map(|c| c.imports.into_iter().collect());
            if let Ok(expanded) =
                lykn_lang::expander::expand(forms, Some(lykn_path.as_path()), imports.as_ref())
            {
                let is_lyk = lykn_path.extension().is_some_and(|e| e == "lyk");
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
                    for d in &diags {
                        eprintln!("{d}");
                    }
                    let mode = if is_lyk { "kernel-only" } else { "strict-mode" };
                    eprintln!(
                        "error: {} failed DD-58 {mode} validation",
                        lykn_path.display()
                    );
                    process::exit(1);
                }
            }
        }

        let is_lyk = lykn_path.extension().is_some_and(|e| e == "lyk");
        if let Some(compiler) = &external_compiler {
            let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
            if let Err(error) = compiler.compile_file(lykn_path, &js_path, !is_lyk, &cwd) {
                eprintln!("error compiling {}: {error}", lykn_path.display());
                process::exit(error.exit_code());
            }
        } else {
            // DD-58: the JS `lykn()` is strict-default. `.lyk` kernel files
            // carry top-level kernel forms, so run lax for those files.
            // Keep the toolchain-local JS compiler route unchanged.
            let config = dev_config();
            let lykn_str = lykn_path.to_string_lossy();
            let js_str = js_path.to_string_lossy();
            let lykn_call = if is_lyk {
                "lykn(source, { strict: false })"
            } else {
                "lykn(source)"
            };
            // 01-macro-entry-diagnostics M-5: expected user-facing compiler
            // errors remain a clean stderr message and non-zero exit.
            let script = format!(
                "import {{ lykn }} from '{compiler_import}';\n\
                 const source = Deno.readTextFileSync({:?});\n\
                 let js;\n\
                 try {{ js = {lykn_call}; }} catch (e) {{\n\
                 \x20 console.error(e && e.message ? e.message : String(e));\n\
                 \x20 Deno.exit(1);\n\
                 }}\n\
                 Deno.writeTextFileSync({:?}, js);\n",
                lykn_str, js_str,
            );
            let status = Command::new("deno")
                .args(["eval", "--config", &config, &script])
                .status()
                .unwrap_or_else(|e| {
                    eprintln!("failed to run deno: {e}");
                    process::exit(1);
                });
            if !status.success() {
                eprintln!("error compiling {}", lykn_path.display());
                process::exit(status.code().unwrap_or(1));
            }
        }
        eprintln!("  {} -> {}", lykn_path.display(), js_path.display());
        compiled.push(js_path);
    }

    compiled
}

/// Run `deno test` and return (do not exit the process).
fn run_deno_test(config: &str, paths: &[String], extra_args: &[String]) {
    let mut args: Vec<&str> = vec!["test", "--config", config, "--no-check", "-A"];
    let path_refs: Vec<&str> = paths.iter().map(|s| s.as_str()).collect();
    args.extend(path_refs);
    let extra_refs: Vec<&str> = extra_args.iter().map(|s| s.as_str()).collect();
    args.extend(extra_refs);

    let status = Command::new("deno")
        .args(&args)
        .status()
        .unwrap_or_else(|e| {
            eprintln!("failed to run deno: {e}");
            eprintln!("is deno installed? try: brew install deno");
            process::exit(1);
        });

    if !status.success() {
        process::exit(status.code().unwrap_or(1));
    }
}

/// `lykn lint <paths…>` — idiom/style linting over `.lykn` source (DD-59).
/// Exit: 0 clean · 1 findings · 2 usage/IO error.
fn cmd_lint(paths: &[String], format: Option<&str>) {
    if paths.is_empty() {
        eprintln!("usage: lykn lint <paths…>  (files or directories; --format=json)");
        process::exit(2);
    }
    let json = match format {
        None | Some("text") => false,
        Some("json") => true,
        Some(other) => {
            eprintln!("error: unknown --format '{other}' (expected 'text' or 'json')");
            process::exit(2);
        }
    };

    // Discover `.lykn` files (recurse dirs). `.lyk` kernel files are exempt —
    // kernel style is its own idiom (DD-59; slice01 default, recorded).
    let mut files: Vec<PathBuf> = Vec::new();
    for p in paths {
        let path = Path::new(p);
        if path.is_file() {
            if path.extension().is_some_and(|e| e == "lykn") {
                files.push(path.to_path_buf());
            } else if path.extension().is_some_and(|e| e == "lyk") {
                // exempt; skip silently
            } else {
                eprintln!("error: not a .lykn file: {}", path.display());
                process::exit(2);
            }
        } else if path.is_dir() {
            files.extend(lykn_cli::util::collect_files_recursive(path, |p: &Path| {
                p.extension().is_some_and(|e| e == "lykn")
            }));
        } else {
            eprintln!("error: path does not exist: {}", path.display());
            process::exit(2);
        }
    }
    files.sort();

    let mut findings: Vec<lint::LintFinding> = Vec::new();
    for file in &files {
        let source = match std::fs::read_to_string(file) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("error reading {}: {e}", file.display());
                process::exit(2);
            }
        };
        let file_str = file.to_string_lossy();
        match lint::lint_source(&source, &file_str) {
            Ok(fs) => findings.extend(fs),
            Err(e) => {
                // Unparseable source is not lintable (run `lykn check` first).
                eprintln!("{}: cannot lint (parse error): {e}", file.display());
                process::exit(2);
            }
        }
    }

    if json {
        println!("{}", lint::to_json(&findings));
    } else {
        for f in &findings {
            println!("{}", lint::render_text(f));
        }
        let errors = findings
            .iter()
            .filter(|f| f.diagnostic.severity == lykn_lang::diagnostics::Severity::Error)
            .count();
        let warnings = findings.len() - errors;
        if findings.is_empty() {
            eprintln!("✓ no lint findings ({} file(s))", files.len());
        } else {
            eprintln!(
                "\n{} finding(s): {} error(s), {} warning(s)",
                findings.len(),
                errors,
                warnings
            );
        }
    }

    process::exit(if findings.is_empty() { 0 } else { 1 });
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
// lykn new — project creation
// ---------------------------------------------------------------------------

fn check_project_name(name: &str) -> Result<(), &'static str> {
    if name.is_empty() {
        return Err("project name cannot be empty");
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err("project name must be kebab-case (lowercase letters, digits, hyphens)");
    }
    if name.starts_with('-') || name.starts_with(|c: char| c.is_ascii_digit()) {
        return Err("project name must start with a letter");
    }
    Ok(())
}

fn validate_project_name(name: &str) {
    if let Err(msg) = check_project_name(name) {
        eprintln!("error: {msg}");
        process::exit(1);
    }
}

fn write_file(path: &Path, content: &str) {
    if let Err(e) = fs::write(path, content) {
        eprintln!("error writing {}: {e}", path.display());
        process::exit(1);
    }
}

fn project_json_template(name: &str) -> String {
    format!(
        r#"{{
    "workspace": ["./packages/{name}"],
    "imports": {{
        "{name}/": "./target/lykn/build/{name}/",
        "lang/": "jsr:@lykn/lang/",
        "testing": "jsr:@lykn/testing",
        "testing/": "jsr:@lykn/testing/",
        "astring": "npm:astring@^1.9.0"
    }},
    "lint": {{
        "rules": {{
            "exclude": ["no-slow-types"]
        }}
    }},
    "tasks": {{
        "build": "./bin/lykn build",
        "test": "./bin/lykn test",
        "lint": "./bin/lykn lint packages/{name} test",
        "check": "./bin/lykn build && ./bin/lykn lint packages/{name} test && ./bin/lykn test"
    }}
}}
"#
    )
}

// JSR accepts a LICENSE file in lieu of a `license` field in deno.json.
// The scaffold generates a LICENSE file (Apache-2.0), so the field is omitted.
fn deno_json_template(name: &str) -> String {
    format!(
        r#"{{
    "name": "@{name}/{name}",
    "version": "0.1.0",
    "exports": "./mod.js",
    "lykn": {{
        "kind": "runtime"
    }}
}}
"#
    )
}

fn mod_lykn_template(name: &str) -> String {
    format!(
        r#";; {name} — created with lykn new

(bind greeting "Hello from {name}!")
(console:log greeting)
"#
    )
}

fn test_template(name: &str) -> String {
    format!(
        r#"(import-macros "testing" (test is-equal))

(test "{name}: placeholder test"
  (is-equal (+ 1 1) 2))
"#
    )
}

fn readme_template(name: &str) -> String {
    format!(
        r#"# {name}

A [lykn](https://github.com/lykn-lang/lykn) project.

## Quick Start

```sh
./bin/lykn run packages/{name}/mod.lykn
./bin/lykn test
```

## License

Apache-2.0
"#
    )
}

const LICENSE_TEMPLATE: &str = "\
                                 Apache License\n\
                           Version 2.0, January 2004\n\
                        http://www.apache.org/licenses/\n\
\n\
   Licensed under the Apache License, Version 2.0 (the \"License\");\n\
   you may not use this file except in compliance with the License.\n\
   You may obtain a copy of the License at\n\
\n\
       http://www.apache.org/licenses/LICENSE-2.0\n\
\n\
   Unless required by applicable law or agreed to in writing, software\n\
   distributed under the License is distributed on an \"AS IS\" BASIS,\n\
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.\n\
   See the License for the specific language governing permissions and\n\
   limitations under the License.\n";

const GITIGNORE_TEMPLATE: &str = ".DS_Store
node_modules/
target/
dist/
bin/
*.js.map
project.local.json
";

fn cmd_new(name: &str, path: Option<&Path>) {
    validate_project_name(name);

    let base = path.unwrap_or(Path::new("."));
    let project_dir = base.join(name);

    if project_dir.exists() {
        eprintln!(
            "error: directory '{}' already exists",
            project_dir.display()
        );
        process::exit(1);
    }

    // Create directories
    if let Err(e) = fs::create_dir_all(project_dir.join("packages").join(name)) {
        eprintln!("error creating directories: {e}");
        process::exit(1);
    }
    if let Err(e) = fs::create_dir_all(project_dir.join("test")) {
        eprintln!("error creating directories: {e}");
        process::exit(1);
    }
    if let Err(e) = fs::create_dir_all(project_dir.join("bin")) {
        eprintln!("error creating directories: {e}");
        process::exit(1);
    }

    // Write template files
    write_file(
        &project_dir.join("project.json"),
        &project_json_template(name),
    );
    write_file(
        &project_dir.join("packages").join(name).join("deno.json"),
        &deno_json_template(name),
    );
    write_file(
        &project_dir.join("packages").join(name).join("mod.lykn"),
        &mod_lykn_template(name),
    );
    write_file(
        &project_dir.join("test").join("mod_test.lykn"),
        &test_template(name),
    );
    write_file(&project_dir.join("README.md"), &readme_template(name));
    write_file(&project_dir.join("LICENSE"), LICENSE_TEMPLATE);
    write_file(&project_dir.join(".gitignore"), GITIGNORE_TEMPLATE);
    install_project_binary(&project_dir);
    write_local_testing_overlay_if_available(&project_dir);

    // Git init (silent failure if git not installed)
    let _ = Command::new("git")
        .args(["init"])
        .current_dir(&project_dir)
        .stdout(process::Stdio::null())
        .stderr(process::Stdio::null())
        .status();

    eprintln!("Created Lykn project: {name}");
    eprintln!();
    eprintln!("Next steps:");
    eprintln!("  cd {name}");
    eprintln!("  ./bin/lykn run packages/{name}/mod.lykn   # run the program");
    eprintln!("  ./bin/lykn test                            # run the test suite");
    eprintln!();
    eprintln!("To prepare for publishing:");
    eprintln!("  git add .");
    eprintln!("  git commit -m \"Initial commit\"");
    eprintln!("  ./bin/lykn dist");
    eprintln!("  ./bin/lykn publish --jsr --dry-run");
    eprintln!("  ./bin/lykn publish --jsr");
}

fn install_project_binary(project_dir: &Path) {
    let current_exe = match std::env::current_exe() {
        Ok(path) => path,
        Err(e) => {
            eprintln!("error locating current lykn executable: {e}");
            process::exit(1);
        }
    };
    let target = project_dir.join("bin").join("lykn");
    if let Err(e) = fs::copy(&current_exe, &target) {
        eprintln!(
            "error installing project-local lykn binary {}: {e}",
            target.display()
        );
        process::exit(1);
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        if let Ok(metadata) = fs::metadata(&target) {
            let mut permissions = metadata.permissions();
            permissions.set_mode(0o755);
            if let Err(e) = fs::set_permissions(&target, permissions) {
                eprintln!(
                    "error setting executable permissions on {}: {e}",
                    target.display()
                );
                process::exit(1);
            }
        }
    }
}

fn write_local_testing_overlay_if_available(project_dir: &Path) {
    let Some(testing_dir) = find_local_testing_package() else {
        return;
    };
    let mut testing_value = testing_dir.to_string_lossy().into_owned();
    if !testing_value.ends_with('/') {
        testing_value.push('/');
    }
    let entries = [
        ("testing".to_string(), testing_value.clone()),
        ("testing/".to_string(), testing_value),
    ];
    if let Err(e) = config::write_overlay(project_dir, &entries) {
        eprintln!(
            "error writing local testing overlay {}: {e}",
            config::overlay_path(project_dir).display()
        );
        process::exit(1);
    }
}

fn find_local_testing_package() -> Option<PathBuf> {
    let mut starts = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        starts.push(exe);
    }
    if let Ok(cwd) = std::env::current_dir() {
        starts.push(cwd);
    }

    for start in starts {
        for dir in start.ancestors() {
            let candidate = dir.join("packages").join("testing");
            if candidate.join("mod.lykn").is_file() && candidate.join("macros.js").is_file() {
                return Some(candidate.canonicalize().unwrap_or(candidate));
            }
        }
    }

    None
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
            match add::resolve_latest_version(&spec) {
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
    if let Err(e) = add::cache_specifier(bare) {
        eprintln!(
            "warning: added {bare} to project.json, but it did not resolve: {e}\n\
             fix the specifier or re-run `lykn add`."
        );
        process::exit(1);
    }

    let kind = add::detect_kind(&spec, &version);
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
    build.onResolve({ filter: /^lang\// }, (args) => {
      if (args.path === "lang/expander.js" &&
          args.importer === Deno.cwd() + "/packages/browser/compiler.js") {
        const browserExpander = Deno.cwd() + "/packages/lang/expander-browser.js";
        try {
          Deno.statSync(browserExpander);
          return { path: browserExpander };
        } catch (error) {
          if (!(error instanceof Deno.errors.NotFound)) throw error;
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
  entryPoints: ["packages/browser/mod.js"],
  bundle: true, format: "iife", globalName: "lykn",
  alias: { "astring": astringPkg },
  plugins: [nodePathShimPlugin, lyknImportPlugin],
};
await Deno.mkdir("dist", { recursive: true });
await esbuild.build({ ...shared, outfile: "dist/lykn-browser.js", minify: true });
await esbuild.build({ ...shared, outfile: "dist/lykn-browser.dev.js", minify: false });
console.log("Build complete: dist/lykn-browser.js and dist/lykn-browser.dev.js");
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

    #[test]
    fn core_only_command_build_clears_external_parser_and_setting() {
        let command = core_only_command();
        assert!(!command.is_allow_external_subcommands_set());
        assert!(command.get_external_subcommand_value_parser().is_none());
    }

    #[test]
    fn reserved_names_follow_built_clap_commands_aliases_and_synthetic_help() {
        let mut command = Cli::command();
        command.build();
        let actual = command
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
        assert_eq!(core_command_names(&command), actual);
    }

    // -- check_project_name --

    #[test]
    fn valid_project_names() {
        assert!(check_project_name("my-app").is_ok());
        assert!(check_project_name("hello").is_ok());
        assert!(check_project_name("app2").is_ok());
        assert!(check_project_name("a").is_ok());
    }

    #[test]
    fn empty_name_rejected() {
        assert!(check_project_name("").is_err());
    }

    #[test]
    fn uppercase_rejected() {
        assert!(check_project_name("MyApp").is_err());
    }

    #[test]
    fn leading_hyphen_rejected() {
        assert!(check_project_name("-app").is_err());
    }

    #[test]
    fn leading_digit_rejected() {
        assert!(check_project_name("3app").is_err());
    }

    #[test]
    fn special_chars_rejected() {
        assert!(check_project_name("my_app").is_err());
        assert!(check_project_name("my.app").is_err());
        assert!(check_project_name("my app").is_err());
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

    // -- compute_compiled_path --

    #[test]
    fn compiled_path_no_out_dir() {
        let result = compute_compiled_path(Path::new("test/foo_test.lykn"), None);
        assert_eq!(result, PathBuf::from("test/foo_test.js"));
    }

    #[test]
    fn compiled_path_with_out_dir() {
        let result =
            compute_compiled_path(Path::new("test/foo_test.lykn"), Some(Path::new("/tmp/out")));
        assert_eq!(result, PathBuf::from("/tmp/out/test/foo_test.js"));
    }

    #[test]
    fn compiled_path_strips_dot_prefix() {
        let result =
            compute_compiled_path(Path::new("./test/bar.lykn"), Some(Path::new("/tmp/out")));
        assert_eq!(result, PathBuf::from("/tmp/out/test/bar.js"));
    }

    #[test]
    fn compiled_path_lyk_extension() {
        let result = compute_compiled_path(Path::new("mod.lyk"), None);
        assert_eq!(result, PathBuf::from("mod.js"));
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

    // -- is_lykn_test_file --

    #[test]
    fn test_file_patterns() {
        assert!(is_lykn_test_file(Path::new("foo_test.lykn")));
        assert!(is_lykn_test_file(Path::new("foo.test.lykn")));
        assert!(is_lykn_test_file(Path::new("foo_test.lyk")));
        assert!(is_lykn_test_file(Path::new("foo.test.lyk")));
        assert!(!is_lykn_test_file(Path::new("foo.lykn")));
        assert!(!is_lykn_test_file(Path::new("foo.js")));
    }

    #[test]
    fn test_file_in_tests_dir() {
        assert!(is_lykn_test_file(Path::new("__tests__/anything.lykn")));
        assert!(is_lykn_test_file(Path::new("__tests__/anything.lyk")));
        assert!(!is_lykn_test_file(Path::new("__tests__/anything.js")));
    }

    // -- template functions --

    #[test]
    fn project_json_template_includes_name() {
        let tmpl = project_json_template("my-app");
        assert!(tmpl.contains("./packages/my-app"));
        assert!(tmpl.contains("\"my-app/\""));
    }

    #[test]
    fn test_command_parses_repeated_fence_flags() {
        let cli = Cli::try_parse_from([
            "lykn", "test", "--docs", "src", "--fence", "lisp", "--fence", "lykn",
        ])
        .unwrap();
        match cli.command {
            Commands::Test { docs, fence, .. } => {
                assert_eq!(docs, vec![String::from("src")]);
                assert_eq!(fence, vec![String::from("lisp"), String::from("lykn")]);
            }
            _ => panic!("expected test command"),
        }
    }

    #[test]
    fn deno_json_template_includes_name() {
        let tmpl = deno_json_template("my-app");
        assert!(tmpl.contains("@my-app/my-app"));
        assert!(tmpl.contains("0.1.0"));
    }

    #[test]
    fn mod_lykn_template_includes_name() {
        let tmpl = mod_lykn_template("my-app");
        assert!(tmpl.contains("my-app"));
        assert!(tmpl.contains("Hello from"));
    }
}
