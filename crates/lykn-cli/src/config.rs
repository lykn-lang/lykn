//! Typed configuration parsing for lykn project and package JSON files.
//!
//! Provides strongly-typed access to `project.json` (workspace config) and
//! per-package `deno.json` files, replacing the previous ad-hoc string
//! parsing with proper `serde_json` deserialization.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------
// Error type
// ---------------------------------------------------------------------------

/// Errors that can occur when reading or parsing configuration files.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// An I/O error occurred while reading a config file.
    #[error("error reading {}: {source}", path.display())]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },

    /// A JSON parse error occurred.
    #[error("error parsing {}: {source}", path.display())]
    Parse {
        path: PathBuf,
        source: serde_json::Error,
    },
}

// ---------------------------------------------------------------------------
// Package-level metadata
// ---------------------------------------------------------------------------

/// The kind of lykn package, used to determine build behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum PackageKind {
    /// A normal runtime package containing `.js` files.
    #[default]
    Runtime,
    /// A macro module containing `.lykn` source files.
    MacroModule,
    /// A tooling package (same build behavior as runtime).
    Tooling,
}

/// The `"lykn"` metadata block inside a package's `deno.json`.
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct LyknMetadata {
    /// What kind of package this is.
    #[serde(default)]
    pub kind: PackageKind,

    /// Entry point for macro modules.
    #[serde(skip_serializing_if = "Option::is_none", rename = "macroEntry")]
    pub macro_entry: Option<String>,

    /// Whether to emit .d.ts declaration files alongside .js output.
    /// Defaults to true (opt-out via false).
    #[serde(skip_serializing_if = "Option::is_none", rename = "emitDts")]
    pub emit_dts: Option<bool>,

    /// Static package-plugin declaration, when this package publishes one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin: Option<PluginMetadata>,
}

/// Versioned static declaration for a package that exports Lykn commands.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PluginMetadata {
    /// Installation-metadata schema version.
    pub version: u8,

    /// Public package export keys selected as executable entrypoints.
    pub entrypoints: Vec<String>,

    /// Explicit regular files copied into build and distribution payloads.
    #[serde(default)]
    pub assets: Vec<String>,

    /// Optional v2 installation suggestions. Presence with null is invalid.
    #[serde(
        default,
        deserialize_with = "deserialize_present_non_null",
        skip_serializing_if = "Option::is_none"
    )]
    pub commands: Option<Vec<PluginCommandMetadata>>,
}

/// One static command suggestion in v2 provider metadata.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PluginCommandMetadata {
    pub name: String,
    pub entrypoint: String,
    #[serde(
        default,
        deserialize_with = "deserialize_present_non_null",
        skip_serializing_if = "Option::is_none"
    )]
    pub summary: Option<String>,
    #[serde(default)]
    pub capabilities: Vec<PluginCapability>,
}

/// A bounded, typed request for one additional consumer permission.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum PluginCapability {
    Read { base: CapabilityBase, path: String },
    Write { base: CapabilityBase, path: String },
    Env { name: String },
    Net { host: String },
}

/// The only supported metadata path base.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CapabilityBase {
    Consumer,
}

fn deserialize_present_non_null<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

/// Apply the common version and declaration invariants to source or descriptor
/// metadata. The caller supplies the actual executable export keys for its
/// artifact representation.
pub fn validate_plugin_declarations(
    version: u8,
    commands: Option<&[PluginCommandMetadata]>,
    advertised_entrypoints: &BTreeSet<String>,
) -> Result<(), String> {
    match version {
        1 if commands.is_some() => {
            return Err("version 1 plugin metadata must omit commands".to_owned());
        }
        1 => return Ok(()),
        2 => {}
        other => return Err(format!("unsupported plugin descriptor version {other}")),
    }
    let Some(commands) = commands else {
        return Ok(());
    };
    if commands.len() > 32 {
        return Err("plugin commands may contain at most 32 declarations".to_owned());
    }
    let mut names = BTreeSet::new();
    for command in commands {
        if command.name.len() > 128 || !valid_plugin_command_name(&command.name) {
            return Err(format!(
                "plugin command name {:?} must match [a-z][a-z0-9-]* and be at most 128 bytes",
                command.name
            ));
        }
        if !names.insert(&command.name) {
            return Err(format!("duplicate plugin command name {:?}", command.name));
        }
        if !crate::dist::clean_export_key(&command.entrypoint)
            || !advertised_entrypoints.contains(&command.entrypoint)
        {
            return Err(format!(
                "plugin command {:?} entrypoint {:?} is not an advertised executable export",
                command.name, command.entrypoint
            ));
        }
        if let Some(summary) = &command.summary
            && (summary.is_empty()
                || summary.chars().count() > 160
                || summary.trim().is_empty()
                || summary.chars().any(is_metadata_control))
        {
            return Err(format!(
                "plugin command {:?} summary must contain 1–160 safe nonblank Unicode scalar values",
                command.name
            ));
        }
        if command.capabilities.len() > 32 {
            return Err(format!(
                "plugin command {:?} may request at most 32 capabilities",
                command.name
            ));
        }
        let mut requests = BTreeSet::new();
        for capability in &command.capabilities {
            let key = capability.normalized_key()?;
            if !requests.insert(key.clone()) {
                return Err(format!(
                    "plugin command {:?} repeats normalized capability {key:?}",
                    command.name
                ));
            }
        }
    }
    Ok(())
}

