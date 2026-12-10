//! Strict, consumer-owned local overrides for registered package commands.

use super::{CommandName, Discovery, Provider};
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

pub(super) const STATE_FILE: &str = "lykn.plugins.local.json";
const IGNORE_RULE: &[u8] = b"/lykn.plugins.local.json";
const LOCAL_DIR: &str = "target/lykn/plugins";
const GUARD_FILE: &str = ".local-overrides.guard";

#[derive(Debug, Clone, Serialize)]
struct LocalState {
    version: u8,
    commands: BTreeMap<String, LocalRecord>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LocalRecord {
    project: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    runtime_args: Option<Vec<String>>,
}

impl Default for LocalState {
    fn default() -> Self {
        Self {
            version: 1,
            commands: BTreeMap::new(),
        }
    }
}

impl<'de> Deserialize<'de> for LocalState {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct StateVisitor;

        impl<'de> Visitor<'de> for StateVisitor {
            type Value = LocalState;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a local plugin state object")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'de>,
            {
                let mut version = None;
                let mut commands = None;
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "version" => {
                            if version.is_some() {
                                return Err(serde::de::Error::duplicate_field("version"));
                            }
                            version = Some(map.next_value::<u8>()?);
                        }
                        "commands" => {
                            if commands.is_some() {
                                return Err(serde::de::Error::duplicate_field("commands"));
                            }
                            commands = Some(map.next_value::<UniqueCommands>()?.0);
                        }
                        _ => {
                            return Err(serde::de::Error::unknown_field(
                                &key,
                                &["version", "commands"],
                            ));
                        }
                    }
                }
                Ok(LocalState {
                    version: version.ok_or_else(|| serde::de::Error::missing_field("version"))?,
                    commands: commands
                        .ok_or_else(|| serde::de::Error::missing_field("commands"))?,
                })
            }
        }

        deserializer.deserialize_map(StateVisitor)
    }
}

impl<'de> Deserialize<'de> for LocalRecord {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RecordVisitor;

        impl<'de> Visitor<'de> for RecordVisitor {
            type Value = LocalRecord;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a local provider record object")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'de>,
            {
                let mut project = None;
                let mut runtime_args = None;
                let mut saw_runtime_args = false;
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "project" => {
                            if project.is_some() {
                                return Err(serde::de::Error::duplicate_field("project"));
                            }
                            project = Some(map.next_value::<String>()?);
                        }
                        "runtimeArgs" => {
                            if saw_runtime_args {
                                return Err(serde::de::Error::duplicate_field("runtimeArgs"));
                            }
                            saw_runtime_args = true;
                            runtime_args = Some(map.next_value::<Vec<String>>()?);
                        }
                        _ => {
                            return Err(serde::de::Error::unknown_field(
                                &key,
                                &["project", "runtimeArgs"],
                            ));
                        }
                    }
                }
                Ok(LocalRecord {
                    project: project.ok_or_else(|| serde::de::Error::missing_field("project"))?,
                    runtime_args,
                })
            }
        }

        deserializer.deserialize_map(RecordVisitor)
    }
}

struct UniqueCommands(BTreeMap<String, LocalRecord>);

impl<'de> Deserialize<'de> for UniqueCommands {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CommandsVisitor;

        impl<'de> Visitor<'de> for CommandsVisitor {
            type Value = UniqueCommands;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a map of command names to local provider records")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'de>,
            {
                let mut commands = BTreeMap::new();
                while let Some((name, record)) = map.next_entry::<String, LocalRecord>()? {
                    if commands.insert(name.clone(), record).is_some() {
                        return Err(serde::de::Error::custom(format!(
                            "duplicate local command key {name:?}"
                        )));
                    }
                }
                Ok(UniqueCommands(commands))
            }
        }

        deserializer.deserialize_map(CommandsVisitor)
    }
}

struct StateSnapshot {
    state: LocalState,
    bytes: Option<Vec<u8>>,
}

