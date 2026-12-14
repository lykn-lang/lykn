//! Private executable-plugin discovery and process dispatch for the CLI.

mod local;
pub(crate) mod onboarding;
mod package;
pub(crate) mod scaffold;

use clap::{Args, Parser};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::{Child, Command, ExitStatus};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct CommandName(String);

impl CommandName {
    fn parse(value: &str) -> Result<Self, &'static str> {
        if !lykn_cli::config::valid_plugin_command_name(value) {
            return Err("must match [a-z][a-z0-9-]*");
        }
        Ok(Self(value.to_owned()))
    }
}

#[derive(Debug, Clone)]
pub(crate) struct PluginCommand {
    name: CommandName,
    summary: String,
    provider: Provider,
}

#[derive(Debug, Clone)]
enum Provider {
    Executable {
        program: PathBuf,
        args: Vec<OsString>,
    },
    LyknProject(LyknProjectProvider),
    Package(package::PackageProvider),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProviderBackend {
    Executable,
    LyknProject,
    Package,
}

pub(crate) struct PluginMetadata<'a> {
    pub(crate) name: &'a str,
    pub(crate) summary: &'a str,
    pub(crate) backend: ProviderBackend,
}

#[derive(Debug, Clone)]
struct LyknProjectProvider {
    project: PathBuf,
    package: String,
    entrypoint: String,
    runtime_args: Vec<OsString>,
    admission: SourceAdmission,
    build_policy: BuildPolicy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BuildPolicy {
    AutoBuild,
    Existing,
}

#[derive(Debug, Clone, Copy)]
enum SourceAdmission {
    Ordinary,
    PluginOverride,
}

#[derive(Debug, Clone)]
pub(crate) struct Diagnostic {
    index: Option<usize>,
    command: Option<String>,
    message: String,
}

impl Diagnostic {
    fn format(&self) -> String {
        let source = match (self.index, self.command.as_deref()) {
            (Some(index), Some(name)) => format!("registration {index} ({name})"),
            (Some(index), None) => format!("registration {index}"),
            (None, Some(name)) => format!("command {name}"),
            (None, None) => "plugin catalogue".to_owned(),
        };
        format!("{source}: {}", self.message)
    }
}

#[derive(Debug, Default)]
pub(crate) struct Discovery {
    pub(crate) root: Option<PathBuf>,
    project_source: Option<Vec<u8>>,
    commands: BTreeMap<CommandName, PluginCommand>,
    diagnostics: Vec<Diagnostic>,
    disabled_names: BTreeSet<String>,
}

impl Discovery {
    pub(crate) fn metadata(&self) -> impl Iterator<Item = PluginMetadata<'_>> {
        self.commands.values().map(|command| PluginMetadata {
            name: &command.name.0,
            summary: &command.summary,
            backend: match &command.provider {
                Provider::Executable { .. } => ProviderBackend::Executable,
                Provider::LyknProject(_) => ProviderBackend::LyknProject,
                Provider::Package(_) => ProviderBackend::Package,
            },
        })
    }

    pub(crate) fn get(&self, name: &str) -> Option<&PluginCommand> {
        CommandName::parse(name)
            .ok()
            .and_then(|key| self.commands.get(&key))
    }

    pub(crate) fn has_diagnostics(&self) -> bool {
        !self.diagnostics.is_empty()
    }

    pub(crate) fn is_disabled(&self, name: &str) -> bool {
        self.disabled_names.contains(name)
    }

    pub(crate) fn print_diagnostics(&self) {
        for diagnostic in &self.diagnostics {
            eprintln!("error: {}", diagnostic.format());
        }
    }

    pub(crate) fn list(&self) -> i32 {
        println!("Registered plugin commands:");
        if self.commands.is_empty() {
            println!("  (none)");
        } else {
            for plugin in self.commands.values() {
                println!("  {:<20} {}", plugin.name.0, plugin.summary);
            }
        }
        self.print_diagnostics();
        if self.has_diagnostics() { 2 } else { 0 }
    }

    pub(crate) fn diagnostics_for(&self, name: &str) -> Vec<String> {
        self.diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.command.as_deref() == Some(name))
            .map(Diagnostic::format)
            .collect()
    }

    pub(crate) fn prepare(&self, names: &[String], frozen: bool, offline: bool) -> i32 {
        package::prepare(self, names, frozen || offline, offline)
    }

    pub(crate) fn link(
        &self,
        name: &str,
        project: &Path,
        invocation_cwd: &Path,
        runtime_args: &[String],
    ) -> i32 {
        local::link(self, name, project, invocation_cwd, runtime_args)
    }

    pub(crate) fn unlink(&self, name: &str) -> i32 {
        local::unlink(self, name)
    }
}