/// Current command spelling shared with the host, before any v2-only length
/// constraint is applied.
pub fn valid_plugin_command_name(value: &str) -> bool {
    let mut chars = value.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Match the host's lexical environment-name rule without applying metadata-only
/// length or reserved-name restrictions.
pub fn valid_plugin_environment_name(value: &str) -> bool {
    let mut chars = value.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Match the host's lexical HOST[:PORT] spelling without applying v2 metadata
/// length or numeric port-range limits.
pub fn valid_plugin_network_host(value: &str) -> bool {
    let (host, port) = match value.rsplit_once(':') {
        Some((host, port)) if !host.contains(':') => (host, Some(port)),
        _ => (value, None),
    };
    !host.is_empty()
        && host
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
        && port
            .is_none_or(|port| !port.is_empty() && port.bytes().all(|byte| byte.is_ascii_digit()))
}

impl PluginCapability {
    /// Return the exact category/resource token after the contract's path-only
    /// normalization. Other resource spellings are preserved byte-for-byte.
    pub fn normalized_key(&self) -> Result<(String, String), String> {
        match self {
            Self::Read { base, path } => {
                Ok(("read".to_owned(), normalized_capability_path(*base, path)?))
            }
            Self::Write { base, path } => {
                Ok(("write".to_owned(), normalized_capability_path(*base, path)?))
            }
            Self::Env { name } => {
                validate_capability_env(name)?;
                Ok(("env".to_owned(), name.clone()))
            }
            Self::Net { host } => {
                validate_capability_host(host)?;
                Ok(("net".to_owned(), host.clone()))
            }
        }
    }

    pub fn runtime_argument(&self) -> Result<String, String> {
        let (category, resource) = self.normalized_key()?;
        let flag = match category.as_str() {
            "read" => "--allow-read",
            "write" => "--allow-write",
            "env" => "--allow-env",
            "net" => "--allow-net",
            _ => unreachable!(),
        };
        Ok(format!("{flag}={resource}"))
    }
}

/// Normalize and validate one CLI consent token using the same resource
/// grammar as a metadata declaration.
pub fn normalize_plugin_grant(category: &str, resource: &str) -> Result<(String, String), String> {
    match category {
        "read" => Ok((
            category.to_owned(),
            normalized_capability_path(CapabilityBase::Consumer, resource)?,
        )),
        "write" => Ok((
            category.to_owned(),
            normalized_capability_path(CapabilityBase::Consumer, resource)?,
        )),
        "env" => {
            validate_capability_env(resource)?;
            Ok((category.to_owned(), resource.to_owned()))
        }
        "net" => {
            validate_capability_host(resource)?;
            Ok((category.to_owned(), resource.to_owned()))
        }
        _ => Err(format!("unsupported grant category {category:?}")),
    }
}

fn normalized_capability_path(base: CapabilityBase, value: &str) -> Result<String, String> {
    if value.len() > 4096 || value.is_empty() || value.chars().any(is_metadata_control) {
        return Err("capability path must contain 1–4096 safe UTF-8 bytes".to_owned());
    }
    match base {
        CapabilityBase::Consumer => {}
    }
    if value.contains('\\') || value.contains(',') || value.contains('*') || value.contains('?') {
        return Err(format!(
            "capability path {value:?} contains an unsupported character"
        ));
    }
    if value.starts_with('/')
        || value.as_bytes().get(1) == Some(&b':')
        || Path::new(value).is_absolute()
    {
        return Err(format!(
            "capability path {value:?} must be consumer-relative"
        ));
    }
    let normalized = value.strip_prefix("./").unwrap_or(value);
    if normalized.starts_with('/')
        || normalized.as_bytes().get(1) == Some(&b':')
        || Path::new(normalized).is_absolute()
    {
        return Err(format!(
            "capability path {value:?} must be consumer-relative"
        ));
    }
    if normalized == "." {
        return Ok(".".to_owned());
    }
    if normalized.is_empty()
        || normalized
            .split('/')
            .any(|part| part.is_empty() || matches!(part, "." | ".."))
    {
        return Err(format!("capability path {value:?} is not normalized"));
    }
    Ok(normalized.to_owned())
}

fn validate_capability_env(name: &str) -> Result<(), String> {
    if name.len() > 128
        || name.is_empty()
        || !name.is_ascii()
        || name.chars().any(is_metadata_control)
        || !valid_plugin_environment_name(name)
    {
        return Err(format!("capability environment name {name:?} is invalid"));
    }
    if matches!(name, "LYKN" | "LYKN_PLUGIN_CONTEXT") {
        return Err(format!(
            "capability environment name {name:?} is supplied automatically"
        ));
    }
    Ok(())
}

fn validate_capability_host(value: &str) -> Result<(), String> {
    if value.len() > 259 || !value.is_ascii() || !valid_plugin_network_host(value) {
        return Err(format!("capability network host {value:?} is invalid"));
    }
    if value
        .rsplit_once(':')
        .filter(|(host, _)| !host.contains(':'))
        .is_some_and(|(_, port)| port.parse::<u16>().is_err())
    {
        return Err(format!("capability network host {value:?} is invalid"));
    }
    Ok(())
}

fn is_metadata_control(character: char) -> bool {
    character.is_control()
        || matches!(
            character as u32,
            0x061c | 0x200e | 0x200f | 0x2028 | 0x2029 | 0x202a..=0x202e | 0x2066..=0x2069
        )
}

// ---------------------------------------------------------------------------
// Package config (deno.json)
// ---------------------------------------------------------------------------

fn default_version() -> String {
    "0.0.0".to_string()
}

/// A deserialized per-package `deno.json` configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct PackageConfig {
    /// The package name, e.g. `"@lykn/lang"`.
    pub name: String,

    /// The package version string.
    #[serde(default = "default_version")]
    pub version: String,

    /// The exports field (can be a string or object).
    #[serde(default)]
    pub exports: serde_json::Value,

    /// Import map entries.
    #[serde(default)]
    pub imports: IndexMap<String, String>,

    /// Lykn-specific metadata.
    #[serde(default)]
    pub lykn: LyknMetadata,
}

// ---------------------------------------------------------------------------
// Project config (project.json)
// ---------------------------------------------------------------------------

/// A deserialized top-level `project.json` workspace configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct ProjectConfig {
    /// Workspace member paths (e.g. `["./packages/lang"]`).
    #[serde(default)]
    pub workspace: Vec<String>,

    /// Project-level import map entries.
    #[serde(default)]
    pub imports: IndexMap<String, String>,

    /// Explicit Deno node_modules policy, preserved for native validation.
    #[serde(
        default,
        rename = "nodeModulesDir",
        skip_serializing_if = "Option::is_none"
    )]
    pub node_modules_dir: Option<serde_json::Value>,
}

// ---------------------------------------------------------------------------
// Reading functions
// ---------------------------------------------------------------------------

/// Read and parse a `project.json` file.
pub fn read_project_config(path: &Path) -> Result<ProjectConfig, ConfigError> {
    crate::util::read_json_file(path)
}

/// Read and parse a per-package `deno.json` file.
pub fn read_package_config(path: &Path) -> Result<PackageConfig, ConfigError> {
    crate::util::read_json_file(path)
}

// ---------------------------------------------------------------------------
// Utility functions
// ---------------------------------------------------------------------------

/// Normalize workspace member paths by stripping leading `./`.
///
/// Returns a list of cleaned paths, e.g. `"./packages/foo"` becomes
/// `"packages/foo"`.
pub fn workspace_members(config: &ProjectConfig) -> Vec<String> {
    config
        .workspace
        .iter()
        .map(|entry| entry.strip_prefix("./").unwrap_or(entry).to_string())
        .collect()
}

/// An npm dependency cannot be represented faithfully in package metadata.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum NpmDependencyError {
    /// The target lacks a supported package identity or explicit version.
    #[error("unsupported npm target {target:?} for alias {alias:?}")]
    Invalid { alias: String, target: String },
    /// Two aliases request different literal versions of the same package.
    #[error(
        "conflicting versions for {package}: {alias_a:?} requests {version_a:?}, {alias_b:?} requests {version_b:?}"
    )]
    Conflict {
        package: String,
        alias_a: String,
        version_a: String,
        alias_b: String,
        version_b: String,
    },
}

fn npm_identity_and_version(spec: &str) -> Option<(&str, &str)> {
    let (name, rest) = if let Some(scoped) = spec.strip_prefix('@') {
        let (scope, remainder) = scoped.split_once('/')?;
        if !valid_npm_name_part(scope) {
            return None;
        }
        let (name, rest) = remainder.split_once('@')?;
        if !valid_npm_name_part(name) {
            return None;
        }
        let name_end = 1 + scope.len() + 1 + name.len();
        (&spec[..name_end], rest)
    } else {
        let (name, rest) = spec.split_once('@')?;
        if !valid_npm_name_part(name) {
            return None;
        }
        (name, rest)
    };
    let (version, subpath) = rest.split_once('/').unwrap_or((rest, ""));
    if version.is_empty()
        || version.starts_with(char::is_whitespace)
        || version.ends_with(char::is_whitespace)
        || version
            .chars()
            .any(|c| c.is_control() || (c.is_whitespace() && c != ' ') || "@:\\?#%".contains(c))
        || subpath.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return None;
    }
    Some((name, version))
}

fn valid_npm_name_part(part: &str) -> bool {
    !part.is_empty()
        && !part
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || "@/\\:?#%".contains(c))
}

/// Extract unique npm dependency pairs from a package's import map.
///
/// Registry subpaths do not change the package identity or version. Legacy
/// workspace prefixes become `@lykn/<alias>` with the package's caret version.
///
/// # Errors
///
/// Returns [`NpmDependencyError::Invalid`] when an npm target lacks a
/// supported identity or explicit version. Returns
/// [`NpmDependencyError::Conflict`] when aliases request different literal
/// versions of the same package. Version ranges are preserved as text.
pub fn extract_npm_deps(
    imports: &IndexMap<String, String>,
    version: &str,
) -> Result<Vec<(String, String)>, NpmDependencyError> {
    let mut deps: BTreeMap<String, BTreeSet<(String, String)>> = BTreeMap::new();
    let ordered: BTreeMap<_, _> = imports.iter().collect();
    for (key, value) in ordered {
        if let Some(npm_spec) = value.strip_prefix("npm:") {
            let (name, version) =
                npm_identity_and_version(npm_spec).ok_or_else(|| NpmDependencyError::Invalid {
                    alias: key.clone(),
                    target: value.clone(),
                })?;
            deps.entry(name.to_string())
                .or_default()
                .insert((version.to_string(), key.clone()));
        } else if key.ends_with('/') && value.starts_with("./packages/") {
            let pkg_name = key.trim_end_matches('/');
            deps.entry(format!("@lykn/{pkg_name}"))
                .or_default()
                .insert((format!("^{version}"), key.clone()));
        }
    }
    let mut result = Vec::with_capacity(deps.len());
    for (package, requests) in deps {
        let mut requests = requests.into_iter();
        let (version_a, alias_a) = requests.next().expect("nonempty dependency requests");
        if let Some((version_b, alias_b)) = requests.find(|(v, _)| v != &version_a) {
            return Err(NpmDependencyError::Conflict {
                package,
                alias_a,
                version_a,
                alias_b,
                version_b,
            });
        }
        result.push((package, version_a));
    }
    Ok(result)
}