#[derive(Debug)]
pub(super) struct SelectedOverride {
    pub(super) project: PathBuf,
    pub(super) runtime_args: Option<Vec<OsString>>,
}

pub(super) fn selected(root: &Path, name: &str) -> Result<Option<SelectedOverride>, String> {
    let snapshot = read_state(root)?;
    let Some(record) = snapshot.state.commands.get(name) else {
        return Ok(None);
    };
    verify_git_state(root, true)?;
    require_ignore_rule(root)?;
    let project = PathBuf::from(&record.project)
        .canonicalize()
        .map_err(|error| {
            format!(
                "local provider for {name:?} cannot be resolved at {}: {error}",
                record.project
            )
        })?;
    let consumer = root
        .canonicalize()
        .map_err(|error| format!("cannot resolve consumer root {}: {error}", root.display()))?;
    if project == consumer {
        return Err(format!(
            "local provider for {name:?} resolves to the consumer project"
        ));
    }
    let runtime_args = record
        .runtime_args
        .as_ref()
        .map(|args| validate_runtime_args(args))
        .transpose()?;
    Ok(Some(SelectedOverride {
        project,
        runtime_args,
    }))
}

pub(super) fn link(
    discovery: &Discovery,
    name: &str,
    project_input: &Path,
    invocation_cwd: &Path,
    runtime_args: &[String],
) -> i32 {
    link_result(
        name,
        link_inner(discovery, name, project_input, invocation_cwd, runtime_args),
    )
}

fn link_result(name: &str, result: Result<(), String>) -> i32 {
    match result {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("error: local plugin command {name:?}: {error}");
            2
        }
    }
}

fn link_inner(
    discovery: &Discovery,
    name: &str,
    project_input: &Path,
    invocation_cwd: &Path,
    runtime_args: &[String],
) -> Result<(), String> {
    link_inner_with(
        discovery,
        name,
        project_input,
        invocation_cwd,
        runtime_args,
        git,
        atomic_replace,
    )
}