pub(crate) fn discover(cwd: &Path, reserved: &BTreeSet<String>) -> Discovery {
    let Some(root) = lykn_cli::util::walk_up_find(cwd, |dir| dir.join("project.json").is_file())
    else {
        return Discovery::default();
    };
    let path = root.join("project.json");
    let mut discovery = Discovery {
        root: Some(root.clone()),
        ..Discovery::default()
    };
    let source = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) => {
            discovery.diagnostics.push(Diagnostic {
                index: None,
                command: None,
                message: format!("cannot read {}: {error}", path.display()),
            });
            return discovery;
        }
    };
    let project: Value = match serde_json::from_str(&source) {
        Ok(project) => project,
        Err(error) => {
            discovery.diagnostics.push(Diagnostic {
                index: None,
                command: None,
                message: format!("cannot parse {}: {error}", path.display()),
            });
            return discovery;
        }
    };
    discovery.project_source = Some(source.into_bytes());
    let Some(lykn) = project.get("lykn") else {
        return discovery;
    };
    let Some(lykn) = lykn.as_object() else {
        discovery.diagnostics.push(Diagnostic {
            index: None,
            command: None,
            message: "lykn metadata must be an object".to_owned(),
        });
        return discovery;
    };
    let Some(namespace) = lykn.get("plugins") else {
        return discovery;
    };
    let Some(namespace) = namespace.as_object() else {
        discovery.diagnostics.push(Diagnostic {
            index: None,
            command: None,
            message: "lykn.plugins must be an object".to_owned(),
        });
        return discovery;
    };
    if let Some(key) = namespace
        .keys()
        .find(|key| !matches!(key.as_str(), "version" | "commands"))
    {
        discovery.diagnostics.push(Diagnostic {
            index: None,
            command: None,
            message: format!("unknown lykn.plugins field {key:?}"),
        });
        return discovery;
    }
    if namespace.get("version").and_then(Value::as_u64) != Some(1) {
        discovery.diagnostics.push(Diagnostic {
            index: None,
            command: None,
            message: "unsupported or missing plugin contract version (expected 1)".to_owned(),
        });
        return discovery;
    }
    let Some(entries) = namespace.get("commands").and_then(Value::as_array) else {
        discovery.diagnostics.push(Diagnostic {
            index: None,
            command: None,
            message: "lykn.plugins.commands must be an array".to_owned(),
        });
        return discovery;
    };

    let mut claims = BTreeMap::<String, usize>::new();
    for entry in entries {
        if let Some(name) = entry.get("name").and_then(Value::as_str)
            && CommandName::parse(name).is_ok()
        {
            *claims.entry(name.to_owned()).or_default() += 1;
        }
    }

    for (index, entry) in entries.iter().enumerate() {
        let claimed_name = entry
            .get("name")
            .and_then(Value::as_str)
            .filter(|name| CommandName::parse(name).is_ok())
            .map(str::to_owned);
        let duplicate_count = claimed_name
            .as_deref()
            .and_then(|name| claims.get(name).copied())
            .unwrap_or_default();
        let parsed = parse_entry(index, entry, &root, project.get("imports"));

        if (duplicate_count > 1 || parsed.is_err())
            && let Some(name) = &claimed_name
        {
            discovery.disabled_names.insert(name.clone());
        }

        match parsed {
            Err(diagnostic) => discovery.diagnostics.push(diagnostic),
            Ok(_plugin) if duplicate_count > 1 => {}
            Ok(plugin) if reserved.contains(&plugin.name.0) => {
                discovery.disabled_names.insert(plugin.name.0.clone());
                discovery.diagnostics.push(invalid(
                    index,
                    Some(plugin.name.0),
                    "name is reserved by a core command or alias",
                ));
            }
            Ok(plugin) => {
                discovery.commands.insert(plugin.name.clone(), plugin);
            }
        }

        if duplicate_count > 1
            && let Some(name) = claimed_name
        {
            discovery.diagnostics.push(invalid(
                index,
                Some(name),
                format!(
                    "duplicate registration name claimed {duplicate_count} times; all claimants are disabled"
                ),
            ));
        }
    }
    discovery
}

fn parse_entry(
    index: usize,
    entry: &Value,
    root: &Path,
    root_imports: Option<&Value>,
) -> Result<PluginCommand, Diagnostic> {
    let object = entry
        .as_object()
        .ok_or_else(|| invalid(index, None, "entry must be an object"))?;
    let command = object
        .get("name")
        .and_then(Value::as_str)
        .map(str::to_owned);
    if let Some(key) = object
        .keys()
        .find(|key| !matches!(key.as_str(), "name" | "summary" | "provider"))
    {
        return Err(invalid(
            index,
            command,
            format!("unknown registration field {key:?}"),
        ));
    }
    let name_text = command
        .clone()
        .ok_or_else(|| invalid(index, None, "name must be a string"))?;
    let name = CommandName::parse(&name_text).map_err(|why| {
        invalid(
            index,
            Some(name_text.clone()),
            format!("invalid name: {why}"),
        )
    })?;
    let summary = object
        .get("summary")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(index, Some(name_text.clone()), "summary must be a string"))?;
    if summary.trim().is_empty() || summary.chars().any(|c| c.is_control()) {
        return Err(invalid(
            index,
            Some(name_text),
            "summary must be non-empty and single-line",
        ));
    }
    let provider = object
        .get("provider")
        .and_then(Value::as_object)
        .ok_or_else(|| invalid(index, Some(name_text.clone()), "provider must be an object"))?;
    let kind = provider
        .get("kind")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            invalid(
                index,
                Some(name_text.clone()),
                "provider kind must be a string",
            )
        })?;
    let provider = match kind {
        "executable" => {
            if let Some(key) = provider
                .keys()
                .find(|key| !matches!(key.as_str(), "kind" | "program" | "args"))
            {
                return Err(invalid(
                    index,
                    Some(name_text),
                    format!("unknown provider field {key:?}"),
                ));
            }
            let program = provider
                .get("program")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    invalid(
                        index,
                        Some(name_text.clone()),
                        "program must be a non-empty string",
                    )
                })?;
            let path = Path::new(program);
            let program = if path.is_absolute() {
                path.to_path_buf()
            } else {
                root.join(path)
            };
            let args = string_array(provider.get("args"), index, &name_text, "provider args")?
                .into_iter()
                .map(OsString::from)
                .collect();
            Provider::Executable { program, args }
        }
        "lykn-project" => {
            if let Some(key) = provider.keys().find(|key| {
                !matches!(
                    key.as_str(),
                    "kind" | "project" | "package" | "entrypoint" | "runtimeArgs" | "buildPolicy"
                )
            }) {
                return Err(invalid(
                    index,
                    Some(name_text),
                    format!("unknown provider field {key:?}"),
                ));
            }
            let project = provider
                .get("project")
                .and_then(Value::as_str)
                .filter(|value| !value.trim().is_empty())
                .ok_or_else(|| {
                    invalid(
                        index,
                        Some(name_text.clone()),
                        "project must be a non-empty path string",
                    )
                })?;
            let package = provider
                .get("package")
                .and_then(Value::as_str)
                .filter(|value| !value.trim().is_empty())
                .ok_or_else(|| {
                    invalid(
                        index,
                        Some(name_text.clone()),
                        "package must be a non-empty string",
                    )
                })?;
            let entrypoint = provider
                .get("entrypoint")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    invalid(
                        index,
                        Some(name_text.clone()),
                        "entrypoint must be a string",
                    )
                })?;
            if entrypoint != "." && clean_relative_export(entrypoint).is_none() {
                return Err(invalid(
                    index,
                    Some(name_text.clone()),
                    "entrypoint must be `.` or a clean `./...` public export key",
                ));
            }
            let runtime_args = string_array(
                provider.get("runtimeArgs"),
                index,
                &name_text,
                "runtimeArgs",
            )?;
            let runtime_args = normalized_runtime_args(&runtime_args)
                .map_err(|message| invalid(index, Some(name_text.clone()), message))?;
            let build_policy = match provider.get("buildPolicy") {
                None => BuildPolicy::AutoBuild,
                Some(Value::String(value)) if value == "existing" => BuildPolicy::Existing,
                Some(Value::String(value)) => {
                    return Err(invalid(
                        index,
                        Some(name_text),
                        format!("unsupported buildPolicy {value:?} (expected \"existing\")"),
                    ));
                }
                Some(_) => {
                    return Err(invalid(
                        index,
                        Some(name_text),
                        "buildPolicy must be the string \"existing\"",
                    ));
                }
            };
            let project = Path::new(project);
            let project = if project.is_absolute() {
                project.to_path_buf()
            } else {
                root.join(project)
            };
            Provider::LyknProject(LyknProjectProvider {
                project,
                package: package.to_owned(),
                entrypoint: entrypoint.to_owned(),
                runtime_args,
                admission: SourceAdmission::Ordinary,
                build_policy,
            })
        }
        "package" => {
            let package = package::parse_provider(provider, root_imports)
                .map_err(|message| invalid(index, Some(name_text.clone()), message))?;
            Provider::Package(package)
        }
        other => {
            return Err(invalid(
                index,
                Some(name_text),
                format!("unsupported provider kind {other:?}"),
            ));
        }
    };
    Ok(PluginCommand {
        name,
        summary: summary.to_owned(),
        provider,
    })
}