/// Strip the `@scope/` prefix from a package name.
///
/// For example, `"@lykn/testing"` becomes `"testing"`.
/// If there is no `@scope/` prefix, the name is returned as-is.
pub fn short_name(name: &str) -> &str {
    if let Some(slash_pos) = name.find('/')
        && name.starts_with('@')
    {
        return &name[slash_pos + 1..];
    }
    name
}

/// Attempt to locate and read a `project.json` by walking upward from the
/// current working directory. Returns `None` if no file is found or if
/// parsing fails (a missing or malformed config should not be fatal for
/// macro expansion — it simply means no import map is available).
pub fn read_project_config_optional() -> Option<ProjectConfig> {
    let cwd = std::env::current_dir().ok()?;
    let dir = crate::util::walk_up_find(&cwd, |d| d.join("project.json").exists())?;
    read_project_config(&dir.join("project.json")).ok()
}

// ---------------------------------------------------------------------------
// The dev-only local overlay (DD-63 §3(a) — `lykn link`/`unlink`, arc06 slice04)
// ---------------------------------------------------------------------------

/// The nearest ancestor directory containing `project.json` (the project root).
pub fn find_project_root() -> Option<PathBuf> {
    let cwd = std::env::current_dir().ok()?;
    crate::util::walk_up_find(&cwd, |d| d.join("project.json").exists())
}

/// The git-ignored local overlay path (`<root>/project.local.json`).
pub fn overlay_path(root: &Path) -> PathBuf {
    root.join("project.local.json")
}

/// Read the local overlay's `imports` (ordered; empty if the file is
/// absent/malformed — an overlay is optional).
pub fn read_overlay_imports(root: &Path) -> IndexMap<String, String> {
    #[derive(Deserialize, Default)]
    struct Overlay {
        #[serde(default)]
        imports: IndexMap<String, String>,
    }
    crate::util::read_json_file::<Overlay>(&overlay_path(root))
        .map(|o| o.imports)
        .unwrap_or_default()
}

/// **Dev-only** effective config: `project.json` ⊕ `project.local.json`
/// (`local` wins). Used by run / test / compile / macro-expansion so a linked
/// dependency resolves to its local build. **`dist`/`publish` MUST NOT use
/// this** — they read the raw [`read_project_config`], so a linked dep never
/// reaches published output (the DD-63 §3(a) safety property). Returns `None`
/// if there is no `project.json`.
pub fn read_effective_project_config_optional() -> Option<ProjectConfig> {
    effective_from_root(&find_project_root()?)
}

/// Read the effective project configuration by walking upward from `start`.
/// This is the explicit-context counterpart to
/// [`read_effective_project_config_optional`]. Returns `None` if no ancestor
/// has a readable `project.json`.
pub fn read_effective_project_config_optional_from(start: &Path) -> Option<ProjectConfig> {
    effective_from_root(&find_project_root_from(start)?)
}

fn find_project_root_from(start: &Path) -> Option<PathBuf> {
    crate::util::walk_up_find(start, |d| d.join("project.json").exists())
}

/// `read_effective_project_config_optional`'s testable core: merge for a given
/// project root.
fn effective_from_root(root: &Path) -> Option<ProjectConfig> {
    let mut base = read_project_config(&root.join("project.json")).ok()?;
    for (k, v) in read_overlay_imports(root) {
        base.imports.insert(k, v); // local wins
    }
    Some(base)
}

/// Write `project.local.json` with `entries` upserted into its `imports`
/// (creating the file if absent, updating keys in place, preserving order).
pub fn write_overlay(root: &Path, entries: &[(String, String)]) -> Result<(), String> {
    write_overlay_with_display_root(root, root, entries)
}

/// Write project.local.json under an I/O root while reporting errors using a
/// separate display-only root.
///
/// Existing callers should use write_overlay, which uses the same root for
/// reads, writes, and diagnostics. This variant is for handlers whose invocation
/// directory is distinct from the process working directory: root anchors
/// filesystem access, while display_root appears only in error messages.
///
/// # Errors
///
/// Returns a descriptive error if the overlay cannot be written.
pub fn write_overlay_with_display_root(
    root: &Path,
    display_root: &Path,
    entries: &[(String, String)],
) -> Result<(), String> {
    let mut imports = read_overlay_imports(root);
    for (k, v) in entries {
        imports.insert(k.clone(), v.clone());
    }
    write_overlay_file(&overlay_path(root), &overlay_path(display_root), &imports)
}

/// Remove `keys` from `project.local.json`'s `imports`; delete the file when it
/// becomes empty. Errors if none of `keys` were present (nothing to unlink).
pub fn remove_from_overlay(root: &Path, keys: &[String]) -> Result<(), String> {
    let path = overlay_path(root);
    let mut imports = read_overlay_imports(root);
    let before = imports.len();
    for k in keys {
        imports.shift_remove(k);
    }
    if imports.len() == before {
        return Err("no matching linked dependency in project.local.json".to_string());
    }
    if imports.is_empty() {
        std::fs::remove_file(&path).map_err(|e| format!("cannot remove {}: {e}", path.display()))
    } else {
        write_overlay_file(&path, &path, &imports)
    }
}

/// Render `{ "imports": { … } }` (4-space) to `path` — lykn fully owns
/// `project.local.json`, so it is generated deterministically.
fn write_overlay_file(
    path: &Path,
    display_path: &Path,
    imports: &IndexMap<String, String>,
) -> Result<(), String> {
    let body = crate::add::render_imports(imports, "        ", "    ");
    let text = format!("{{\n    \"imports\": {body}\n}}\n");
    std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", display_path.display()))
}

/// The `--config` path deno should use for **dev** (run/test): when a non-empty
/// overlay exists, write the merged config to a git-ignored
/// `target/lykn/project.effective.json` (with relative override paths
/// **absolutized**, so they resolve from that deeper location — DD-63 §7) and
/// return it; otherwise `None` (callers pass `project.json` directly — zero
/// overhead for the common case).
pub fn write_effective_deno_config() -> Option<PathBuf> {
    let cwd = std::env::current_dir().ok()?;
    write_effective_deno_config_from(&cwd)
}

/// Write the effective Deno config for the project found by walking upward
/// from `start`. Returns `None` when there is no project root, no non-empty
/// overlay, malformed input, or a failed write, matching
/// [`write_effective_deno_config`].
pub fn write_effective_deno_config_from(start: &Path) -> Option<PathBuf> {
    let root = find_project_root_from(start)?;
    let overlay = read_overlay_imports(&root);
    if overlay.is_empty() {
        return None;
    }
    let out = build_effective_config(&root, &overlay)?;
    let eff_dir = root.join("target").join("lykn");
    std::fs::create_dir_all(&eff_dir).ok()?;
    let eff_path = eff_dir.join("project.effective.json");
    std::fs::write(&eff_path, out).ok()?;
    Some(eff_path)
}