fn link_inner_with<G, S>(
    discovery: &Discovery,
    name: &str,
    project_input: &Path,
    invocation_cwd: &Path,
    runtime_args: &[String],
    mut run_git: G,
    write_state: S,
) -> Result<(), String>
where
    G: FnMut(&Path, &[&str]) -> Result<GitOutput, String>,
    S: FnOnce(&Path, &[u8], &str) -> Result<(), String>,
{
    CommandName::parse(name).map_err(|message| format!("invalid command name: {message}"))?;
    let root = discovery
        .root
        .as_deref()
        .ok_or_else(|| "link requires a consumer project.json workspace".to_owned())?;
    let plugin = discovery
        .get(name)
        .ok_or_else(|| format!("unknown or disabled plugin command {name:?}"))?;
    let Provider::Package(package) = &plugin.provider else {
        return Err(format!("plugin command {name:?} is not a package provider"));
    };
    if !runtime_args.is_empty() {
        validate_runtime_args(runtime_args)?;
    }
    let caller_path = if project_input.is_absolute() {
        project_input.to_path_buf()
    } else {
        invocation_cwd.join(project_input)
    };
    let provider_root = caller_path.canonicalize().map_err(|error| {
        format!(
            "cannot resolve provider project {}: {error}",
            caller_path.display()
        )
    })?;
    let consumer_root = root
        .canonicalize()
        .map_err(|error| format!("cannot resolve consumer root {}: {error}", root.display()))?;
    if provider_root == consumer_root {
        return Err("provider project must be separate from the consumer".to_owned());
    }
    let provider_text = provider_root
        .to_str()
        .ok_or_else(|| "provider project path is not valid UTF-8 and cannot be stored".to_owned())?
        .to_owned();
    let provider_project = provider_root.join("project.json");
    let provider_config = lykn_cli::config::read_project_config(&provider_project)
        .map_err(|error| format!("invalid provider project.json: {error}"))?;
    lykn_cli::dist::plugin_source_entrypoint(
        &provider_root,
        &provider_config,
        package.package_name(),
        package.entrypoint(),
    )
    .map_err(|error| format!("local provider is not an admitted plugin source: {error}"))?;

    let project_bytes = fs::read(root.join("project.json"))
        .map_err(|error| format!("cannot read consumer project.json: {error}"))?;
    if discovery.project_source.as_deref() != Some(project_bytes.as_slice()) {
        return Err("consumer project.json changed during plugin discovery".to_owned());
    }
    let state_snapshot = read_state(root)?;
    let initial_state_bytes = state_snapshot.bytes.clone();
    let ignore_path = root.join(".gitignore");
    let ignore_snapshot = read_optional_regular_file(&ignore_path, ".gitignore")?;
    let next_ignore = append_ignore_rule(ignore_snapshot.as_deref());
    let mut next_state = state_snapshot.state.clone();

    ensure_mutation_inputs_unchanged(
        root,
        &project_bytes,
        state_snapshot.bytes.as_deref(),
        ignore_snapshot.as_deref(),
    )?;
    verify_git_state_with(root, false, &mut run_git)?;
    let guard_path = acquire_guard(root)?;
    let _guard = guard_path;
    ensure_mutation_inputs_unchanged(
        root,
        &project_bytes,
        initial_state_bytes.as_deref(),
        ignore_snapshot.as_deref(),
    )?;

    if next_ignore.as_deref() != ignore_snapshot.as_deref() {
        atomic_replace(
            &ignore_path,
            next_ignore.as_deref().unwrap_or_default(),
            "ignore file",
        )?;
    }
    require_ignore_rule(root)?;

    ensure_project_unchanged(root, &project_bytes)?;
    if read_state(root)?.bytes != initial_state_bytes {
        return Err("local plugin state changed while linking".to_owned());
    }
    let written_ignore = read_optional_regular_file(&ignore_path, ".gitignore")?;
    if written_ignore.as_deref() != next_ignore.as_deref() {
        return Err("consumer .gitignore changed while linking".to_owned());
    }
    next_state.commands.insert(
        name.to_owned(),
        LocalRecord {
            project: provider_text,
            runtime_args: if runtime_args.is_empty() {
                None
            } else {
                Some(runtime_args.to_vec())
            },
        },
    );
    let bytes = encode_state(&next_state)?;
    write_state(&root.join(STATE_FILE), &bytes, "local state")
}

pub(super) fn unlink(discovery: &Discovery, name: &str) -> i32 {
    match unlink_inner(discovery, name) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("error: local plugin command {name:?}: {error}");
            2
        }
    }
}

fn unlink_inner(discovery: &Discovery, name: &str) -> Result<(), String> {
    CommandName::parse(name).map_err(|message| format!("invalid command name: {message}"))?;
    let root = discovery
        .root
        .as_deref()
        .ok_or_else(|| "unlink requires a consumer project.json workspace".to_owned())?;
    let mut snapshot = read_state(root)?;
    if !snapshot.state.commands.contains_key(name) {
        return Ok(());
    }
    verify_git_state(root, false)?;
    let project_bytes = fs::read(root.join("project.json"))
        .map_err(|error| format!("cannot read consumer project.json: {error}"))?;
    if discovery.project_source.as_deref() != Some(project_bytes.as_slice()) {
        return Err("consumer project.json changed during plugin discovery".to_owned());
    }
    let guard_path = acquire_guard(root)?;
    let _guard = guard_path;
    ensure_project_state_unchanged(root, &project_bytes, snapshot.bytes.as_deref())?;
    verify_git_state(root, false)?;
    snapshot.state.commands.remove(name);
    atomic_replace(
        &root.join(STATE_FILE),
        &encode_state(&snapshot.state)?,
        "local state",
    )
}

fn validate_runtime_args(args: &[String]) -> Result<Vec<OsString>, String> {
    let parsed = super::normalized_runtime_args(args)?;
    if parsed.iter().any(|arg| arg == OsStr::new("--frozen=false")) {
        return Err(
            "runtime arguments may not weaken frozen package resolution with --frozen=false"
                .to_owned(),
        );
    }
    Ok(parsed)
}