fn string_array(
    value: Option<&Value>,
    index: usize,
    command: &str,
    field: &str,
) -> Result<Vec<String>, Diagnostic> {
    match value {
        None => Ok(Vec::new()),
        Some(Value::Array(values)) => values
            .iter()
            .map(|value| value.as_str().map(str::to_owned))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| {
                invalid(
                    index,
                    Some(command.to_owned()),
                    format!("{field} must contain only strings"),
                )
            }),
        Some(_) => Err(invalid(
            index,
            Some(command.to_owned()),
            format!("{field} must be an array of strings"),
        )),
    }
}

#[derive(Args)]
struct RuntimeFlags {
    #[command(flatten)]
    runtime: crate::RunRuntime,
}

#[derive(Parser)]
#[command(
    name = "lykn-plugin-runtime",
    disable_help_flag = true,
    disable_version_flag = true
)]
struct RuntimeFlagsCli {
    #[command(flatten)]
    flags: RuntimeFlags,
}

fn normalized_runtime_args(args: &[String]) -> Result<Vec<OsString>, String> {
    let argv = std::iter::once(OsString::from("lykn-plugin-runtime"))
        .chain(args.iter().map(OsString::from));
    let parsed = RuntimeFlagsCli::try_parse_from(argv).map_err(|error| {
        format!(
            "invalid runtimeArgs: {}",
            error.to_string().replace('\n', " ")
        )
    })?;
    Ok(parsed.flags.runtime.deno_args())
}