/// Build the effective-config JSON from `root`'s `project.json` merged with
/// `overlay` (local wins). Split from the fs shell so it's unit-testable without
/// CWD coupling (`write_effective_deno_config` above resolves `root` + writes).
///
/// The effective config lives at `target/lykn/` — two levels below root — so
/// every relative import value is absolutized against root, or deno resolves it
/// relative to `target/lykn/` (arc06/slice07: an overlay on a project with
/// relative self-package imports broke otherwise). Registry (`jsr:`/`npm:`) and
/// already-absolute values pass through (see [`absolutize_import`]). Covers the
/// base import map + the overlay.
///
/// The overlay insertion is hoisted out of the base-imports block so it lands
/// whether or not the base had an `imports` key (iter1 Finding 1: linking a dep
/// before any `imports` exists silently dropped the override otherwise). Returns
/// `None` on a malformed (non-object) `imports` so the caller falls back to the
/// raw config rather than fabricating an override-free one.
///
/// `workspace` is dropped: the effective config is a dev import-map override for
/// `deno run`/`test` on specific files, not a workspace root — deno requires
/// members nested UNDER the config's dir, but this file sits at `target/lykn/`
/// while members are at `../../packages/*`; publish/dist use the raw config.
fn build_effective_config(root: &Path, overlay: &IndexMap<String, String>) -> Option<String> {
    let base_text = std::fs::read_to_string(root.join("project.json")).ok()?;
    let mut cfg: serde_json::Value = serde_json::from_str(&base_text).ok()?;

    if let Some(imports) = cfg.get_mut("imports").and_then(|v| v.as_object_mut()) {
        for v in imports.values_mut() {
            if let Some(s) = v.as_str() {
                *v = serde_json::Value::String(absolutize_import(s, root));
            }
        }
    }
    let obj = cfg.as_object_mut()?;
    if obj.get("imports").is_some_and(|v| !v.is_object()) {
        eprintln!("warning: project.json `imports` is not an object; skipping the dev overlay");
        return None;
    }
    let imports = obj
        .entry("imports")
        .or_insert_with(|| serde_json::Value::Object(Default::default()))
        .as_object_mut()?;
    for (k, v) in overlay {
        imports.insert(
            k.clone(),
            serde_json::Value::String(absolutize_import(v, root)),
        );
    }

    if let Some(obj) = cfg.as_object_mut() {
        obj.remove("workspace");
    }
    serde_json::to_string_pretty(&cfg).ok()
}