fn read_state(root: &Path) -> Result<StateSnapshot, String> {
    let path = root.join(STATE_FILE);
    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(StateSnapshot {
                state: LocalState::default(),
                bytes: None,
            });
        }
        Err(error) => return Err(format!("cannot inspect {}: {error}", path.display())),
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(format!(
            "{} must be a regular non-symlink file",
            path.display()
        ));
    }
    let bytes =
        fs::read(&path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let state: LocalState = serde_json::from_slice(&bytes)
        .map_err(|error| format!("malformed {}: {error}", path.display()))?;
    if state.version != 1 {
        return Err(format!(
            "{} has unsupported version {}; expected 1",
            path.display(),
            state.version
        ));
    }
    for (name, record) in &state.commands {
        CommandName::parse(name)
            .map_err(|message| format!("invalid local command key {name:?}: {message}"))?;
        if record.project.trim().is_empty() || !Path::new(&record.project).is_absolute() {
            return Err(format!(
                "local provider path for {name:?} must be a non-empty absolute path"
            ));
        }
    }
    Ok(StateSnapshot {
        state,
        bytes: Some(bytes),
    })
}

fn encode_state(state: &LocalState) -> Result<Vec<u8>, String> {
    let mut bytes = serde_json::to_vec_pretty(state)
        .map_err(|error| format!("cannot encode local plugin state: {error}"))?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn read_optional_regular_file(path: &Path, label: &str) -> Result<Option<Vec<u8>>, String> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "cannot inspect {label} {}: {error}",
                path.display()
            ));
        }
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(format!(
            "{label} {} must be a regular non-symlink file",
            path.display()
        ));
    }
    fs::read(path)
        .map(Some)
        .map_err(|error| format!("cannot read {label} {}: {error}", path.display()))
}

fn append_ignore_rule(existing: Option<&[u8]>) -> Option<Vec<u8>> {
    let mut bytes = existing.unwrap_or_default().to_vec();
    let without_final_newlines = bytes.strip_suffix(b"\n").unwrap_or(&bytes);
    let last_line = without_final_newlines
        .rsplit(|byte| *byte == b'\n')
        .next()
        .unwrap_or_default();
    if last_line == IGNORE_RULE {
        return existing.map(ToOwned::to_owned);
    }
    if !bytes.is_empty() && !bytes.ends_with(b"\n") {
        bytes.push(b'\n');
    }
    bytes.extend_from_slice(IGNORE_RULE);
    bytes.push(b'\n');
    Some(bytes)
}

fn require_ignore_rule(root: &Path) -> Result<(), String> {
    if has_git_indicators(root) {
        return check_ignore(root);
    }
    let path = root.join(".gitignore");
    let bytes = read_optional_regular_file(&path, ".gitignore")?
        .ok_or_else(|| "consumer .gitignore is missing the local-state ignore rule".to_owned())?;
    let trimmed = bytes.strip_suffix(b"\n").unwrap_or(&bytes);
    let last = trimmed
        .rsplit(|byte| *byte == b'\n')
        .next()
        .unwrap_or_default();
    if last != IGNORE_RULE {
        return Err("consumer .gitignore must end with /lykn.plugins.local.json".to_owned());
    }
    Ok(())
}

fn ensure_project_state_unchanged(
    root: &Path,
    project_bytes: &[u8],
    state_bytes: Option<&[u8]>,
) -> Result<(), String> {
    ensure_project_unchanged(root, project_bytes)?;
    if read_state(root)?.bytes.as_deref() != state_bytes {
        return Err("local plugin state changed while preparing the mutation".to_owned());
    }
    Ok(())
}