fn invalid(index: usize, command: Option<String>, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        index: Some(index),
        command,
        message: message.into(),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PluginContext<'a> {
    version: u8,
    command: &'a str,
    project_root: &'a str,
    invocation_cwd: &'a str,
    lykn_executable: &'a str,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum PluginError {
    #[error("{field} path cannot be represented as absolute UTF-8: {}", path.display())]
    ContextPath { field: &'static str, path: PathBuf },
    #[error("failed to launch plugin command {command}: {source}")]
    Spawn {
        command: String,
        #[source]
        source: io::Error,
    },
    #[error("failed waiting for plugin command {command}: {source}")]
    Wait {
        command: String,
        #[source]
        source: io::Error,
    },
    #[error("plugin command {command}: invalid provider configuration at {}: {message}", path.display())]
    Configuration {
        command: String,
        path: PathBuf,
        message: String,
    },
    #[error("failed to prepare provider for plugin command {command}: {source}")]
    BuildSpawn {
        command: String,
        #[source]
        source: io::Error,
    },
    #[error("failed waiting for provider build for plugin command {command}: {source}")]
    BuildWait {
        command: String,
        #[source]
        source: io::Error,
    },
    #[error("provider build for plugin command {command} exited with {status}")]
    BuildStatus { command: String, status: ExitStatus },
    #[error("package host-tool failure for plugin command {command}: {message}")]
    PackageInfrastructure { command: String, message: String },
}

pub(crate) fn launch(
    plugin: &PluginCommand,
    root: &Path,
    invocation_cwd: &Path,
    lykn_executable: &Path,
    tail: &[OsString],
) -> Result<ExitStatus, PluginError> {
    let root_text = context_path("project root", root)?;
    let cwd_text = context_path("invocation cwd", invocation_cwd)?;
    let executable_text = context_path("lykn executable", lykn_executable)?;
    let context = serde_json::to_string(&PluginContext {
        version: 1,
        command: &plugin.name.0,
        project_root: root_text,
        invocation_cwd: cwd_text,
        lykn_executable: executable_text,
    })
    .map_err(|_| PluginError::ContextPath {
        field: "context JSON",
        path: root.to_path_buf(),
    })?;
    match &plugin.provider {
        Provider::Executable { program, args } => {
            let args = args
                .iter()
                .cloned()
                .chain(tail.iter().cloned())
                .collect::<Vec<_>>();
            let child = Command::new(program)
                .args(&args)
                .current_dir(root)
                .env("LYKN", executable_text)
                .env("LYKN_PLUGIN_CONTEXT", context)
                .spawn()
                .map_err(|source| PluginError::Spawn {
                    command: plugin.name.0.clone(),
                    source,
                })?;
            wait_for_plugin(child, &plugin.name.0)
        }
        Provider::LyknProject(provider) => {
            launch_lykn_project(plugin, provider, root, executable_text, context, tail)
        }
        Provider::Package(provider) => {
            let selected = local::selected(root, &plugin.name.0).map_err(|message| {
                configuration(&plugin.name.0, &root.join(local::STATE_FILE), message)
            })?;
            if let Some(selected) = selected {
                let provider = LyknProjectProvider {
                    project: selected.project,
                    package: provider.package_name().to_owned(),
                    entrypoint: provider.entrypoint().to_owned(),
                    runtime_args: selected
                        .runtime_args
                        .unwrap_or_else(|| provider.source_runtime_args().to_vec()),
                    admission: SourceAdmission::PluginOverride,
                    build_policy: BuildPolicy::AutoBuild,
                };
                launch_lykn_project(plugin, &provider, root, executable_text, context, tail)
            } else {
                package::launch(plugin, provider, root, executable_text, context, tail)
            }
        }
    }
}

fn launch_lykn_project(
    plugin: &PluginCommand,
    provider: &LyknProjectProvider,
    consumer_root: &Path,
    lykn_executable: &str,
    context: String,
    tail: &[OsString],
) -> Result<ExitStatus, PluginError> {
    let provider_root = provider.project.canonicalize().map_err(|error| {
        configuration(
            &plugin.name.0,
            &provider.project,
            format!("cannot resolve project root: {error}"),
        )
    })?;
    let consumer_root = consumer_root.canonicalize().map_err(|error| {
        configuration(
            &plugin.name.0,
            consumer_root,
            format!("cannot resolve consumer root: {error}"),
        )
    })?;
    if provider_root == consumer_root {
        return Err(configuration(
            &plugin.name.0,
            &provider_root,
            "provider project must be separate from the consumer",
        ));
    }
    let config_path = provider_root.join("project.json");
    let config_text = fs::read_to_string(&config_path).map_err(|error| {
        configuration(
            &plugin.name.0,
            &config_path,
            format!("cannot read provider project.json: {error}"),
        )
    })?;
    let config_value: Value = serde_json::from_str(&config_text).map_err(|error| {
        configuration(
            &plugin.name.0,
            &config_path,
            format!("cannot parse provider project.json: {error}"),
        )
    })?;
    let project_config = lykn_cli::config::read_project_config(&config_path).map_err(|error| {
        configuration(
            &plugin.name.0,
            &config_path,
            format!("invalid provider project.json: {error}"),
        )
    })?;
    let (short_name, target_relative, existing_program) = match provider.admission {
        SourceAdmission::Ordinary if provider.build_policy == BuildPolicy::Existing => {
            let installation = lykn_cli::dist::plugin_source_installation(
                &provider_root,
                &project_config,
                &provider.package,
                &provider.entrypoint,
            )
            .map_err(|error| {
                configuration(
                    &plugin.name.0,
                    &provider_root.join("project.json"),
                    error.to_string(),
                )
            })?;
            let package_config_path = installation.package_root.join("deno.json");
            let package_config = lykn_cli::config::read_package_config(&package_config_path)
                .map_err(|error| {
                    configuration(&plugin.name.0, &package_config_path, error.to_string())
                })?;
            let program = lykn_cli::dist::validate_plugin_build_outputs(
                &provider_root,
                &package_config,
                &installation,
            )
            .map_err(|error| {
                configuration(
                    &plugin.name.0,
                    &provider_root.join("target/lykn/build"),
                    error.to_string(),
                )
            })?;
            (installation.short_name, installation.output, Some(program))
        }
        SourceAdmission::Ordinary => {
            let (_, short_name, target) =
                resolve_project_export(plugin, provider, &provider_root, &project_config)?;
            (short_name, target, None)
        }
        SourceAdmission::PluginOverride => {
            let selected = lykn_cli::dist::plugin_source_entrypoint(
                &provider_root,
                &project_config,
                &provider.package,
                &provider.entrypoint,
            )
            .map_err(|error| {
                configuration(
                    &plugin.name.0,
                    &provider_root.join("project.json"),
                    error.to_string(),
                )
            })?;
            (selected.short_name, selected.output, None)
        }
    };
    let lock_args = provider_lock_args(&plugin.name.0, &provider_root, &config_value)?;
    let import_map = provider_overlay_import_map(&plugin.name.0, &provider_root, &config_value)?;

    let built_program = if let Some(program) = existing_program {
        program
    } else {
        let mut build_child = Command::new(lykn_executable)
            .arg("build")
            .current_dir(&provider_root)
            .spawn()
            .map_err(|source| PluginError::BuildSpawn {
                command: plugin.name.0.clone(),
                source,
            })?;
        let build = build_child
            .wait()
            .map_err(|source| PluginError::BuildWait {
                command: plugin.name.0.clone(),
                source,
            })?;
        if !build.success() {
            return Err(PluginError::BuildStatus {
                command: plugin.name.0.clone(),
                status: build,
            });
        }
        let built_program = provider_root
            .join("target/lykn/build")
            .join(short_name)
            .join(target_relative);
        if !built_program.is_file() {
            return Err(configuration(
                &plugin.name.0,
                &built_program,
                "provider build did not produce the selected exported program",
            ));
        }
        built_program
    };

    let mut args = vec![
        OsString::from("run"),
        OsString::from("--config"),
        config_path.into_os_string(),
    ];
    args.extend(lock_args);
    if let Some(import_map) = import_map {
        args.push(OsString::from("--import-map"));
        args.push(import_map.into_os_string());
    }
    args.extend(provider.runtime_args.iter().cloned());
    args.push(built_program.into_os_string());
    args.extend(tail.iter().cloned());
    let child = Command::new("deno")
        .args(&args)
        .current_dir(&consumer_root)
        .env("LYKN", lykn_executable)
        .env("LYKN_PLUGIN_CONTEXT", context)
        .spawn()
        .map_err(|source| PluginError::Spawn {
            command: plugin.name.0.clone(),
            source,
        })?;
    wait_for_plugin(child, &plugin.name.0)
}

fn resolve_project_export(
    plugin: &PluginCommand,
    provider: &LyknProjectProvider,
    provider_root: &Path,
    project_config: &lykn_cli::config::ProjectConfig,
) -> Result<(PathBuf, String, PathBuf), PluginError> {
    let mut selected = None;
    let mut short_names = BTreeSet::new();
    for member in lykn_cli::config::workspace_members(project_config) {
        let member_root = provider_root.join(member);
        let package_path = member_root.join("deno.json");
        let config = lykn_cli::config::read_package_config(&package_path).map_err(|error| {
            configuration(
                &plugin.name.0,
                &package_path,
                format!("cannot read workspace package: {error}"),
            )
        })?;
        let short = lykn_cli::config::short_name(&config.name).to_owned();
        if !safe_component(&short) {
            return Err(configuration(
                &plugin.name.0,
                &package_path,
                format!("unsafe package build name {short:?}"),
            ));
        }
        if !short_names.insert(short.clone()) {
            return Err(configuration(
                &plugin.name.0,
                &package_path,
                format!("duplicate workspace build name {short:?}"),
            ));
        }
        if config.name == provider.package {
            if selected.is_some() {
                return Err(configuration(
                    &plugin.name.0,
                    &package_path,
                    format!("package identity {:?} is ambiguous", provider.package),
                ));
            }
            selected = Some((member_root, config, short));
        }
    }
    let (package_root, package_config, short_name) = selected.ok_or_else(|| {
        configuration(
            &plugin.name.0,
            &provider_root.join("project.json"),
            format!("workspace has no package {:?}", provider.package),
        )
    })?;
    if package_config.lykn.kind == lykn_cli::config::PackageKind::MacroModule {
        return Err(configuration(
            &plugin.name.0,
            &package_root.join("deno.json"),
            "macro-module packages cannot be executable providers",
        ));
    }
    if provider.entrypoint != "." && clean_relative_export(&provider.entrypoint).is_none() {
        return Err(configuration(
            &plugin.name.0,
            &package_root.join("deno.json"),
            format!("invalid public export key {:?}", provider.entrypoint),
        ));
    }
    let export_target = match &package_config.exports {
        Value::String(target) if provider.entrypoint == "." => target.as_str(),
        Value::Object(exports) => exports
            .get(&provider.entrypoint)
            .and_then(Value::as_str)
            .ok_or_else(|| {
                configuration(
                    &plugin.name.0,
                    &package_root.join("deno.json"),
                    format!("no string public export for key {:?}", provider.entrypoint),
                )
            })?,
        _ => {
            return Err(configuration(
                &plugin.name.0,
                &package_root.join("deno.json"),
                "exports must be a string for `.` or an object with exact string exports",
            ));
        }
    };
    if provider.entrypoint != "." && !provider.entrypoint.starts_with("./") {
        return Err(configuration(
            &plugin.name.0,
            &package_root.join("deno.json"),
            format!("invalid public export key {:?}", provider.entrypoint),
        ));
    }
    let relative = clean_relative_export(export_target).ok_or_else(|| {
        configuration(
            &plugin.name.0,
            &package_root.join("deno.json"),
            format!("unsafe export target {export_target:?}"),
        )
    })?;
    let extension = relative
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or_default();
    if !matches!(extension, "lykn" | "lyk" | "js") {
        return Err(configuration(
            &plugin.name.0,
            &package_root.join("deno.json"),
            "export target must end in .lykn, .lyk or .js",
        ));
    }
    let authored = package_root.join(&relative);
    let authored_source = if extension == "js" {
        [
            authored.clone(),
            authored.with_extension("lykn"),
            authored.with_extension("lyk"),
        ]
        .into_iter()
        .find(|candidate| candidate.is_file())
    } else if authored.is_file() {
        Some(authored.clone())
    } else {
        None
    };
    let authored_source = authored_source.ok_or_else(|| {
        configuration(
            &plugin.name.0,
            &authored,
            "export target has no authored source; stale build output is not eligible",
        )
    })?;
    let target_relative = authored_source
        .strip_prefix(&package_root)
        .map_err(|_| {
            configuration(
                &plugin.name.0,
                &authored_source,
                "export target escapes its package root",
            )
        })?
        .with_extension("js");
    Ok((package_root, short_name, target_relative))
}

fn safe_component(value: &str) -> bool {
    let mut components = Path::new(value).components();
    matches!(components.next(), Some(Component::Normal(_))) && components.next().is_none()
}

fn clean_relative_export(value: &str) -> Option<PathBuf> {
    let relative = value.strip_prefix("./")?;
    if relative.contains('\\') {
        return None;
    }
    let path = Path::new(relative);
    (!relative.is_empty()
        && path
            .components()
            .all(|component| matches!(component, Component::Normal(_))))
    .then(|| path.to_path_buf())
}

fn provider_lock_args(
    command: &str,
    root: &Path,
    config: &Value,
) -> Result<Vec<OsString>, PluginError> {
    let lock = config.get("lock");
    let (path, disabled) = match lock {
        None | Some(Value::Bool(true)) => (Some(root.join("deno.lock")), false),
        Some(Value::Bool(false)) => (None, true),
        Some(Value::String(value)) => (Some(resolve_config_path(root, value)), false),
        Some(Value::Object(object)) => {
            if let Some(key) = object
                .keys()
                .find(|key| !matches!(key.as_str(), "path" | "frozen"))
            {
                return Err(configuration(
                    command,
                    &root.join("project.json"),
                    format!("unsupported lock field {key:?}"),
                ));
            }
            let value = object
                .get("path")
                .and_then(Value::as_str)
                .unwrap_or("deno.lock");
            if object.get("path").is_some_and(|path| !path.is_string()) {
                return Err(configuration(
                    command,
                    &root.join("project.json"),
                    "lock.path must be a string",
                ));
            }
            if object
                .get("frozen")
                .is_some_and(|frozen| !frozen.is_boolean())
            {
                return Err(configuration(
                    command,
                    &root.join("project.json"),
                    "lock.frozen must be a boolean",
                ));
            }
            (Some(resolve_config_path(root, value)), false)
        }
        Some(_) => {
            return Err(configuration(
                command,
                &root.join("project.json"),
                "lock must be boolean, string or object",
            ));
        }
    };
    if disabled {
        return Ok(vec![OsString::from("--no-lock")]);
    }
    let path = path.unwrap_or_else(|| root.join("deno.lock"));
    Ok(vec![OsString::from("--lock"), path.into_os_string()])
}

fn resolve_config_path(root: &Path, value: &str) -> PathBuf {
    let path = Path::new(value);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

fn provider_overlay_import_map(
    command: &str,
    root: &Path,
    config: &Value,
) -> Result<Option<PathBuf>, PluginError> {
    let overlay_path = root.join("project.local.json");
    let overlay_text = match fs::read_to_string(&overlay_path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(configuration(
                command,
                &overlay_path,
                format!("cannot read provider overlay: {error}"),
            ));
        }
    };
    let overlay: Value = serde_json::from_str(&overlay_text).map_err(|error| {
        configuration(
            command,
            &overlay_path,
            format!("cannot parse provider overlay: {error}"),
        )
    })?;
    let overlay_object = overlay.as_object().ok_or_else(|| {
        configuration(command, &overlay_path, "provider overlay must be an object")
    })?;
    let local_imports = overlay_object
        .get("imports")
        .map(|imports| {
            imports.as_object().ok_or_else(|| {
                configuration(
                    command,
                    &overlay_path,
                    "provider overlay imports must be an object",
                )
            })
        })
        .transpose()?;
    let Some(local_imports) = local_imports else {
        return Ok(None);
    };
    if local_imports.is_empty() {
        return Ok(None);
    }
    if config.get("importMap").is_some() {
        return Err(configuration(
            command,
            &root.join("project.json"),
            "a nonempty local overlay cannot be combined with project importMap",
        ));
    }
    let mut imports = config
        .get("imports")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    for (key, value) in local_imports {
        if !value.is_string() {
            return Err(configuration(
                command,
                &overlay_path,
                format!("overlay import {key:?} must be a string"),
            ));
        }
        imports.insert(key.clone(), value.clone());
    }
    let mut rebased_imports = serde_json::Map::new();
    for (key, value) in imports {
        let value = value.as_str().ok_or_else(|| {
            configuration(
                command,
                &root.join("project.json"),
                format!("import {key:?} must be a string"),
            )
        })?;
        rebased_imports.insert(
            key,
            Value::String(rebase_import_path(command, value, root)?),
        );
    }
    let mut merged = serde_json::Map::new();
    merged.insert("imports".to_owned(), Value::Object(rebased_imports));
    if let Some(scopes) = config.get("scopes") {
        let scopes = scopes.as_object().ok_or_else(|| {
            configuration(
                command,
                &root.join("project.json"),
                "scopes must be an object",
            )
        })?;
        let mut rebased_scopes = serde_json::Map::new();
        for (scope, entries) in scopes {
            let mut rebased_entries = serde_json::Map::new();
            for (key, value) in entries.as_object().ok_or_else(|| {
                configuration(
                    command,
                    &root.join("project.json"),
                    "scope entries must be objects",
                )
            })? {
                let value = value.as_str().ok_or_else(|| {
                    configuration(
                        command,
                        &root.join("project.json"),
                        format!("scope import {key:?} must be a string"),
                    )
                })?;
                rebased_entries.insert(
                    key.clone(),
                    Value::String(rebase_import_path(command, value, root)?),
                );
            }
            rebased_scopes.insert(
                rebase_import_path(command, scope, root)?,
                Value::Object(rebased_entries),
            );
        }
        merged.insert("scopes".to_owned(), Value::Object(rebased_scopes));
    }
    let output_dir = root.join("target/lykn/plugins");
    fs::create_dir_all(&output_dir).map_err(|error| {
        configuration(
            command,
            &output_dir,
            format!("cannot create provider output directory: {error}"),
        )
    })?;
    let output = output_dir.join("project.import-map.json");
    let text = serde_json::to_vec_pretty(&Value::Object(merged)).map_err(|error| {
        configuration(
            command,
            &output,
            format!("cannot serialize provider import map: {error}"),
        )
    })?;
    fs::write(&output, text).map_err(|error| {
        configuration(
            command,
            &output,
            format!("cannot write provider import map: {error}"),
        )
    })?;
    Ok(Some(output))
}

fn rebase_import_path(command: &str, value: &str, root: &Path) -> Result<String, PluginError> {
    let path = Path::new(value);
    let explicitly_relative = value.starts_with("./") || value.starts_with("../");
    if !explicitly_relative && (path.is_absolute() || has_uri_scheme(value)) {
        return Ok(value.to_owned());
    }
    let trailing = value.ends_with('/');
    let rebased = root.join(value);
    let mut rebased = rebased
        .to_str()
        .ok_or_else(|| {
            configuration(
                command,
                root,
                format!("relative provider path {value:?} cannot be represented as UTF-8"),
            )
        })?
        .to_owned();
    if trailing && !rebased.ends_with('/') {
        rebased.push('/');
    }
    Ok(rebased)
}

fn has_uri_scheme(value: &str) -> bool {
    let Some((scheme, _)) = value.split_once(':') else {
        return false;
    };
    let mut chars = scheme.chars();
    chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '-' | '.'))
}