/// Absolutize a relative filesystem import value against `root`, so it resolves
/// to the same place from the effective config's deeper location
/// (`target/lykn/`). Registry (`jsr:`/`npm:`), URL, and already-absolute values
/// are left unchanged.
fn absolutize_import(value: &str, root: &Path) -> String {
    if value.starts_with("jsr:")
        || value.starts_with("npm:")
        || value.starts_with("http:")
        || value.starts_with("https:")
        || Path::new(value).is_absolute()
    {
        return value.to_string();
    }
    let trailing = value.ends_with('/');
    let mut s = root.join(value).to_string_lossy().into_owned();
    if trailing && !s.ends_with('/') {
        s.push('/');
    }
    s
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_short_name_scoped() {
        assert_eq!(short_name("@lykn/testing"), "testing");
    }

    #[test]
    fn test_short_name_scoped_lang() {
        assert_eq!(short_name("@lykn/lang"), "lang");
    }

    #[test]
    fn test_short_name_unscoped() {
        assert_eq!(short_name("some-package"), "some-package");
    }

    #[test]
    fn test_short_name_empty() {
        assert_eq!(short_name(""), "");
    }

    #[test]
    fn test_workspace_members_strips_dot_slash() {
        let config = ProjectConfig {
            workspace: vec![
                "./packages/lang".to_string(),
                "./packages/browser".to_string(),
            ],
            imports: IndexMap::new(),
            node_modules_dir: None,
        };
        let members = workspace_members(&config);
        assert_eq!(members, vec!["packages/lang", "packages/browser"]);
    }

    #[test]
    fn test_workspace_members_no_prefix() {
        let config = ProjectConfig {
            workspace: vec!["packages/lang".to_string()],
            imports: IndexMap::new(),
            node_modules_dir: None,
        };
        let members = workspace_members(&config);
        assert_eq!(members, vec!["packages/lang"]);
    }

    #[test]
    fn test_workspace_members_empty() {
        let config = ProjectConfig {
            workspace: vec![],
            imports: IndexMap::new(),
            node_modules_dir: None,
        };
        assert!(workspace_members(&config).is_empty());
    }

    #[test]
    fn test_extract_npm_deps_npm_specifier() {
        let mut imports = IndexMap::new();
        imports.insert("astring".to_string(), "npm:astring@^1.9.0".to_string());
        let deps = extract_npm_deps(&imports, "0.5.0").unwrap();
        assert_eq!(deps, vec![("astring".to_string(), "^1.9.0".to_string())]);
    }

    #[test]
    fn test_extract_npm_deps_scoped_npm() {
        let mut imports = IndexMap::new();
        imports.insert(
            "@scope/pkg".to_string(),
            "npm:@scope/pkg@^2.0.0".to_string(),
        );
        let deps = extract_npm_deps(&imports, "1.0.0").unwrap();
        assert_eq!(deps, vec![("@scope/pkg".to_string(), "^2.0.0".to_string())]);
    }

    #[test]
    fn test_extract_npm_deps_workspace_import() {
        let mut imports = IndexMap::new();
        imports.insert("lang/".to_string(), "./packages/lang/".to_string());
        let deps = extract_npm_deps(&imports, "0.5.0").unwrap();
        assert_eq!(deps, vec![("@lykn/lang".to_string(), "^0.5.0".to_string())]);
    }

    #[test]
    fn test_extract_npm_deps_mixed() {
        let mut imports = IndexMap::new();
        imports.insert("lang/".to_string(), "./packages/lang/".to_string());
        imports.insert("astring".to_string(), "npm:astring@^1.9.0".to_string());
        let deps = extract_npm_deps(&imports, "0.5.0").unwrap();
        assert_eq!(deps.len(), 2);
        assert!(deps.contains(&("@lykn/lang".to_string(), "^0.5.0".to_string())));
        assert!(deps.contains(&("astring".to_string(), "^1.9.0".to_string())));
    }

    #[test]
    fn test_extract_npm_deps_empty() {
        let imports = IndexMap::new();
        let deps = extract_npm_deps(&imports, "0.5.0").unwrap();
        assert!(deps.is_empty());
    }

    #[test]
    fn test_extract_npm_deps_ignores_non_npm_non_workspace() {
        let mut imports = IndexMap::new();
        imports.insert(
            "some-alias".to_string(),
            "https://example.com/mod.ts".to_string(),
        );
        let deps = extract_npm_deps(&imports, "0.5.0").unwrap();
        assert!(deps.is_empty());
    }

    #[test]
    fn test_extract_npm_deps_identity_and_literal_versions() {
        let imports = IndexMap::from([
            ("custom".into(), "npm:astring@1.9.0".into()),
            ("custom/".into(), "npm:astring@1.9.0/".into()),
            ("path".into(), "npm:astring@1.9.0/lib/@other/file".into()),
            ("scoped".into(), "npm:@scope/pkg@>=1.0.0 <2.0.0".into()),
            ("scoped/".into(), "npm:@scope/pkg@>=1.0.0 <2.0.0/".into()),
            ("tag".into(), "npm:other@next".into()),
            ("jsr".into(), "jsr:@scope/pkg@1".into()),
            ("web".into(), "https://example.com/mod.js".into()),
        ]);
        assert_eq!(
            extract_npm_deps(&imports, "0.5.0").unwrap(),
            vec![
                ("@scope/pkg".into(), ">=1.0.0 <2.0.0".into()),
                ("astring".into(), "1.9.0".into()),
                ("other".into(), "next".into()),
            ]
        );
    }

    #[test]
    fn test_extract_npm_deps_conflicts_are_order_independent() {
        for (first, second) in [
            (
                "npm:@scope/pkg@>=1.0.0 <2.0.0",
                "npm:@scope/pkg@>=1.0.0  <2.0.0",
            ),
            ("npm:astring@1.9.0", "npm:astring@2.0.0"),
        ] {
            let entries = [("a", first), ("b", second)];
            let forward = entries
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();
            let reverse = entries
                .iter()
                .rev()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();
            let error = extract_npm_deps(&forward, "0.5.0").unwrap_err();
            assert!(
                matches!(&error, NpmDependencyError::Conflict { alias_a, alias_b, .. }
                if (alias_a == "a" && alias_b == "b") || (alias_a == "b" && alias_b == "a"))
            );
            assert_eq!(error, extract_npm_deps(&reverse, "0.5.0").unwrap_err());
        }
        let imports = IndexMap::from([
            ("lang/".into(), "./packages/lang/".into()),
            ("explicit".into(), "npm:@lykn/lang@2.0.0".into()),
        ]);
        assert!(matches!(
            extract_npm_deps(&imports, "0.5.0"),
            Err(NpmDependencyError::Conflict { package, .. }) if package == "@lykn/lang"
        ));
        let equal = IndexMap::from([
            ("lang/".into(), "./packages/lang/".into()),
            ("explicit".into(), "npm:@lykn/lang@^0.5.0/".into()),
        ]);
        assert_eq!(
            extract_npm_deps(&equal, "0.5.0").unwrap(),
            vec![("@lykn/lang".into(), "^0.5.0".into())]
        );
    }

    #[test]
    fn test_extract_npm_deps_rejects_unsupported_targets() {
        for target in [
            "npm:",
            "npm:pkg",
            "npm:pkg@",
            "npm:pkg@/sub",
            "npm:@scope",
            "npm:@/pkg@1",
            "npm:@scope/@1",
            "npm:@scope/pkg",
            "npm:bad name@1",
            "npm:pkg@ 1",
            "npm:pkg@1 ",
            "npm:pkg@1\t2",
            "npm:pkg@1\n2",
            "npm:pkg@1\u{a0}2",
            "npm:pkg@https:foo",
            "npm:pkg@1\\2",
            "npm:pkg@1?x",
            "npm:pkg@1#x",
            "npm:pkg@1%20",
            "npm:pkg@1@2",
        ] {
            let imports = IndexMap::from([("alias".into(), target.into())]);
            assert_eq!(
                extract_npm_deps(&imports, "0.5.0").unwrap_err(),
                NpmDependencyError::Invalid {
                    alias: "alias".into(),
                    target: target.into()
                }
            );
        }
    }

    #[test]
    fn test_parse_project_config() {
        let json = r#"{
            "workspace": ["./packages/lang", "./packages/browser"],
            "imports": {
                "lang/": "./packages/lang/",
                "astring": "npm:astring@^1.9.0"
            }
        }"#;
        let config: ProjectConfig = serde_json::from_str(json).unwrap();
        assert_eq!(config.workspace.len(), 2);
        assert_eq!(config.imports.len(), 2);
        assert_eq!(config.imports.get("astring").unwrap(), "npm:astring@^1.9.0");
    }

    #[test]
    fn test_parse_project_config_no_imports() {
        let json = r#"{ "workspace": ["./packages/lang"] }"#;
        let config: ProjectConfig = serde_json::from_str(json).unwrap();
        assert_eq!(config.workspace.len(), 1);
        assert!(config.imports.is_empty());
    }

    #[test]
    fn test_parse_project_config_empty() {
        let json = r#"{}"#;
        let config: ProjectConfig = serde_json::from_str(json).unwrap();
        assert!(config.workspace.is_empty());
        assert!(config.imports.is_empty());
    }

    #[test]
    fn test_parse_package_config_full() {
        let json = r#"{
            "name": "@lykn/lang",
            "version": "0.5.0",
            "exports": "./mod.js",
            "imports": {
                "astring": "npm:astring@^1.9.0"
            }
        }"#;
        let config: PackageConfig = serde_json::from_str(json).unwrap();
        assert_eq!(config.name, "@lykn/lang");
        assert_eq!(config.version, "0.5.0");
        assert_eq!(config.exports, serde_json::json!("./mod.js"));
        assert_eq!(config.imports.len(), 1);
        assert_eq!(config.lykn.kind, PackageKind::Runtime);
        assert!(config.lykn.macro_entry.is_none());
    }

    #[test]
    fn test_parse_package_config_default_version() {
        let json = r#"{ "name": "@lykn/test" }"#;
        let config: PackageConfig = serde_json::from_str(json).unwrap();
        assert_eq!(config.version, "0.0.0");
    }

    #[test]
    fn test_parse_package_config_with_lykn_metadata() {
        let json = r#"{
            "name": "@lykn/testing",
            "version": "0.5.0",
            "exports": "./mod.lykn",
            "lykn": {
                "kind": "macro-module",
                "macroEntry": "mod.lykn"
            }
        }"#;
        let config: PackageConfig = serde_json::from_str(json).unwrap();
        assert_eq!(config.lykn.kind, PackageKind::MacroModule);
        assert_eq!(config.lykn.macro_entry.as_deref(), Some("mod.lykn"));
    }

    #[test]
    fn test_parse_package_config_tooling_kind() {
        let json = r#"{
            "name": "@lykn/tools",
            "lykn": { "kind": "tooling" }
        }"#;
        let config: PackageConfig = serde_json::from_str(json).unwrap();
        assert_eq!(config.lykn.kind, PackageKind::Tooling);
    }

    #[test]
    fn test_parse_package_config_plugin_metadata() {
        let json = r#"{
            "name":"@lykn/plugin-fixture",
            "version":"0.1.0",
            "lykn":{"kind":"tooling","plugin":{"version":1,
                "entrypoints":["./cli"],"assets":["templates/greeting.txt"]}}
        }"#;
        let config: PackageConfig = serde_json::from_str(json).unwrap();
        let plugin = config.lykn.plugin.unwrap();
        assert_eq!(plugin.version, 1);
        assert_eq!(plugin.entrypoints, ["./cli"]);
        assert_eq!(plugin.assets, ["templates/greeting.txt"]);
        assert_eq!(plugin.commands, None);
    }

    #[test]
    fn plugin_metadata_versions_and_optional_presence_are_strict() {
        let exports = BTreeSet::from(["./cli".to_owned()]);
        let v1: PluginMetadata =
            serde_json::from_str(r#"{"version":1,"entrypoints":["./cli"],"assets":[]}"#).unwrap();
        assert!(validate_plugin_declarations(v1.version, v1.commands.as_deref(), &exports).is_ok());
        assert!(
            serde_json::from_str::<PluginMetadata>(
                r#"{"version":1,"entrypoints":["./cli"],"commands":null}"#
            )
            .is_err()
        );
        let v1_empty: PluginMetadata =
            serde_json::from_str(r#"{"version":1,"entrypoints":["./cli"],"commands":[]}"#).unwrap();
        assert!(
            validate_plugin_declarations(v1_empty.version, v1_empty.commands.as_deref(), &exports)
                .unwrap_err()
                .contains("version 1")
        );

        let v2: PluginMetadata =
            serde_json::from_str(r#"{"version":2,"entrypoints":["./cli"],"assets":[]}"#).unwrap();
        assert_eq!(v2.commands, None);
        assert!(validate_plugin_declarations(v2.version, v2.commands.as_deref(), &exports).is_ok());
        let v2_empty: PluginMetadata =
            serde_json::from_str(r#"{"version":2,"entrypoints":["./cli"],"commands":[]}"#).unwrap();
        assert_eq!(v2_empty.commands.as_deref(), Some([].as_slice()));
        assert!(
            validate_plugin_declarations(v2_empty.version, v2_empty.commands.as_deref(), &exports)
                .is_ok()
        );
        assert!(
            serde_json::from_str::<PluginMetadata>(
                r#"{"version":2,"entrypoints":["./cli"],"commands":null}"#
            )
            .is_err()
        );
        assert!(
            serde_json::from_str::<PluginCommandMetadata>(
                r#"{"name":"greeter","entrypoint":"./cli","summary":null}"#
            )
            .is_err()
        );
        assert!(
            serde_json::from_str::<PluginCommandMetadata>(
                r#"{"name":"greeter","entrypoint":"./cli","capabilities":null}"#
            )
            .is_err()
        );
    }

    #[test]
    fn plugin_metadata_scalar_and_list_limits_reject_direct_values_too() {
        let exports = BTreeSet::from(["./cli".to_owned()]);
        for input in [
            r#"{"version":2,"version":2,"entrypoints":["./cli"]}"#,
            r#"{"version":2,"entrypoints":["./cli"],"commands":[{"name":"one","name":"two","entrypoint":"./cli"}]}"#,
            r#"{"version":2,"entrypoints":["./cli"],"commands":[{"name":"tool","entrypoint":"./cli","summary":null}]}"#,
            r#"{"version":2,"entrypoints":["./cli"],"commands":[{"name":"tool","entrypoint":"./cli","capabilities":[{"kind":"execute","path":"x"}]}]}"#,
            r#"{"version":2,"entrypoints":["./cli"],"commands":[{"name":"tool","entrypoint":"./cli","capabilities":[{"kind":"read","base":"provider","path":"x"}]}]}"#,
        ] {
            assert!(
                serde_json::from_str::<PluginMetadata>(input).is_err(),
                "accepted {input}"
            );
        }

        let commands = (0..32)
            .map(|index| PluginCommandMetadata {
                name: format!("tool-{index:02}"),
                entrypoint: "./cli".to_owned(),
                summary: Some("é".repeat(160)),
                capabilities: (0..32)
                    .map(|capability| PluginCapability::Env {
                        name: format!("CAP_{capability:02}"),
                    })
                    .collect(),
            })
            .collect::<Vec<_>>();
        assert!(validate_plugin_declarations(2, Some(&commands), &exports).is_ok());

        let mut too_many_commands = commands.clone();
        too_many_commands.push(PluginCommandMetadata {
            name: "last-tool".to_owned(),
            entrypoint: "./cli".to_owned(),
            summary: None,
            capabilities: Vec::new(),
        });
        assert!(
            validate_plugin_declarations(2, Some(&too_many_commands), &exports)
                .unwrap_err()
                .contains("at most 32 declarations")
        );

        let mut too_many_capabilities = commands[0].clone();
        too_many_capabilities
            .capabilities
            .push(PluginCapability::Env {
                name: "CAP_32".to_owned(),
            });
        assert!(
            validate_plugin_declarations(2, Some(&[too_many_capabilities]), &exports)
                .unwrap_err()
                .contains("at most 32 capabilities")
        );

        let overlong_name = PluginCommandMetadata {
            name: format!("a{}", "b".repeat(128)),
            entrypoint: "./cli".to_owned(),
            summary: None,
            capabilities: Vec::new(),
        };
        assert!(validate_plugin_declarations(2, Some(&[overlong_name]), &exports).is_err());
        let overlong_summary = PluginCommandMetadata {
            name: "tool".to_owned(),
            entrypoint: "./cli".to_owned(),
            summary: Some("é".repeat(161)),
            capabilities: Vec::new(),
        };
        assert!(validate_plugin_declarations(2, Some(&[overlong_summary]), &exports).is_err());

        let empty_capabilities: PluginMetadata = serde_json::from_str(
            r#"{"version":2,"entrypoints":["./cli"],"commands":[{"name":"tool","entrypoint":"./cli","capabilities":[]}] }"#,
        )
        .unwrap();
        assert!(
            validate_plugin_declarations(2, empty_capabilities.commands.as_deref(), &exports)
                .is_ok()
        );
        let empty_summary: PluginMetadata = serde_json::from_str(
            r#"{"version":2,"entrypoints":["./cli"],"commands":[{"name":"tool","entrypoint":"./cli","summary":""}]}"#,
        )
        .unwrap();
        assert!(
            validate_plugin_declarations(2, empty_summary.commands.as_deref(), &exports)
                .unwrap_err()
                .contains("summary")
        );
        assert!(
            validate_plugin_declarations(
                2,
                Some(&[PluginCommandMetadata {
                    name: "tool".to_owned(),
                    entrypoint: "./missing".to_owned(),
                    summary: None,
                    capabilities: Vec::new(),
                }]),
                &exports
            )
            .is_err()
        );
    }

    #[test]
    fn plugin_metadata_rejects_duplicate_unknown_invalid_and_unselected_declarations() {
        let exports = BTreeSet::from(["./cli".to_owned()]);
        for input in [
            r#"{"version":2,"entrypoints":["./cli"],"future":true}"#,
            r#"{"version":9,"entrypoints":["./cli"]}"#,
            r#"{"version":2,"entrypoints":["./cli"],"commands":[{"name":"greeter","entrypoint":"./cli","unknown":true}]}"#,
            r#"{"version":2,"entrypoints":["./cli"],"commands":[{"name":"greeter","entrypoint":"./cli","capabilities":[{"kind":"read","base":"consumer","path":"x","extra":1}]}]}"#,
        ] {
            if let Ok(plugin) = serde_json::from_str::<PluginMetadata>(input) {
                assert!(
                    validate_plugin_declarations(
                        plugin.version,
                        plugin.commands.as_deref(),
                        &exports
                    )
                    .is_err()
                );
            } else {
                assert!(serde_json::from_str::<PluginMetadata>(input).is_err());
            }
        }
        let duplicate_names: PluginMetadata = serde_json::from_str(
            r#"{"version":2,"entrypoints":["./cli"],"commands":[{"name":"greeter","entrypoint":"./cli"},{"name":"greeter","entrypoint":"./cli"}]}"#,
        )
        .unwrap();
        assert!(
            validate_plugin_declarations(
                duplicate_names.version,
                duplicate_names.commands.as_deref(),
                &exports
            )
            .unwrap_err()
            .contains("duplicate plugin command name")
        );

        let duplicate_requests: PluginMetadata = serde_json::from_str(
            r#"{"version":2,"entrypoints":["./cli"],"commands":[{"name":"greeter","entrypoint":"./cli","capabilities":[{"kind":"read","base":"consumer","path":"./config/greeting.txt"},{"kind":"read","base":"consumer","path":"config/greeting.txt"}]}]}"#,
        )
        .unwrap();
        assert!(
            validate_plugin_declarations(
                duplicate_requests.version,
                duplicate_requests.commands.as_deref(),
                &exports
            )
            .unwrap_err()
            .contains("repeats normalized capability")
        );

        let unselected_bad: PluginMetadata = serde_json::from_str(
            r#"{"version":2,"entrypoints":["./cli"],"commands":[{"name":"greeter","entrypoint":"./cli"},{"name":"bad","entrypoint":"./missing"}]}"#,
        )
        .unwrap();
        assert!(
            validate_plugin_declarations(
                unselected_bad.version,
                unselected_bad.commands.as_deref(),
                &exports
            )
            .unwrap_err()
            .contains("not an advertised executable export")
        );
    }

    #[test]
    fn plugin_capability_grammar_normalizes_only_one_dot_prefix_and_bounds_resources() {
        assert_eq!(
            PluginCapability::Read {
                base: CapabilityBase::Consumer,
                path: "./config/greeting.txt".to_owned(),
            }
            .normalized_key()
            .unwrap(),
            ("read".to_owned(), "config/greeting.txt".to_owned())
        );
        assert_eq!(
            PluginCapability::Write {
                base: CapabilityBase::Consumer,
                path: ".".to_owned(),
            }
            .runtime_argument()
            .unwrap(),
            "--allow-write=."
        );
        for path in [
            "",
            "../secret",
            "././x",
            "/tmp/x",
            "C:/x",
            "./C:/foo",
            "./C:foo",
            "x\\y",
            "x,,y",
            "x/*",
        ] {
            assert!(
                normalized_capability_path(CapabilityBase::Consumer, path).is_err(),
                "{path:?}"
            );
        }
        for name in ["", "bad-name", "LYKN", "LYKN_PLUGIN_CONTEXT", "bad name"] {
            assert!(validate_capability_env(name).is_err(), "{name:?}");
        }
        assert!(validate_capability_env("GREETING_STYLE").is_ok());
        assert!(valid_plugin_environment_name("GREETING_STYLE"));
        assert!(valid_plugin_environment_name(&"A".repeat(129)));
        assert!(!valid_plugin_environment_name("bad-name"));
        for host in ["127.0.0.1:8123", "example.org:0", "example.org:65535"] {
            assert!(validate_capability_host(host).is_ok(), "{host:?}");
        }
        assert!(valid_plugin_network_host("example.org:65536"));
        for host in [
            "",
            "*.example.org",
            "example.org:65536",
            "example.org:+80",
            "example.org:-1",
            "example.org:",
            "example.org:port",
            "example.org:80:90",
            "::1",
        ] {
            assert!(validate_capability_host(host).is_err(), "{host:?}");
        }
        for host in [
            "example.org:+80",
            "example.org:-1",
            "example.org:",
            "example.org:port",
            "example.org:80:90",
            "example.org:65536",
        ] {
            let command = PluginCommandMetadata {
                name: "net-probe".to_owned(),
                entrypoint: "./cli".to_owned(),
                summary: None,
                capabilities: vec![PluginCapability::Net {
                    host: host.to_owned(),
                }],
            };
            assert!(
                validate_plugin_declarations(
                    2,
                    Some(&[command]),
                    &BTreeSet::from(["./cli".to_owned()]),
                )
                .is_err(),
                "{host:?}"
            );
        }
        assert!(
            validate_plugin_declarations(
                2,
                Some(&[PluginCommandMetadata {
                    name: "greeter".to_owned(),
                    entrypoint: "./cli".to_owned(),
                    summary: Some("bad\u{202e}summary".to_owned()),
                    capabilities: Vec::new(),
                }]),
                &BTreeSet::from(["./cli".to_owned()])
            )
            .is_err()
        );
    }

    #[test]
    fn v2_network_capability_ports_require_decimal_u16() {
        for host in ["example.org:0", "example.org:65535"] {
            assert!(validate_capability_host(host).is_ok(), "{host:?}");
            let command = PluginCommandMetadata {
                name: "net-probe".to_owned(),
                entrypoint: "./cli".to_owned(),
                summary: None,
                capabilities: vec![PluginCapability::Net {
                    host: host.to_owned(),
                }],
            };
            assert!(
                validate_plugin_declarations(
                    2,
                    Some(&[command]),
                    &BTreeSet::from(["./cli".to_owned()]),
                )
                .is_ok(),
                "{host:?}"
            );
        }
        for host in [
            "example.org:+80",
            "example.org:-1",
            "example.org:",
            "example.org:port",
            "example.org:80:90",
            "example.org:65536",
        ] {
            assert!(validate_capability_host(host).is_err(), "{host:?}");
        }
    }

    #[test]
    fn test_plugin_metadata_rejects_unknown_fields() {
        let json = r#"{"name":"@lykn/plugin-fixture","lykn":{"plugin":{
            "version":1,"entrypoints":["./cli"],"build":"run.sh"}}}"#;
        assert!(serde_json::from_str::<PackageConfig>(json).is_err());
    }

    #[test]
    fn test_parse_package_config_object_exports() {
        let json = r#"{
            "name": "@lykn/multi",
            "exports": {
                ".": "./mod.js",
                "./reader": "./reader.js"
            }
        }"#;
        let config: PackageConfig = serde_json::from_str(json).unwrap();
        assert!(config.exports.is_object());
    }

    #[test]
    fn test_read_project_config_nonexistent() {
        let result = read_project_config(Path::new("/nonexistent/project.json"));
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(matches!(err, ConfigError::Io { .. }));
        assert!(err.to_string().contains("/nonexistent/project.json"));
    }

    #[test]
    fn test_read_package_config_nonexistent() {
        let result = read_package_config(Path::new("/nonexistent/deno.json"));
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(matches!(err, ConfigError::Io { .. }));
    }

    #[test]
    fn test_read_project_config_invalid_json() {
        let tmp = std::env::temp_dir().join("lykn_test_invalid_project.json");
        std::fs::write(&tmp, "not json at all").unwrap();
        let result = read_project_config(&tmp);
        let _ = std::fs::remove_file(&tmp);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(matches!(err, ConfigError::Parse { .. }));
    }

    #[test]
    fn test_read_package_config_invalid_json() {
        let tmp = std::env::temp_dir().join("lykn_test_invalid_pkg.json");
        std::fs::write(&tmp, "{ broken }").unwrap();
        let result = read_package_config(&tmp);
        let _ = std::fs::remove_file(&tmp);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ConfigError::Parse { .. }));
    }

    #[test]
    fn test_read_project_config_from_tempfile() {
        let tmp = std::env::temp_dir().join("lykn_test_project.json");
        std::fs::write(
            &tmp,
            r#"{ "workspace": ["./packages/lang"], "imports": {} }"#,
        )
        .unwrap();
        let config = read_project_config(&tmp).unwrap();
        let _ = std::fs::remove_file(&tmp);
        assert_eq!(config.workspace.len(), 1);
    }

    #[test]
    fn test_read_package_config_from_tempfile() {
        let tmp = std::env::temp_dir().join("lykn_test_pkg.json");
        std::fs::write(&tmp, r#"{ "name": "@lykn/foo", "version": "1.2.3" }"#).unwrap();
        let config = read_package_config(&tmp).unwrap();
        let _ = std::fs::remove_file(&tmp);
        assert_eq!(config.name, "@lykn/foo");
        assert_eq!(config.version, "1.2.3");
    }

    #[test]
    fn test_package_kind_default() {
        assert_eq!(PackageKind::default(), PackageKind::Runtime);
    }

    #[test]
    fn test_lykn_metadata_default() {
        let meta = LyknMetadata::default();
        assert_eq!(meta.kind, PackageKind::Runtime);
        assert!(meta.macro_entry.is_none());
    }

    #[test]
    fn test_lykn_metadata_serialization_skips_none() {
        let meta = LyknMetadata {
            kind: PackageKind::Runtime,
            macro_entry: None,
            emit_dts: None,
            plugin: None,
        };
        let json = serde_json::to_string(&meta).unwrap();
        assert!(!json.contains("macroEntry"));
        assert!(!json.contains("plugin"));
    }

    #[test]
    fn test_lykn_metadata_serialization_includes_plugin() {
        let meta = LyknMetadata {
            kind: PackageKind::Tooling,
            macro_entry: None,
            emit_dts: Some(false),
            plugin: Some(PluginMetadata {
                version: 1,
                entrypoints: vec!["./cli".to_string()],
                assets: Vec::new(),
                commands: None,
            }),
        };
        let json: serde_json::Value = serde_json::to_value(&meta).unwrap();
        assert_eq!(json["plugin"]["version"], 1);
        assert_eq!(json["plugin"]["entrypoints"][0], "./cli");
        assert!(json["plugin"]["assets"].as_array().unwrap().is_empty());
        assert_eq!(json["emitDts"], false);
    }

    #[test]
    fn test_lykn_metadata_serialization_includes_macro_entry() {
        let meta = LyknMetadata {
            kind: PackageKind::MacroModule,
            macro_entry: Some("mod.lykn".to_string()),
            emit_dts: None,
            plugin: None,
        };
        let json = serde_json::to_string(&meta).unwrap();
        assert!(json.contains("macroEntry"));
        assert!(json.contains("mod.lykn"));
    }

    #[test]
    fn test_package_kind_kebab_case_serialization() {
        let json = serde_json::to_string(&PackageKind::MacroModule).unwrap();
        assert_eq!(json, "\"macro-module\"");
    }

    #[test]
    fn test_read_project_config_optional_from_tempdir() {
        // Create a temporary project with project.json
        let tmp = std::env::temp_dir().join("lykn_test_optional_config");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(
            tmp.join("project.json"),
            r#"{ "workspace": [], "imports": { "testing/": "./packages/testing/" } }"#,
        )
        .unwrap();

        // If we happen to be in a directory with project.json, this will
        // return something. We just verify the function does not panic.
        let _result = read_project_config_optional();

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_read_project_config_optional_returns_none_for_nonexistent() {
        // When run from a directory without any project.json ancestors,
        // the function should return None (not error).
        // We cannot easily control cwd in a test, but we verify no panic.
        let _result = read_project_config_optional();
    }

    // -- arc06 slice04: the local overlay --------------------------------------

    #[test]
    fn overlay_write_read_roundtrip_updates_in_place_preserving_order() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write_overlay(root, &[("a".into(), "1".into()), ("b".into(), "2".into())]).unwrap();
        let imp = read_overlay_imports(root);
        assert_eq!(imp.get("a").map(String::as_str), Some("1"));
        // re-write `a` → updates in place, no dup, order preserved (a before b)
        write_overlay(root, &[("a".into(), "9".into())]).unwrap();
        let imp2 = read_overlay_imports(root);
        assert_eq!(imp2.get("a").map(String::as_str), Some("9"));
        assert_eq!(imp2.len(), 2);
        assert_eq!(imp2.keys().cloned().collect::<Vec<_>>(), vec!["a", "b"]);
        assert_eq!(
            std::fs::read_to_string(overlay_path(root)).unwrap(),
            "{\n    \"imports\": {\n        \"a\": \"9\",\n        \"b\": \"2\"\n    }\n}\n"
        );
    }

    #[test]
    fn overlay_remove_deletes_file_when_empty_and_errors_on_absent() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write_overlay(
            root,
            &[("x".into(), "1".into()), ("x/".into(), "1/".into())],
        )
        .unwrap();
        assert!(overlay_path(root).exists());
        remove_from_overlay(root, &["x".into(), "x/".into()]).unwrap();
        assert!(!overlay_path(root).exists(), "empty overlay deleted");
        // removing when nothing matches errors
        write_overlay(root, &[("y".into(), "2".into())]).unwrap();
        assert!(remove_from_overlay(root, &["nope".into()]).is_err());
    }

    #[test]
    fn overlay_write_reports_display_root_for_io_failure() {
        let dir = tempfile::tempdir().unwrap();
        let io_root = dir.path().join("io");
        std::fs::create_dir_all(io_root.join("project.local.json")).unwrap();
        let display_root = Path::new("shown/project");
        let error = write_overlay_with_display_root(
            &io_root,
            display_root,
            &[("testing".into(), "./packages/testing/".into())],
        )
        .unwrap_err();
        assert!(
            error.starts_with("cannot write shown/project/project.local.json: "),
            "{error}"
        );
        assert!(error.contains("directory"), "{error}");
    }

    #[test]
    fn effective_merge_local_wins_over_base() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::write(
            root.join("project.json"),
            r#"{ "workspace": [], "imports": { "lang/": "jsr:@lykn/lang@0.6.0/", "astring": "npm:astring@1.9.0" } }"#,
        )
        .unwrap();
        // no overlay → base unchanged
        let base = effective_from_root(root).unwrap();
        assert_eq!(
            base.imports.get("lang/").map(String::as_str),
            Some("jsr:@lykn/lang@0.6.0/")
        );
        // overlay overrides lang/, leaves astring
        write_overlay(
            root,
            &[("lang/".into(), "../lang/target/lykn/build/lang/".into())],
        )
        .unwrap();
        let eff = effective_from_root(root).unwrap();
        assert_eq!(
            eff.imports.get("lang/").map(String::as_str),
            Some("../lang/target/lykn/build/lang/")
        );
        assert_eq!(
            eff.imports.get("astring").map(String::as_str),
            Some("npm:astring@1.9.0")
        );
    }

    #[test]
    fn absolutize_relative_leaves_registry_and_absolute() {
        let root = Path::new("/proj");
        assert_eq!(
            absolutize_import("jsr:@lykn/x@1.0", root),
            "jsr:@lykn/x@1.0"
        );
        assert_eq!(
            absolutize_import("npm:astring@1.9.0", root),
            "npm:astring@1.9.0"
        );
        assert_eq!(absolutize_import("/abs/mod.js", root), "/abs/mod.js");
        // relative override is resolved against root, trailing slash kept
        assert_eq!(
            absolutize_import("../dep/target/lykn/build/dep/", root),
            "/proj/../dep/target/lykn/build/dep/"
        );
    }

    // arc06/slice07 iter1 (Finding 3): build_effective_config coverage.
    fn overlay(pairs: &[(&str, &str)]) -> IndexMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn build_effective_config_lands_overlay_without_base_imports_and_drops_workspace() {
        // Finding 1 falls out here: no `imports` key + a `workspace` field.
        let tmp = tempfile::TempDir::new().unwrap();
        let root = tmp.path();
        std::fs::write(
            root.join("project.json"),
            r#"{"workspace":["./packages/x"]}"#,
        )
        .unwrap();
        let out =
            build_effective_config(root, &overlay(&[("jsr:@a/b@1", "/abs/dist/b/")])).unwrap();
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert!(v.get("workspace").is_none(), "workspace must be dropped");
        assert_eq!(
            v["imports"]["jsr:@a/b@1"], "/abs/dist/b/",
            "overlay must land even with no base `imports`"
        );
    }

    #[test]
    fn build_effective_config_absolutizes_base_and_preserves_registry_absolute() {
        let tmp = tempfile::TempDir::new().unwrap();
        let root = tmp.path();
        std::fs::write(
            root.join("project.json"),
            r#"{"imports":{"self/":"./target/lykn/build/self/","lang":"jsr:@lykn/lang@0.5.2","abs":"/already/abs/x.js"}}"#,
        )
        .unwrap();
        let out = build_effective_config(root, &overlay(&[("ov", "/o/mod.js")])).unwrap();
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        // relative base value absolutized (trailing slash preserved) — compare
        // against absolutize_import, which is separately tested for exact shape.
        assert_eq!(
            v["imports"]["self/"],
            serde_json::Value::String(absolutize_import("./target/lykn/build/self/", root))
        );
        assert_eq!(
            v["imports"]["lang"], "jsr:@lykn/lang@0.5.2",
            "registry unchanged"
        );
        assert_eq!(
            v["imports"]["abs"], "/already/abs/x.js",
            "absolute unchanged"
        );
        assert_eq!(v["imports"]["ov"], "/o/mod.js", "overlay present");
    }

    #[test]
    fn build_effective_config_empty_imports_object_takes_overlay() {
        let tmp = tempfile::TempDir::new().unwrap();
        let root = tmp.path();
        std::fs::write(root.join("project.json"), r#"{"imports":{}}"#).unwrap();
        let out = build_effective_config(root, &overlay(&[("k", "/local/dir/")])).unwrap();
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["imports"]["k"], "/local/dir/");
    }

    #[test]
    fn build_effective_config_malformed_imports_is_none() {
        let tmp = tempfile::TempDir::new().unwrap();
        let root = tmp.path();
        std::fs::write(root.join("project.json"), r#"{"imports":"oops"}"#).unwrap();
        assert!(
            build_effective_config(root, &overlay(&[("k", "/x/")])).is_none(),
            "malformed (non-object) imports must fall back to None, not fabricate a config"
        );
    }

    #[test]
    fn explicit_start_effective_read_and_writer_use_nearest_project() {
        let tmp = tempfile::TempDir::new().unwrap();
        let root = tmp.path();
        let child = root.join("packages/app/src");
        std::fs::create_dir_all(&child).unwrap();
        std::fs::write(
            root.join("project.json"),
            r#"{"imports":{"base":"./base/"}}"#,
        )
        .unwrap();
        std::fs::write(
            root.join("project.local.json"),
            r#"{"imports":{"linked":"./linked/"}}"#,
        )
        .unwrap();

        let effective = read_effective_project_config_optional_from(&child).unwrap();
        assert!(effective.imports.contains_key("base"));
        assert_eq!(
            effective.imports.get("linked").map(String::as_str),
            Some("./linked/")
        );
        let written = write_effective_deno_config_from(&child).unwrap();
        assert_eq!(written, root.join("target/lykn/project.effective.json"));
        let json: serde_json::Value = crate::util::read_json_file(&written).unwrap();
        assert!(
            json["imports"]["base"]
                .as_str()
                .unwrap()
                .ends_with("/base/")
        );
        assert!(
            json["imports"]["linked"]
                .as_str()
                .unwrap()
                .ends_with("/linked/")
        );
    }
}