fn ensure_mutation_inputs_unchanged(
    root: &Path,
    project_bytes: &[u8],
    state_bytes: Option<&[u8]>,
    ignore_bytes: Option<&[u8]>,
) -> Result<(), String> {
    ensure_project_unchanged(root, project_bytes)?;
    if read_state(root)?.bytes.as_deref() != state_bytes {
        return Err("local plugin state changed while preparing the mutation".to_owned());
    }
    if read_optional_regular_file(&root.join(".gitignore"), ".gitignore")?.as_deref()
        != ignore_bytes
    {
        return Err("consumer .gitignore changed while preparing the mutation".to_owned());
    }
    Ok(())
}

fn ensure_project_unchanged(root: &Path, expected: &[u8]) -> Result<(), String> {
    let current = fs::read(root.join("project.json"))
        .map_err(|error| format!("cannot recheck consumer project.json: {error}"))?;
    if current != expected {
        return Err("consumer project.json changed while preparing the mutation".to_owned());
    }
    Ok(())
}

fn has_git_indicators(root: &Path) -> bool {
    if [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_COMMON_DIR",
        "GIT_INDEX_FILE",
    ]
    .iter()
    .any(|name| std::env::var_os(name).is_some())
    {
        return true;
    }
    let mut current = Some(root);
    while let Some(directory) = current {
        match fs::symlink_metadata(directory.join(".git")) {
            Ok(_) => return true,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => return true,
        }
        current = directory.parent();
    }
    false
}

fn verify_git_state(root: &Path, require_ignored: bool) -> Result<(), String> {
    verify_git_state_with(root, require_ignored, git)
}

fn verify_git_state_with<G>(
    root: &Path,
    require_ignored: bool,
    mut run_git: G,
) -> Result<(), String>
where
    G: FnMut(&Path, &[&str]) -> Result<GitOutput, String>,
{
    if !has_git_indicators(root) {
        return Ok(());
    }
    let inside = run_git(root, &["rev-parse", "--is-inside-work-tree"])?;
    if inside.stdout.as_slice() != b"true\n" && inside.stdout.as_slice() != b"true\r\n" {
        return Err("Git context was detected but the root is not a verified worktree".to_owned());
    }
    let tracked = run_git(root, &["ls-files", "-z", "--", STATE_FILE])?;
    if !tracked.stdout.is_empty() {
        return Err(format!(
            "{} is tracked by Git; refusing local override use or mutation",
            STATE_FILE
        ));
    }
    if require_ignored {
        check_ignore(root)?;
    }
    Ok(())
}

struct GitOutput {
    stdout: Vec<u8>,
}

fn git(root: &Path, args: &[&str]) -> Result<GitOutput, String> {
    let output = Command::new("git")
        .arg("--no-optional-locks")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|error| format!("cannot run read-only Git verification: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "read-only Git verification {:?} failed with {}",
            args, output.status
        ));
    }
    Ok(GitOutput {
        stdout: output.stdout,
    })
}

fn check_ignore(root: &Path) -> Result<(), String> {
    let output = Command::new("git")
        .arg("--no-optional-locks")
        .arg("-C")
        .arg(root)
        .args(["check-ignore", "-q", "--", STATE_FILE])
        .output()
        .map_err(|error| format!("cannot run read-only Git ignore verification: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "Git does not effectively ignore {} (status {})",
            STATE_FILE, output.status
        ))
    }
}

fn acquire_guard(root: &Path) -> Result<OwnedGuard, String> {
    let directory = root.join(LOCAL_DIR);
    super::package::ensure_local_state_directory(root, &directory)?;
    let path = directory.join(GUARD_FILE);
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|error| {
            format!(
                "cannot acquire local override guard {}: {error}",
                path.display()
            )
        })?;
    Ok(OwnedGuard { path, file })
}

struct OwnedGuard {
    path: PathBuf,
    file: File,
}

impl Drop for OwnedGuard {
    fn drop(&mut self) {
        let _ = self.file.sync_all();
        let _ = fs::remove_file(&self.path);
    }
}

fn atomic_replace(target: &Path, bytes: &[u8], label: &str) -> Result<(), String> {
    atomic_replace_with_sync(target, bytes, label, |parent| parent.sync_all())
}

