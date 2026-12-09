//! Private executable-plugin discovery and process dispatch for the CLI.

use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct CommandName(String);

impl CommandName {
    fn parse(value: &str) -> Result<Self, &'static str> {
        let mut chars = value.chars();
        if !chars.next().is_some_and(|c| c.is_ascii_lowercase())
            || !chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            return Err("must match [a-z][a-z0-9-]*");
        }
        Ok(Self(value.to_owned()))
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ExecutablePlugin {
    name: CommandName,
    summary: String,
    program: PathBuf,
    args: Vec<OsString>,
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
    commands: BTreeMap<CommandName, ExecutablePlugin>,
    diagnostics: Vec<Diagnostic>,
    disabled_names: BTreeSet<String>,
}

impl Discovery {
    pub(crate) fn get(&self, name: &str) -> Option<&ExecutablePlugin> {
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

    pub(crate) fn catalogue_text(&self) -> String {
        let mut text = String::from("\nRegistered plugin commands:\n");
        if self.commands.is_empty() {
            text.push_str("  (none)\n");
        } else {
            for plugin in self.commands.values() {
                text.push_str(&format!("  {:<20} {}\n", plugin.name.0, plugin.summary));
            }
        }
        text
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
        let parsed = parse_entry(index, entry, &root);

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

fn parse_entry(index: usize, entry: &Value, root: &Path) -> Result<ExecutablePlugin, Diagnostic> {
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
    if provider.get("kind").and_then(Value::as_str) != Some("executable") {
        return Err(invalid(
            index,
            Some(name_text),
            "unsupported provider kind (expected executable)",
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
    let program = Path::new(program);
    let program = if program.is_absolute() {
        program.to_path_buf()
    } else {
        root.join(program)
    };
    let args = match provider.get("args") {
        None => Vec::new(),
        Some(Value::Array(args)) => args
            .iter()
            .map(|arg| arg.as_str().map(OsString::from))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| {
                invalid(
                    index,
                    Some(name_text.clone()),
                    "provider args must contain only strings",
                )
            })?,
        Some(_) => {
            return Err(invalid(
                index,
                Some(name_text),
                "provider args must be an array of strings",
            ));
        }
    };
    Ok(ExecutablePlugin {
        name,
        summary: summary.to_owned(),
        program,
        args,
    })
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
}

pub(crate) fn launch(
    plugin: &ExecutablePlugin,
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
    let args = build_args(plugin, tail);
    let child = Command::new(&plugin.program)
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

fn build_args(plugin: &ExecutablePlugin, tail: &[OsString]) -> Vec<OsString> {
    plugin
        .args
        .iter()
        .cloned()
        .chain(tail.iter().cloned())
        .collect()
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
        assert_eq!(discovery.get("alpha").unwrap().program, root.join("a"));
        assert!(
            discovery.catalogue_text().find("alpha").unwrap()
                < discovery.catalogue_text().find("zeta").unwrap()
        );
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
        assert_eq!(
            discovery.get("good").unwrap().program,
            temp.path().join("good")
        );
    }

    #[cfg(unix)]
    #[test]
    fn unrepresentable_context_path_fails_before_spawn() {
        let path = PathBuf::from(OsString::from_vec(b"/tmp/invalid-\xff".to_vec()));
        assert!(matches!(
            context_path("project root", &path),
            Err(PluginError::ContextPath { .. })
        ));
        let plugin = ExecutablePlugin {
            name: CommandName("probe".to_owned()),
            summary: String::new(),
            program: PathBuf::from("/this/program/does/not/exist"),
            args: Vec::new(),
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
        let plugin = ExecutablePlugin {
            name: CommandName("probe".to_owned()),
            summary: String::new(),
            program: PathBuf::from("/probe"),
            args: vec![OsString::from("prefix")],
        };
        let tail = vec![OsString::from_vec(vec![b'x', 0xff])];
        let args = build_args(&plugin, &tail);
        assert_eq!(args.len(), 2);
        assert_eq!(args[0], OsString::from("prefix"));
        assert_eq!(args[1].as_encoded_bytes(), &[b'x', 0xff]);
    }
}