#[cfg(test)]
mod path_tests {
    use super::*;

    #[test]
    fn relative_paths_with_colons_are_rebased_and_schemes_are_preserved() {
        let root = Path::new("/provider/root");
        assert_eq!(
            rebase_import_path("cmd", "./nested:tool/helper.js", root).unwrap(),
            root.join("./nested:tool/helper.js")
                .to_str()
                .expect("expected native provider path")
        );
        assert_eq!(
            rebase_import_path("cmd", "jsr:@scope/tool", root).unwrap(),
            "jsr:@scope/tool"
        );
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_provider_roots_fail_instead_of_lossy_import_map_paths() {
        use std::os::unix::ffi::OsStringExt;

        let root = PathBuf::from(OsString::from_vec(b"/provider/invalid-\xff".to_vec()));
        let error = rebase_import_path("cmd", "./module.js", &root).unwrap_err();
        assert!(error.to_string().contains("cannot be represented as UTF-8"));
    }
}

fn configuration(command: &str, path: &Path, message: impl Into<String>) -> PluginError {
    PluginError::Configuration {
        command: command.to_owned(),
        path: path.to_path_buf(),
        message: message.into(),
    }
}

fn context_path<'a>(field: &'static str, path: &'a Path) -> Result<&'a str, PluginError> {
    if !path.is_absolute() {
        return Err(PluginError::ContextPath {
            field,
            path: path.to_path_buf(),
        });
    }
    path.to_str().ok_or_else(|| PluginError::ContextPath {
        field,
        path: path.to_path_buf(),
    })
}

fn wait_for_plugin(mut child: Child, command: &str) -> Result<ExitStatus, PluginError> {
    child.wait().map_err(|source| PluginError::Wait {
        command: command.to_owned(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;
    #[cfg(unix)]
    use std::os::unix::ffi::OsStringExt;

    fn project(root: &Path, plugins: &str) {
        fs::create_dir_all(root).unwrap();
        fs::write(
            root.join("project.json"),
            format!(r#"{{"lykn":{{"plugins":{plugins}}}}}"#),
        )
        .unwrap();
    }

    fn registration(name: &str, program: &str) -> String {
        format!(
            r#"{{"name":"{name}","summary":"{name} summary","provider":{{"kind":"executable","program":"{program}","args":["prefix"]}}}}"#
        )
    }

    #[test]
    fn discovers_from_nested_cwd_and_sorts_names() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("consumer");
        project(
            &root,
            &format!(
                r#"{{"version":1,"commands":[{},{}]}}"#,
                registration("zeta", "./z"),
                registration("alpha", "./a")
            ),
        );
        let cwd = root.join("packages/app/deep");
        fs::create_dir_all(&cwd).unwrap();
        let discovery = discover(&cwd, &BTreeSet::new());
        assert_eq!(discovery.root.as_deref(), Some(root.as_path()));
        assert!(matches!(
            &discovery.get("alpha").unwrap().provider,
            Provider::Executable { program, .. } if program == &root.join("a")
        ));
        let metadata = discovery
            .metadata()
            .map(|entry| entry.name)
            .collect::<Vec<_>>();
        assert_eq!(metadata, ["alpha", "zeta"]);
    }

    #[test]
    fn admitted_metadata_reports_each_existing_provider_backend() {
        let temp = tempfile::tempdir().unwrap();
        let imports = serde_json::json!({"dep":"jsr:@example/tool@1.2.3"});
        let rows = [
            serde_json::json!({"name":"exec","summary":"exec","provider":{"kind":"executable","program":"./tool"}}),
            serde_json::json!({"name":"lykn","summary":"lykn","provider":{"kind":"lykn-project","project":"../provider","package":"@example/tool","entrypoint":"./cli"}}),
            serde_json::json!({"name":"package","summary":"package","provider":{"kind":"package","dependency":"dep","entrypoint":"./cli"}}),
        ];
        let commands = rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let plugin = parse_entry(index, row, temp.path(), Some(&imports)).unwrap();
                (plugin.name.clone(), plugin)
            })
            .collect();
        let discovery = Discovery {
            commands,
            ..Discovery::default()
        };
        let backends = discovery
            .metadata()
            .map(|metadata| (metadata.name, metadata.backend))
            .collect::<Vec<_>>();
        assert_eq!(
            backends,
            [
                ("exec", ProviderBackend::Executable),
                ("lykn", ProviderBackend::LyknProject),
                ("package", ProviderBackend::Package),
            ]
        );
        let mut catalogue =
            crate::command_host::CommandCatalogue::from_runtime(crate::Cli::command());
        catalogue.include_project_metadata(&discovery);
        for (name, backend) in [
            ("exec", crate::command_host::CommandBackend::Executable),
            ("lykn", crate::command_host::CommandBackend::LyknProject),
            ("package", crate::command_host::CommandBackend::Package),
        ] {
            let entry = catalogue.entry(name).unwrap();
            assert_eq!(entry.origin, crate::command_host::CommandOrigin::Project);
            assert_eq!(entry.backend, backend);
        }
    }

    #[test]
    fn duplicates_disable_all_and_bad_entries_do_not_block_valid_entries() {
        let temp = tempfile::tempdir().unwrap();
        project(
            temp.path(),
            &format!(
                r#"{{"version":1,"commands":[{},{},{},{{"name":"bad name"}}]}}"#,
                registration("dup", "./one"),
                registration("dup", "./two"),
                registration("valid", "./tool")
            ),
        );
        let discovery = discover(temp.path(), &BTreeSet::new());
        assert!(discovery.get("dup").is_none());
        assert!(discovery.is_disabled("dup"));
        assert!(discovery.get("valid").is_some());
        assert!(discovery.has_diagnostics());
    }

    #[test]
    fn diagnostics_follow_registration_order_and_invalid_claims_are_disabled() {
        let temp = tempfile::tempdir().unwrap();
        let entries = format!(
            r#"[{}, {}, {{"name":"malformed","summary":false,"provider":{{}}}}, {}, {}, {}, {}]"#,
            registration("build", "./core"),
            registration("zeta", "./zeta-one"),
            registration("alpha", "./alpha-one"),
            r#"{"name":"zeta","summary":false,"provider":{}}"#,
            registration("alpha", "./alpha-two"),
            registration("unrelated", "./unrelated")
        );
        project(
            temp.path(),
            &format!(r#"{{"version":1,"commands":{entries}}}"#),
        );
        let reserved = BTreeSet::from(["build".to_owned()]);
        let discovery = discover(temp.path(), &reserved);

        let indexes: Vec<_> = discovery
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.index.unwrap())
            .collect();
        assert_eq!(indexes, [0, 1, 2, 3, 4, 4, 5]);
        assert!(discovery.is_disabled("build"));
        assert!(discovery.is_disabled("zeta"));
        assert!(discovery.is_disabled("alpha"));
        assert!(discovery.is_disabled("malformed"));
        assert!(discovery.get("zeta").is_none());
        assert!(discovery.get("alpha").is_none());
        assert!(discovery.get("unrelated").is_some());
    }

    #[test]
    fn schema_boundary_table_is_isolated_and_keeps_valid_unrelated_commands() {
        let cases = [
            ("missing config", None, false),
            ("missing namespace", Some(r#"{}"#), false),
            ("non-object metadata", Some(r#"{"lykn":"bad"}"#), true),
            (
                "non-object namespace",
                Some(r#"{"lykn":{"plugins":"bad"}}"#),
                true,
            ),
            (
                "unknown namespace field",
                Some(r#"{"lykn":{"plugins":{"version":1,"commands":[],"extra":true}}}"#),
                true,
            ),
            (
                "unsupported version",
                Some(r#"{"lykn":{"plugins":{"version":2,"commands":[]}}}"#),
                true,
            ),
            (
                "non-array commands",
                Some(r#"{"lykn":{"plugins":{"version":1,"commands":{}}}}"#),
                true,
            ),
            (
                "malformed entry and fields",
                Some(
                    r#"{"lykn":{"plugins":{"version":1,"commands":[null,{"name":"bad name","summary":"bad","provider":{}},{"name":"bad-summary","summary":false,"provider":{}},{"name":"bad-provider","summary":"bad","provider":false},{"name":"bad-kind","summary":"bad","provider":{"kind":"lykn-project","program":"tool"}},{"name":"bad-program","summary":"bad","provider":{"kind":"executable","program":""}},{"name":"bad-args","summary":"bad","provider":{"kind":"executable","program":"tool","args":[false]}},{"name":"unknown-entry-field","summary":"bad","provider":{"kind":"executable","program":"tool"},"extra":true},{"name":"unknown-provider-field","summary":"bad","provider":{"kind":"executable","program":"tool","extra":true}}]}}}"#,
                ),
                true,
            ),
        ];
        for (label, source, has_diagnostics) in cases {
            let temp = tempfile::tempdir().unwrap();
            fs::create_dir_all(temp.path()).unwrap();
            if let Some(source) = source {
                fs::write(temp.path().join("project.json"), source).unwrap();
            }
            let discovery = discover(temp.path(), &BTreeSet::new());
            assert_eq!(discovery.has_diagnostics(), has_diagnostics, "case {label}");
            assert!(discovery.commands.is_empty(), "case {label}");
        }

        let temp = tempfile::tempdir().unwrap();
        project(
            temp.path(),
            &format!(
                r#"{{"version":1,"commands":[{},{{"name":"broken","summary":false,"provider":{{}}}}]}}"#,
                registration("valid", "./valid")
            ),
        );
        let discovery = discover(temp.path(), &BTreeSet::new());
        assert!(discovery.get("valid").is_some());
        assert!(discovery.is_disabled("broken"));
    }

    #[test]
    fn reserved_names_are_disabled_and_unknown_version_disables_namespace() {
        let temp = tempfile::tempdir().unwrap();
        project(
            temp.path(),
            &format!(
                r#"{{"version":1,"commands":[{}]}}"#,
                registration("compile", "./tool")
            ),
        );
        let discovery = discover(temp.path(), &BTreeSet::from(["compile".to_owned()]));
        assert!(discovery.get("compile").is_none());
        assert!(discovery.is_disabled("compile"));
        project(temp.path(), r#"{"version":2,"commands":[]}"#);
        assert!(
            discover(temp.path(), &BTreeSet::new())
                .get("compile")
                .is_none()
        );
    }

    #[test]
    fn absent_namespace_is_empty_and_entry_validation_isolated() {
        let temp = tempfile::tempdir().unwrap();
        fs::write(temp.path().join("project.json"), "{}\n").unwrap();
        assert!(!discover(temp.path(), &BTreeSet::new()).has_diagnostics());
        project(
            temp.path(),
            &format!(
                r#"{{"version":1,"commands":[{},{{"name":"bad name","summary":"bad","provider":{{"kind":"executable","program":"tool"}}}},{{"name":"bad-summary","summary":"line\nbreak","provider":{{"kind":"executable","program":"tool"}}}},{{"name":"bad-provider","summary":"bad kind","provider":{{"kind":"lykn-project","program":"tool"}}}},{{"name":"bad-program","summary":"empty","provider":{{"kind":"executable","program":""}}}}]}}"#,
                registration("good", "./good")
            ),
        );
        let discovery = discover(temp.path(), &BTreeSet::new());
        assert!(discovery.get("good").is_some());
        assert_eq!(discovery.diagnostics.len(), 4);
        assert!(matches!(
            &discovery.get("good").unwrap().provider,
            Provider::Executable { program, .. } if program == &temp.path().join("good")
        ));
    }

    #[test]
    fn existing_build_policy_is_opt_in_and_rejects_unknown_values() {
        let temp = tempfile::tempdir().unwrap();
        project(
            temp.path(),
            r#"{"version":1,"commands":[{"name":"legacy","summary":"legacy","provider":{"kind":"lykn-project","project":"../provider","package":"@example/tool","entrypoint":"./cli","runtimeArgs":[]}},{"name":"existing","summary":"existing","provider":{"kind":"lykn-project","project":"../provider","package":"@example/tool","entrypoint":"./cli","runtimeArgs":[],"buildPolicy":"existing"}}]}"#,
        );
        let discovery = discover(temp.path(), &BTreeSet::new());
        assert!(!discovery.has_diagnostics());
        assert!(matches!(
            &discovery.get("legacy").unwrap().provider,
            Provider::LyknProject(provider) if provider.build_policy == BuildPolicy::AutoBuild
        ));
        assert!(matches!(
            &discovery.get("existing").unwrap().provider,
            Provider::LyknProject(provider) if provider.build_policy == BuildPolicy::Existing
        ));

        for policy in ["\"auto\"", "\"EXISTING\"", "true", "null"] {
            project(
                temp.path(),
                &format!(
                    r#"{{"version":1,"commands":[{{"name":"bad","summary":"bad","provider":{{"kind":"lykn-project","project":"../provider","package":"@example/tool","entrypoint":"./cli","buildPolicy":{policy}}}}}]}}"#
                ),
            );
            let bad = discover(temp.path(), &BTreeSet::new());
            assert!(bad.has_diagnostics(), "accepted policy {policy}");
            assert!(
                bad.is_disabled("bad"),
                "policy claim not disabled: {policy}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn unrepresentable_context_path_fails_before_spawn() {
        let path = PathBuf::from(OsString::from_vec(b"/tmp/invalid-\xff".to_vec()));
        assert!(matches!(
            context_path("project root", &path),
            Err(PluginError::ContextPath { .. })
        ));
        let plugin = PluginCommand {
            name: CommandName("probe".to_owned()),
            summary: String::new(),
            provider: Provider::Executable {
                program: PathBuf::from("/this/program/does/not/exist"),
                args: Vec::new(),
            },
        };
        assert!(matches!(
            launch(
                &plugin,
                &path,
                Path::new("/tmp"),
                Path::new("/tmp/lykn"),
                &[]
            ),
            Err(PluginError::ContextPath {
                field: "project root",
                ..
            })
        ));
    }

    #[cfg(unix)]
    #[test]
    fn configured_prefix_and_non_utf8_tail_remain_separate_native_arguments() {
        let plugin = PluginCommand {
            name: CommandName("probe".to_owned()),
            summary: String::new(),
            provider: Provider::Executable {
                program: PathBuf::from("/probe"),
                args: vec![OsString::from("prefix")],
            },
        };
        let tail = [OsString::from_vec(vec![b'x', 0xff])];
        let Provider::Executable { args: prefix, .. } = &plugin.provider else {
            panic!("expected executable")
        };
        let args = prefix
            .iter()
            .cloned()
            .chain(tail.iter().cloned())
            .collect::<Vec<_>>();
        assert_eq!(args.len(), 2);
        assert_eq!(args[0], OsString::from("prefix"));
        assert_eq!(args[1].as_encoded_bytes(), &[b'x', 0xff]);
    }

    #[test]
    fn runtime_flags_are_normalized_and_injection_is_rejected() {
        let normalized = normalized_runtime_args(&[
            "--allow-read=one".to_owned(),
            "--allow-read=two".to_owned(),
            "--deny-write=out".to_owned(),
            "--no-prompt".to_owned(),
            "--cached-only".to_owned(),
            "--frozen=false".to_owned(),
        ])
        .unwrap();
        let rendered = normalized
            .iter()
            .map(|value| value.to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        assert_eq!(
            rendered,
            [
                "--allow-read=one",
                "--allow-read=two",
                "--deny-write=out",
                "--no-prompt",
                "--cached-only",
                "--frozen=false",
            ]
        );
        for invalid in [
            "--config=other.json",
            "--lock=other.lock",
            "--import-map=map.json",
            "-P",
            "-P=permissions.json",
            "--permission-set=permissions.json",
            "--watch",
            "--inspect",
            "--help",
            "--version",
            "program.js",
        ] {
            assert!(
                normalized_runtime_args(&[invalid.to_owned()]).is_err(),
                "accepted forbidden runtime argument {invalid}"
            );
        }
    }

    #[test]
    fn provider_lock_shapes_select_only_provider_paths() {
        let root = Path::new("/provider/root");
        let config = serde_json::json!({});
        assert_eq!(
            provider_lock_args("cmd", root, &config).unwrap(),
            [
                OsString::from("--lock"),
                root.join("deno.lock").into_os_string()
            ]
        );
        assert_eq!(
            provider_lock_args("cmd", root, &serde_json::json!({"lock":false})).unwrap(),
            [OsString::from("--no-lock")]
        );
        assert_eq!(
            provider_lock_args(
                "cmd",
                root,
                &serde_json::json!({"lock":"locks/custom.lock"})
            )
            .unwrap(),
            [
                OsString::from("--lock"),
                root.join("locks/custom.lock").into_os_string()
            ]
        );
        assert_eq!(
            provider_lock_args("cmd", root, &serde_json::json!({"lock":{"frozen":true}})).unwrap(),
            [
                OsString::from("--lock"),
                root.join("deno.lock").into_os_string()
            ]
        );
        assert!(provider_lock_args("cmd", root, &serde_json::json!({"lock":7})).is_err());
        assert!(
            provider_lock_args("cmd", root, &serde_json::json!({"lock":{"path":false}})).is_err()
        );
        assert!(
            provider_lock_args("cmd", root, &serde_json::json!({"lock":{"frozen":"yes"}})).is_err()
        );
    }
}