fn atomic_replace_with_sync(
    target: &Path,
    bytes: &[u8],
    label: &str,
    sync_directory: impl FnOnce(&File) -> io::Result<()>,
) -> Result<(), String> {
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let parent = target
        .parent()
        .ok_or_else(|| format!("{label} path {} has no parent", target.display()))?;
    let name = target
        .file_name()
        .ok_or_else(|| format!("{label} path {} has no filename", target.display()))?
        .to_string_lossy();
    let temporary = parent.join(format!(
        ".{name}.{}.{}.tmp",
        std::process::id(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    atomic_replace_at_temporary(target, bytes, label, &temporary, sync_directory)
}

fn atomic_replace_at_temporary(
    target: &Path,
    bytes: &[u8],
    label: &str,
    temporary: &Path,
    sync_directory: impl FnOnce(&File) -> io::Result<()>,
) -> Result<(), String> {
    let parent = target
        .parent()
        .ok_or_else(|| format!("{label} path {} has no parent", target.display()))?;
    let parent_dir = File::open(parent).map_err(|error| {
        format!(
            "cannot open {label} parent {} before rename: {error}",
            parent.display()
        )
    })?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temporary)
        .map_err(|error| {
            format!(
                "cannot create owned {label} temporary {}: {error}",
                temporary.display()
            )
        })?;
    let mut cleanup = OwnedTemporary(Some(temporary.to_path_buf()));
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(|error| {
            format!(
                "cannot write {label} temporary {}: {error}",
                temporary.display()
            )
        })?;
    fs::rename(temporary, target).map_err(|error| {
        format!(
            "cannot atomically replace {label} {}: {error}",
            target.display()
        )
    })?;
    cleanup.0 = None;
    sync_directory(&parent_dir).map_err(|error| {
        format!(
            "COMMITTED {label} {}; parent-directory durability is unconfirmed: {error}",
            target.display()
        )
    })?;
    Ok(())
}

struct OwnedTemporary(Option<PathBuf>);

impl Drop for OwnedTemporary {
    fn drop(&mut self) {
        if let Some(path) = self.0.take() {
            let _ = fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::collections::BTreeSet;

    fn link_fixture(root: &Path) -> (PathBuf, PathBuf, Discovery) {
        let consumer = root.join("consumer");
        let provider = root.join("provider");
        let package = provider.join("packages/local-tool");
        fs::create_dir_all(&consumer).unwrap();
        fs::create_dir_all(&package).unwrap();
        fs::write(
            consumer.join("project.json"),
            serde_json::to_vec(&serde_json::json!({
                "workspace": ["./packages/consumer"],
                "imports": {"local-tool": "jsr:@example/local-tool@0.1.0"},
                "lykn": {"plugins": {"version": 1, "commands": [{
                    "name": "local-tool",
                    "summary": "Local test provider",
                    "provider": {"kind": "package", "dependency": "local-tool", "entrypoint": ".", "runtimeArgs": []}
                }]}}
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            provider.join("project.json"),
            br#"{"workspace":["./packages/local-tool"]}"#,
        )
        .unwrap();
        fs::write(
            package.join("deno.json"),
            br#"{"name":"@example/local-tool","version":"0.2.0","exports":{".":"./main.lykn"},"lykn":{"kind":"tooling","plugin":{"version":1,"entrypoints":["."],"assets":[]}}}"#,
        )
        .unwrap();
        fs::write(
            package.join("main.lykn"),
            "(console:log \"POSTCOMMIT_PROVIDER_OK\")\n",
        )
        .unwrap();
        let discovery = super::super::discover(&consumer, &BTreeSet::new());
        (consumer, provider, discovery)
    }

    #[test]
    fn link_private_git_runner_skips_non_git_and_fails_closed_before_mutation() {
        let temp = tempfile::tempdir().unwrap();
        let (consumer, _provider, discovery) = link_fixture(temp.path());
        let calls = Cell::new(0usize);
        let result = link_inner_with(
            &discovery,
            "local-tool",
            Path::new("../provider"),
            &consumer,
            &[],
            |_, _| {
                calls.set(calls.get() + 1);
                Err("unexpected Git invocation".to_owned())
            },
            atomic_replace,
        );
        assert!(result.is_ok());
        assert_eq!(calls.get(), 0, "ordinary non-Git link called Git");
        assert!(consumer.join(STATE_FILE).is_file());

        let temp = tempfile::tempdir().unwrap();
        let (consumer, _provider, discovery) = link_fixture(temp.path());
        fs::create_dir(consumer.join(".git")).unwrap();
        fs::write(consumer.join(".gitignore"), b"target\n").unwrap();
        let original_ignore = fs::read(consumer.join(".gitignore")).unwrap();
        let calls = Cell::new(0usize);
        let result = link_inner_with(
            &discovery,
            "local-tool",
            Path::new("../provider"),
            &consumer,
            &[],
            |_, _| {
                calls.set(calls.get() + 1);
                Err("cannot run read-only Git verification: simulated unavailable Git".to_owned())
            },
            atomic_replace,
        );
        let message = result.unwrap_err();
        assert_eq!(link_result("local-tool", Err(message.clone())), 2);
        assert_eq!(calls.get(), 1);
        assert!(message.contains("unavailable Git"));
        assert!(!message.contains("PRIVATE_CONTEXT_VALUE"));
        assert!(!consumer.join(STATE_FILE).exists());
        assert_eq!(
            fs::read(consumer.join(".gitignore")).unwrap(),
            original_ignore
        );
    }

    #[test]
    fn detected_git_nonzero_verification_fails_closed_before_mutation() {
        let temp = tempfile::tempdir().unwrap();
        let (consumer, _provider, discovery) = link_fixture(temp.path());
        fs::create_dir(consumer.join(".git")).unwrap();
        let result = link_inner_with(
            &discovery,
            "local-tool",
            Path::new("../provider"),
            &consumer,
            &[],
            |_, _| {
                Ok(GitOutput {
                    stdout: b"false\n".to_vec(),
                })
            },
            atomic_replace,
        );
        let message = result.unwrap_err();
        assert!(message.contains("not a verified worktree"));
        assert_eq!(link_result("local-tool", Err(message)), 2);
        assert!(!consumer.join(STATE_FILE).exists());
    }

    #[test]
    fn link_handler_reports_committed_sync_failure_and_new_selection_runs() {
        let temp = tempfile::tempdir().unwrap();
        let (consumer, provider, discovery) = link_fixture(temp.path());
        let result = link_inner_with(
            &discovery,
            "local-tool",
            Path::new("../provider"),
            &consumer,
            &[],
            git,
            |target, bytes, label| {
                atomic_replace_with_sync(target, bytes, label, |_| {
                    Err(io::Error::other("injected parent sync failure"))
                })
            },
        );
        let message = result.unwrap_err();
        assert!(message.contains("COMMITTED local state"));
        assert!(message.contains("durability is unconfirmed"));
        assert!(message.contains(&consumer.join(STATE_FILE).display().to_string()));
        assert_eq!(link_result("local-tool", Err(message)), 2);

        let selected = selected(&consumer, "local-tool").unwrap().unwrap();
        assert_eq!(selected.project, provider.canonicalize().unwrap());
        lykn_cli::dist::build_project(&selected.project).unwrap();
        let entrypoint = selected
            .project
            .join("target/lykn/build/local-tool/main.js");
        let output = Command::new("deno")
            .args(["run", "--no-prompt", "--quiet"])
            .arg(entrypoint)
            .current_dir(&selected.project)
            .output()
            .expect("Deno runtime is available for the local provider test");
        assert!(
            output.status.success(),
            "newly committed provider failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("POSTCOMMIT_PROVIDER_OK"));
    }

    #[test]
    fn post_rename_sync_failure_reports_committed_and_keeps_new_state() {
        let temp = tempfile::tempdir().unwrap();
        let target = temp.path().join(STATE_FILE);
        fs::write(&target, br#"{"version":1,"commands":{}}"#).unwrap();
        let mut commands = BTreeMap::new();
        commands.insert(
            "local-tool".to_owned(),
            LocalRecord {
                project: "/provider".to_owned(),
                runtime_args: None,
            },
        );
        let new_state = encode_state(&LocalState {
            version: 1,
            commands,
        })
        .unwrap();

        let error = atomic_replace_with_sync(&target, &new_state, "local state", |_| {
            Err(io::Error::other("injected directory sync failure"))
        })
        .unwrap_err();

        assert!(error.contains("COMMITTED local state"));
        assert!(error.contains(&target.display().to_string()));
        assert!(error.contains("durability is unconfirmed"));
        assert_eq!(fs::read(&target).unwrap(), new_state);
        assert!(
            read_state(temp.path())
                .unwrap()
                .state
                .commands
                .contains_key("local-tool")
        );
        assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
    }

    #[test]
    fn temporary_collision_preserves_preexisting_bytes() {
        let temp = tempfile::tempdir().unwrap();
        let target = temp.path().join(STATE_FILE);
        let temporary = temp.path().join(".lykn.plugins.local.json.collision.tmp");
        fs::write(&target, b"old state").unwrap();
        fs::write(&temporary, b"unknown temporary owner").unwrap();

        assert!(
            atomic_replace_at_temporary(
                &target,
                b"new state",
                "local state",
                &temporary,
                |parent| parent.sync_all(),
            )
            .is_err()
        );
        assert_eq!(fs::read(&target).unwrap(), b"old state");
        assert_eq!(fs::read(&temporary).unwrap(), b"unknown temporary owner");
    }

    #[cfg(unix)]
    #[test]
    fn temporary_symlink_collision_preserves_link_and_target() {
        use std::os::unix::fs::symlink;

        let temp = tempfile::tempdir().unwrap();
        let target = temp.path().join(STATE_FILE);
        let temporary = temp.path().join(".lykn.plugins.local.json.symlink.tmp");
        let outside = temp.path().join("outside");
        fs::write(&target, b"old state").unwrap();
        fs::write(&outside, b"keep outside").unwrap();
        symlink(&outside, &temporary).unwrap();

        assert!(
            atomic_replace_at_temporary(
                &target,
                b"new state",
                "local state",
                &temporary,
                |parent| parent.sync_all(),
            )
            .is_err()
        );
        assert_eq!(fs::read(&target).unwrap(), b"old state");
        assert_eq!(fs::read(&outside).unwrap(), b"keep outside");
        assert!(
            fs::symlink_metadata(&temporary)
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }

    #[test]
    fn guard_collision_preserves_preexisting_output() {
        let temp = tempfile::tempdir().unwrap();
        let plugins_dir = temp.path().join(LOCAL_DIR);
        fs::create_dir_all(&plugins_dir).unwrap();
        let guard = plugins_dir.join(GUARD_FILE);
        fs::write(&guard, b"owned by another process").unwrap();

        assert!(acquire_guard(temp.path()).is_err());
        assert_eq!(fs::read(&guard).unwrap(), b"owned by another process");
    }

    #[cfg(unix)]
    #[test]
    fn guard_symlink_collision_is_not_removed() {
        use std::os::unix::fs::symlink;

        let temp = tempfile::tempdir().unwrap();
        let plugins_dir = temp.path().join(LOCAL_DIR);
        fs::create_dir_all(&plugins_dir).unwrap();
        let target = temp.path().join("guard-target");
        fs::write(&target, b"keep target").unwrap();
        let guard = plugins_dir.join(GUARD_FILE);
        symlink(&target, &guard).unwrap();

        assert!(acquire_guard(temp.path()).is_err());
        assert!(
            fs::symlink_metadata(&guard)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read(&target).unwrap(), b"keep target");
    }
}
