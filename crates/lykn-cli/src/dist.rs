//! Dist staging module for `lykn build --dist`.
//!
//! Reads `project.json`, iterates workspace members, and stages each
//! package into `dist/<short_name>/` with generated `deno.json` and
//! `package.json` files ready for publishing to JSR and npm.

use indexmap::IndexMap;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::config::{self, ConfigError, PackageConfig, PackageKind, PluginMetadata};

// ---------------------------------------------------------------------------
// Error type
// ---------------------------------------------------------------------------

/// Errors that can occur during dist staging.
#[derive(Debug, thiserror::Error)]
pub enum DistError {
    /// A configuration file could not be read or parsed.
    #[error("{0}")]
    Config(#[from] ConfigError),

    /// An I/O error occurred during file operations.
    #[error("error at {}: {source}", path.display())]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },

    /// A JSON serialization error occurred.
    #[error("JSON serialization error: {0}")]
    Serialize(#[from] serde_json::Error),

    /// No workspace members were found in project.json.
    #[error("no workspace members found in project.json")]
    EmptyWorkspace,

    /// A path-scoped Lykn classification or lowering failure.
    #[error("{}: {source}", path.display())]
    Language {
        path: PathBuf,
        #[source]
        source: lykn_lang::error::LyknError,
    },

    /// Invalid or unsafe plugin package metadata or payload input.
    #[error("invalid plugin package {package} at {}: {message}", path.display())]
    Plugin {
        package: String,
        path: PathBuf,
        message: String,
    },

    /// A public export or eligible staged payload cannot be represented safely.
    #[error("invalid public exports for {package} at {}: {message}", path.display())]
    PublicExports {
        package: String,
        path: PathBuf,
        message: String,
    },

    /// Workspace identities or generated package output directories collide.
    #[error("ambiguous workspace package identity at {}: {message}", path.display())]
    WorkspaceIdentity { path: PathBuf, message: String },

    /// A source module edge cannot be represented safely in the staged ESM graph.
    #[error("invalid source module import in {}: {message}", importer.display())]
    SourceModuleImport { importer: PathBuf, message: String },

    /// A package's import map cannot be represented in npm metadata.
    #[error("invalid npm dependencies for {package}: {source}")]
    NpmDependencies {
        package: String,
        #[source]
        source: Box<config::NpmDependencyError>,
    },

    /// A root import cannot be represented by the staged workspace.
    #[error("invalid root import in {} for {alias:?} targeting {target:?}: {message}", path.display())]
    RootImport {
        path: PathBuf,
        alias: String,
        target: String,
        message: String,
    },

    /// An ordinary member import cannot be represented at its staged base.
    #[error("invalid staged import in {} for {alias:?} targeting {target:?}: {message}", path.display())]
    MemberImport {
        path: PathBuf,
        alias: String,
        target: String,
        message: String,
    },

    /// An opted application build cannot safely create or finalize its generation.
    #[error("invalid application build output at {}: {message}", path.display())]
    ApplicationBuildOutput { path: PathBuf, message: String },
}

/// Root configuration context for a conflicting member import.
#[derive(Debug)]
pub struct RootImportContext {
    path: PathBuf,
    alias: String,
    target: String,
}

impl std::fmt::Display for RootImportContext {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "{}: {:?} targeting {:?}",
            self.path.display(),
            self.alias,
            self.target
        )
    }
}

// ---------------------------------------------------------------------------
// Output types
// ---------------------------------------------------------------------------

/// Information about a successfully built package.
#[derive(Debug, Clone)]
pub struct BuiltPackage {
    /// The full package name (e.g. `"@lykn/lang"`).
    pub name: String,
    /// The short name without scope (e.g. `"lang"`).
    pub short_name: String,
    /// The package version.
    pub version: String,
    /// The kind of package that was built.
    pub kind: PackageKind,
}

#[derive(Debug, Clone)]
struct ExportTarget {
    source: PathBuf,
    output: PathBuf,
}

#[derive(Debug, Clone)]
struct WorkspacePackage {
    member: String,
    source: PathBuf,
    config: PackageConfig,
    short_name: String,
}

#[derive(Debug, Clone)]
struct NestedWorkspaceMember {
    root: PathBuf,
    relative: PathBuf,
    name: String,
}

type PluginPayload = (BTreeMap<String, ExportTarget>, Vec<PathBuf>);

/// A validated plugin source export selected through the dist admission owner.
#[derive(Debug, Clone)]
pub struct PluginSourceEntrypoint {
    /// The workspace output directory name used by `lykn build`.
    pub short_name: String,
    /// The normalized, package-relative JavaScript output path.
    pub output: PathBuf,
}

/// A workspace package that statically advertises one or more plugin exports.
#[derive(Debug, Clone)]
pub struct PluginSourceCandidate {
    /// Exact scoped package identity.
    pub package: String,
    /// Workspace build directory name.
    pub short_name: String,
    /// Public export keys admitted by the package's plugin declaration.
    pub entrypoints: Vec<String>,
    /// Strictly admitted source metadata used for installation selection.
    pub plugin: PluginMetadata,
}

/// Static source admission selected for a local plugin installation.
#[derive(Debug, Clone)]
pub struct PluginSourceInstallation {
    /// Workspace build directory name.
    pub short_name: String,
    /// Package-relative JavaScript program path.
    pub output: PathBuf,
    /// Canonical package source directory.
    pub package_root: PathBuf,
    /// Declared package-relative assets in metadata order.
    pub assets: Vec<PathBuf>,
}

fn plugin_error(pkg: &PackageConfig, path: &Path, message: impl Into<String>) -> DistError {
    DistError::Plugin {
        package: pkg.name.clone(),
        path: path.to_path_buf(),
        message: message.into(),
    }
}

fn clean_relative_path(value: &str) -> Option<PathBuf> {
    if value.is_empty()
        || value.contains('\\')
        || value.chars().any(char::is_control)
        || value.starts_with('/')
        || value.as_bytes().get(1) == Some(&b':')
    {
        return None;
    }
    let value = value.strip_prefix("./").unwrap_or(value);
    let mut result = PathBuf::new();
    for part in value.split('/') {
        if part.is_empty() || matches!(part, "." | "..") {
            return None;
        }
        result.push(part);
    }
    Some(result)
}

pub fn clean_export_key(key: &str) -> bool {
    if key == "." {
        return true;
    }
    let Some(relative) = key.strip_prefix("./") else {
        return false;
    };
    // Public export keys have one prefix. clean_relative_path also accepts a
    // leading `./` for source and asset paths, so reject a second prefix here.
    !relative.starts_with("./") && clean_relative_path(relative).is_some()
}

pub fn valid_scoped_package_name(name: &str) -> bool {
    let Some(rest) = name.strip_prefix('@') else {
        return false;
    };
    let mut parts = rest.split('/');
    let Some(scope) = parts.next() else {
        return false;
    };
    let Some(package) = parts.next() else {
        return false;
    };
    parts.next().is_none()
        && !scope.is_empty()
        && !package.is_empty()
        && [scope, package].iter().all(|part| {
            let first = part.as_bytes()[0];
            let last = part.as_bytes()[part.len() - 1];
            part.bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
                && (first.is_ascii_lowercase() || first.is_ascii_digit())
                && (last.is_ascii_lowercase() || last.is_ascii_digit())
        })
}

pub fn valid_semver(version: &str) -> bool {
    fn numeric(value: &str) -> bool {
        !value.is_empty()
            && value.bytes().all(|byte| byte.is_ascii_digit())
            && (value == "0" || !value.starts_with('0'))
    }
    fn identifiers(value: &str, numeric_leading_zero: bool) -> bool {
        !value.is_empty()
            && value.split('.').all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
                    && (!numeric_leading_zero
                        || !part.bytes().all(|byte| byte.is_ascii_digit())
                        || part == "0"
                        || !part.starts_with('0'))
            })
    }
    let (core, build) = version
        .split_once('+')
        .map_or((version, None), |(a, b)| (a, Some(b)));
    if build.is_some_and(|value| !identifiers(value, false)) {
        return false;
    }
    let (core, pre) = core
        .split_once('-')
        .map_or((core, None), |(a, b)| (a, Some(b)));
    if pre.is_some_and(|value| !identifiers(value, true)) {
        return false;
    }
    let mut numbers = core.split('.');
    numbers.next().is_some_and(numeric)
        && numbers.next().is_some_and(numeric)
        && numbers.next().is_some_and(numeric)
        && numbers.next().is_none()
}

fn package_exports(
    package_root: &Path,
    pkg: &PackageConfig,
) -> Result<BTreeMap<String, ExportTarget>, DistError> {
    let config_path = package_root.join("deno.json");
    let raw: Vec<(String, String)> = match &pkg.exports {
        serde_json::Value::String(target) => vec![(".".to_string(), target.clone())],
        serde_json::Value::Object(exports) => exports
            .iter()
            .map(|(key, value)| {
                value
                    .as_str()
                    .map(|target| (key.clone(), target.to_string()))
                    .ok_or_else(|| {
                        plugin_error(
                            pkg,
                            &config_path,
                            format!("export {key:?} must have a string target"),
                        )
                    })
            })
            .collect::<Result<_, _>>()?,
        _ => {
            return Err(plugin_error(
                pkg,
                &config_path,
                "exports must be a string or object",
            ));
        }
    };
    let mut result = BTreeMap::new();
    for (key, target) in raw {
        if !clean_export_key(&key) {
            return Err(plugin_error(
                pkg,
                &config_path,
                format!("unsafe public export key {key:?}"),
            ));
        }
        let Some(source_rel) = clean_relative_path(&target) else {
            return Err(plugin_error(
                pkg,
                &config_path,
                format!("unsafe export target {target:?}"),
            ));
        };
        let Some(extension) = source_rel.extension().and_then(|ext| ext.to_str()) else {
            return Err(plugin_error(
                pkg,
                &config_path,
                format!("export target {target:?} must end in .lykn, .lyk, or .js"),
            ));
        };
        if !matches!(extension, "lykn" | "lyk" | "js") {
            return Err(plugin_error(
                pkg,
                &config_path,
                format!("export target {target:?} must end in .lykn, .lyk, or .js"),
            ));
        }
        let declared_source = package_root.join(&source_rel);
        let source = match fs::symlink_metadata(&declared_source) {
            Ok(_) => declared_source.clone(),
            Err(error) if extension == "js" && error.kind() == std::io::ErrorKind::NotFound => {
                let mut live_sources = Vec::new();
                for source_extension in ["lykn", "lyk"] {
                    let mut relative = source_rel.clone();
                    relative.set_extension(source_extension);
                    let candidate = package_root.join(relative);
                    match fs::symlink_metadata(&candidate) {
                        Ok(_) => live_sources.push(candidate),
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                        Err(error) => {
                            return Err(plugin_error(
                                pkg,
                                &candidate,
                                format!("cannot inspect export template source: {error}"),
                            ));
                        }
                    }
                }
                match live_sources.len() {
                    0 => declared_source.clone(),
                    1 => live_sources.remove(0),
                    _ => {
                        return Err(plugin_error(
                            pkg,
                            &declared_source,
                            "ambiguous Lykn source for .js export template",
                        ));
                    }
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => declared_source.clone(),
            Err(error) => {
                return Err(plugin_error(
                    pkg,
                    &declared_source,
                    format!("cannot inspect export target: {error}"),
                ));
            }
        };
        let root = package_root.canonicalize().map_err(|error| {
            plugin_error(
                pkg,
                package_root,
                format!("cannot resolve package root: {error}"),
            )
        })?;
        let canonical = source.canonicalize().map_err(|error| {
            plugin_error(pkg, &source, format!("missing export target: {error}"))
        })?;
        if !canonical.starts_with(root) {
            return Err(plugin_error(
                pkg,
                &source,
                "export target resolves outside package root",
            ));
        }
        let metadata = fs::metadata(&canonical).map_err(|error| {
            plugin_error(
                pkg,
                &source,
                format!("cannot inspect export target: {error}"),
            )
        })?;
        if !metadata.is_file() {
            return Err(plugin_error(
                pkg,
                &source,
                "export target is not a regular file",
            ));
        }
        let mut output = source_rel.clone();
        output.set_extension("js");
        if result
            .insert(key.clone(), ExportTarget { source, output })
            .is_some()
        {
            return Err(plugin_error(
                pkg,
                &config_path,
                "duplicate public export key",
            ));
        }
    }
    Ok(result)
}

// The same admitted targets drive both metadata formats. The Deno value
// retains the source declaration's string/object/null form.
struct PublicExports {
    deno: serde_json::Value,
    targets: BTreeMap<String, PathBuf>,
}

impl PublicExports {
    fn from_targets(exports: &BTreeMap<String, ExportTarget>, string_form: bool) -> Self {
        let targets = exports
            .iter()
            .map(|(key, target)| (key.clone(), target.output.clone()))
            .collect::<BTreeMap<_, _>>();
        let mut result = Self {
            deno: serde_json::Value::Null,
            targets,
        };
        let npm = result.npm_targets();
        result.deno = if string_form {
            serde_json::Value::String(npm["."].clone())
        } else {
            serde_json::Value::Object(
                npm.into_iter()
                    .map(|(key, value)| (key, value.into()))
                    .collect(),
            )
        };
        result
    }

    fn npm_targets(&self) -> BTreeMap<String, String> {
        self.targets
            .iter()
            .map(|(key, output)| {
                (
                    key.clone(),
                    format!("./{}", output.to_string_lossy().replace('\\', "/")),
                )
            })
            .collect()
    }
}

fn public_export_error(pkg: &PackageConfig, root: &Path, message: impl Into<String>) -> DistError {
    DistError::PublicExports {
        package: pkg.name.clone(),
        path: root.join("deno.json"),
        message: message.into(),
    }
}

fn ordinary_public_exports(
    root: &Path,
    pkg: &PackageConfig,
    nested: &[NestedWorkspaceMember],
) -> Result<PublicExports, DistError> {
    let sources = package_js_output_sources(root, nested).map_err(|error| {
        public_export_error(
            pkg,
            root,
            match &error {
                DistError::Io { path, .. }
                    if fs::symlink_metadata(path)
                        .is_ok_and(|metadata| metadata.file_type().is_symlink()) =>
                {
                    format!(
                        "dangling symlink in current export inventory: {}",
                        path.display()
                    )
                }
                _ => format!(
                    "cannot inspect current export inventory for {}: {error}",
                    pkg.exports
                ),
            },
        )
    })?;
    if pkg.exports.is_null() {
        let mut targets = BTreeMap::new();
        let mut mods = sources
            .iter()
            .filter(|(_, output)| output == Path::new("mod.js"));
        if let Some((source, _)) = mods.next() {
            if mods.next().is_some() {
                return Err(public_export_error(
                    pkg,
                    root,
                    "ambiguous implicit mod.js output",
                ));
            }
            let canonical_root = root
                .canonicalize()
                .map_err(|_| public_export_error(pkg, root, "cannot resolve package root"))?;
            let canonical = source
                .canonicalize()
                .map_err(|_| public_export_error(pkg, root, "missing implicit mod.js source"))?;
            if !canonical.starts_with(&canonical_root)
                || nested
                    .iter()
                    .any(|member| canonical.starts_with(&member.root))
            {
                return Err(public_export_error(
                    pkg,
                    root,
                    "implicit mod.js source is outside the owning package",
                ));
            }
            targets.insert(".".to_owned(), PathBuf::from("mod.js"));
        }
        return Ok(PublicExports {
            deno: serde_json::Value::Null,
            targets,
        });
    }
    let exports = package_exports(root, pkg).map_err(|error| {
        let detail = match error {
            DistError::Plugin { path, message, .. } => format!("{}: {message}", path.display()),
            other => other.to_string(),
        };
        public_export_error(pkg, root, format!("declaration {}: {detail}", pkg.exports))
    })?;
    let canonical_root = root.canonicalize().map_err(|error| {
        public_export_error(pkg, root, format!("cannot resolve package root: {error}"))
    })?;
    for (key, target) in &exports {
        let invalid = |message: &str| {
            public_export_error(
                pkg,
                root,
                format!(
                    "export {key:?} targeting {}: {message}",
                    target.source.display()
                ),
            )
        };
        let raw_target = if let Some(value) = pkg.exports.as_str() {
            value
        } else {
            pkg.exports
                .get(key)
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
        };
        if key.contains(['*', '?', '#', '%']) || raw_target.contains(['*', '?', '#', '%']) {
            return Err(invalid("unsupported public key or target"));
        }
        let canonical = target
            .source
            .canonicalize()
            .map_err(|_| invalid("missing source"))?;
        if !canonical.starts_with(&canonical_root)
            || nested
                .iter()
                .any(|member| canonical.starts_with(&member.root))
        {
            return Err(invalid("source is outside the owning package"));
        }
        let mut matches = sources
            .iter()
            .filter(|(_, output)| output == &target.output);
        let Some((source, _)) = matches.next() else {
            return Err(invalid("no current owned JavaScript output"));
        };
        if matches.next().is_some() {
            return Err(public_export_error(
                pkg,
                root,
                format!(
                    "export {key:?}: multiple sources both emit {}",
                    target.output.display()
                ),
            ));
        }
        if source.canonicalize().ok().as_ref() != Some(&canonical) {
            return Err(invalid("unowned JavaScript output"));
        }
    }
    Ok(PublicExports::from_targets(
        &exports,
        pkg.exports.is_string(),
    ))
}

fn validate_plugin(
    package_root: &Path,
    pkg: &PackageConfig,
) -> Result<Option<PluginPayload>, DistError> {
    let Some(plugin) = pkg.lykn.plugin.as_ref() else {
        return Ok(None);
    };
    let config_path = package_root.join("deno.json");
    if !matches!(pkg.lykn.kind, PackageKind::Runtime | PackageKind::Tooling) {
        return Err(plugin_error(
            pkg,
            &config_path,
            "plugins are supported only for runtime or tooling packages",
        ));
    }
    let advertised_entrypoints = plugin.entrypoints.iter().cloned().collect::<BTreeSet<_>>();
    config::validate_plugin_declarations(
        plugin.version,
        plugin.commands.as_deref(),
        &advertised_entrypoints,
    )
    .map_err(|message| plugin_error(pkg, &config_path, message))?;
    if !valid_scoped_package_name(&pkg.name) {
        return Err(plugin_error(
            pkg,
            &config_path,
            "package name must be a valid scoped JSR name",
        ));
    }
    if !valid_semver(&pkg.version) {
        return Err(plugin_error(
            pkg,
            &config_path,
            "package version must be an exact semantic version",
        ));
    }
    if plugin.entrypoints.is_empty() {
        return Err(plugin_error(
            pkg,
            &config_path,
            "plugin entrypoints must not be empty",
        ));
    }
    let exports = package_exports(package_root, pkg)?;
    let mut seen = HashSet::new();
    for entrypoint in &plugin.entrypoints {
        if !clean_export_key(entrypoint) {
            return Err(plugin_error(
                pkg,
                &config_path,
                format!("unsafe plugin export key {entrypoint:?}"),
            ));
        }
        if !seen.insert(entrypoint) {
            return Err(plugin_error(
                pkg,
                &config_path,
                format!("duplicate plugin entrypoint {entrypoint:?}"),
            ));
        }
        if !exports.contains_key(entrypoint) {
            return Err(plugin_error(
                pkg,
                &config_path,
                format!("plugin entrypoint {entrypoint:?} is not a public export key"),
            ));
        }
    }
    let mut assets = Vec::with_capacity(plugin.assets.len());
    let mut seen_assets = HashSet::new();
    let root = package_root.canonicalize().map_err(|error| {
        plugin_error(
            pkg,
            package_root,
            format!("cannot resolve package root: {error}"),
        )
    })?;
    for asset in &plugin.assets {
        let Some(relative) = clean_relative_path(asset) else {
            return Err(plugin_error(
                pkg,
                &config_path,
                format!("unsafe plugin asset path {asset:?}"),
            ));
        };
        if !seen_assets.insert(relative.clone()) {
            return Err(plugin_error(
                pkg,
                &config_path,
                format!("duplicate plugin asset {asset:?}"),
            ));
        }
        if relative == Path::new("lykn-plugin.json") {
            return Err(plugin_error(
                pkg,
                &config_path,
                "plugin asset collides with reserved lykn-plugin.json",
            ));
        }
        let path = package_root.join(&relative);
        let canonical = path
            .canonicalize()
            .map_err(|error| plugin_error(pkg, &path, format!("missing plugin asset: {error}")))?;
        if !canonical.starts_with(&root) {
            return Err(plugin_error(
                pkg,
                &path,
                "plugin asset resolves outside package root",
            ));
        }
        let metadata = fs::metadata(&canonical).map_err(|error| {
            plugin_error(pkg, &path, format!("cannot inspect plugin asset: {error}"))
        })?;
        if !metadata.is_file() {
            return Err(plugin_error(
                pkg,
                &path,
                "plugin asset is not a regular file",
            ));
        }
        assets.push(relative);
    }
    Ok(Some((exports, assets)))
}

fn copy_plugin_assets(
    package_root: &Path,
    destination: &Path,
    pkg: &PackageConfig,
    assets: &[PathBuf],
) -> Result<(), DistError> {
    for relative in assets {
        let source = package_root.join(relative);
        let target = destination.join(relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|error| DistError::Io {
                path: parent.to_path_buf(),
                source: error,
            })?;
        }
        fs::copy(&source, &target)
            .map_err(|error| plugin_error(pkg, &source, format!("cannot stage asset: {error}")))?;
    }
    Ok(())
}

fn workspace_packages(
    project_root: &Path,
    config: &config::ProjectConfig,
) -> Result<Vec<WorkspacePackage>, DistError> {
    let members = config::workspace_members(config);
    if members.is_empty() {
        return Err(DistError::EmptyWorkspace);
    }
    let mut packages = Vec::with_capacity(members.len());
    let mut names = HashSet::new();
    let mut short_names = HashSet::new();
    for member in members {
        let Some(member_path) = clean_relative_path(&member) else {
            return Err(DistError::WorkspaceIdentity {
                path: project_root.join("project.json"),
                message: format!("unsafe workspace member path {member:?}"),
            });
        };
        let source = project_root.join(member_path);
        let config = config::read_package_config(&source.join("deno.json"))?;
        let short_name = config::short_name(&config.name).to_string();
        if !names.insert(config.name.clone()) {
            return Err(DistError::WorkspaceIdentity {
                path: source.join("deno.json"),
                message: format!("duplicate package identity {:?}", config.name),
            });
        }
        if clean_relative_path(&short_name).is_none() || short_name.contains('/') {
            return Err(DistError::WorkspaceIdentity {
                path: source.join("deno.json"),
                message: format!("unsafe package output name {short_name:?}"),
            });
        }
        if !short_names.insert(short_name.clone()) {
            return Err(DistError::WorkspaceIdentity {
                path: source.join("deno.json"),
                message: format!("duplicate package output name {short_name:?}"),
            });
        }
        packages.push(WorkspacePackage {
            member,
            source,
            config,
            short_name,
        });
    }
    Ok(packages)
}

fn nested_workspace_members(
    package: &WorkspacePackage,
    packages: &[WorkspacePackage],
) -> Result<Vec<NestedWorkspaceMember>, DistError> {
    let package_root = package
        .source
        .canonicalize()
        .map_err(|source| DistError::Io {
            path: package.source.clone(),
            source,
        })?;
    let mut nested = Vec::new();
    for candidate in packages {
        if candidate.member == package.member {
            continue;
        }
        let root = candidate
            .source
            .canonicalize()
            .map_err(|source| DistError::Io {
                path: candidate.source.clone(),
                source,
            })?;
        if root != package_root && root.starts_with(&package_root) {
            let Ok(relative) = root.strip_prefix(&package_root).map(Path::to_path_buf) else {
                continue;
            };
            nested.push(NestedWorkspaceMember {
                root,
                relative,
                name: candidate.member.clone(),
            });
        }
    }
    nested.sort_by(|left, right| left.root.cmp(&right.root));
    Ok(nested)
}

/// Resolve a live source plugin export using the publisher's validators.
///
/// This checks workspace identity, plugin metadata, export admission, live
/// source/output collisions and declared assets without building or writing.
pub fn plugin_source_entrypoint(
    project_root: &Path,
    project: &config::ProjectConfig,
    package_name: &str,
    public_key: &str,
) -> Result<PluginSourceEntrypoint, DistError> {
    let selected = plugin_source_installation(project_root, project, package_name, public_key)?;
    Ok(PluginSourceEntrypoint {
        short_name: selected.short_name,
        output: selected.output,
    })
}

/// Enumerate every plugin-advertising workspace package without building or writing.
pub fn plugin_source_candidates(
    project_root: &Path,
    project: &config::ProjectConfig,
) -> Result<Vec<PluginSourceCandidate>, DistError> {
    let packages = workspace_packages(project_root, project)?;
    let mut candidates = Vec::new();
    for package in &packages {
        let Some((exports, assets)) = validate_plugin(&package.source, &package.config)? else {
            continue;
        };
        let plugin = package.config.lykn.plugin.as_ref().ok_or_else(|| {
            plugin_error(
                &package.config,
                &package.source.join("deno.json"),
                "package has no lykn.plugin descriptor",
            )
        })?;
        let nested_members = nested_workspace_members(package, &packages)?;
        let outputs = live_js_outputs(&package.source, &package.config, &assets, &nested_members)?;
        for key in &plugin.entrypoints {
            let target = exports.get(key).ok_or_else(|| {
                plugin_error(
                    &package.config,
                    &package.source.join("deno.json"),
                    format!("missing public export key {key:?}"),
                )
            })?;
            if !outputs.contains(&target.output) {
                return Err(plugin_error(
                    &package.config,
                    &target.source,
                    format!(
                        "selected export output {} is not live",
                        target.output.display()
                    ),
                ));
            }
        }
        candidates.push(PluginSourceCandidate {
            package: package.config.name.clone(),
            short_name: package.short_name.clone(),
            entrypoints: plugin.entrypoints.clone(),
            plugin: plugin.clone(),
        });
    }
    Ok(candidates)
}

/// Validate one selected local plugin export and return its source assets.
pub fn plugin_source_installation(
    project_root: &Path,
    project: &config::ProjectConfig,
    package_name: &str,
    public_key: &str,
) -> Result<PluginSourceInstallation, DistError> {
    let packages = workspace_packages(project_root, project)?;
    let package = packages
        .iter()
        .find(|package| package.config.name == package_name)
        .ok_or_else(|| DistError::WorkspaceIdentity {
            path: project_root.join("project.json"),
            message: format!("workspace has no package {package_name:?}"),
        })?;
    let Some((exports, assets)) = validate_plugin(&package.source, &package.config)? else {
        return Err(plugin_error(
            &package.config,
            &package.source.join("deno.json"),
            "package has no lykn.plugin descriptor",
        ));
    };
    let plugin = package.config.lykn.plugin.as_ref().ok_or_else(|| {
        plugin_error(
            &package.config,
            &package.source.join("deno.json"),
            "package has no lykn.plugin descriptor",
        )
    })?;
    if !plugin.entrypoints.iter().any(|key| key == public_key) {
        return Err(plugin_error(
            &package.config,
            &package.source.join("deno.json"),
            format!("export key {public_key:?} is not an admitted plugin entrypoint"),
        ));
    }
    let nested_members = nested_workspace_members(package, &packages)?;
    let outputs = live_js_outputs(&package.source, &package.config, &assets, &nested_members)?;
    let target = exports.get(public_key).ok_or_else(|| {
        plugin_error(
            &package.config,
            &package.source.join("deno.json"),
            format!("missing public export key {public_key:?}"),
        )
    })?;
    if !outputs.contains(&target.output) {
        return Err(plugin_error(
            &package.config,
            &target.source,
            format!(
                "selected export output {} is not live",
                target.output.display()
            ),
        ));
    }
    Ok(PluginSourceInstallation {
        short_name: package.short_name.clone(),
        output: target.output.clone(),
        package_root: package.source.canonicalize().map_err(|error| {
            plugin_error(
                &package.config,
                &package.source,
                format!("cannot resolve package root: {error}"),
            )
        })?,
        assets,
    })
}

/// Require the selected built program and every declared asset to be regular
/// files confined to the expected workspace build output. Built assets must
/// still match their admitted source bytes.
pub fn validate_plugin_build_outputs(
    project_root: &Path,
    package: &PackageConfig,
    installation: &PluginSourceInstallation,
) -> Result<PathBuf, DistError> {
    let provider = project_root.canonicalize().map_err(|error| {
        plugin_error(
            package,
            project_root,
            format!("cannot resolve provider root: {error}"),
        )
    })?;
    let build_root = provider
        .join("target/lykn/build")
        .join(&installation.short_name);
    let canonical_build = build_root.canonicalize().map_err(|error| {
        plugin_error(
            package,
            &build_root,
            format!("provider output is missing; run `lykn build` in the provider: {error}"),
        )
    })?;
    if !canonical_build.starts_with(&provider) {
        return Err(plugin_error(
            package,
            &build_root,
            "provider output resolves outside provider root",
        ));
    }
    let check_file = |relative: &Path, label: &str| -> Result<PathBuf, DistError> {
        let path = canonical_build.join(relative);
        let canonical = path.canonicalize().map_err(|error| {
            plugin_error(
                package,
                &path,
                format!("{label} is missing; run `lykn build` in the provider: {error}"),
            )
        })?;
        if !canonical.starts_with(&canonical_build) || !canonical.starts_with(&provider) {
            return Err(plugin_error(
                package,
                &path,
                format!("{label} resolves outside provider build output"),
            ));
        }
        let metadata = fs::metadata(&canonical).map_err(|error| {
            plugin_error(
                package,
                &canonical,
                format!("cannot inspect {label}: {error}"),
            )
        })?;
        if !metadata.is_file() {
            return Err(plugin_error(
                package,
                &canonical,
                format!("{label} is not a regular file"),
            ));
        }
        Ok(canonical)
    };
    let program = check_file(&installation.output, "built plugin program")?;
    for asset in &installation.assets {
        let source = installation
            .package_root
            .join(asset)
            .canonicalize()
            .map_err(|error| {
                plugin_error(
                    package,
                    &installation.package_root.join(asset),
                    format!("admitted source asset is no longer available: {error}"),
                )
            })?;
        if !source.starts_with(&installation.package_root)
            || !fs::metadata(&source).is_ok_and(|metadata| metadata.is_file())
        {
            return Err(plugin_error(
                package,
                &source,
                "admitted source asset is no longer a confined regular file",
            ));
        }
        let built = check_file(asset, "built plugin asset")?;
        let source_bytes = fs::read(&source).map_err(|error| {
            plugin_error(
                package,
                &source,
                format!("cannot read source asset: {error}"),
            )
        })?;
        let built_bytes = fs::read(&built).map_err(|error| {
            plugin_error(package, &built, format!("cannot read built asset: {error}"))
        })?;
        if source_bytes != built_bytes {
            return Err(plugin_error(
                package,
                &built,
                "built plugin asset differs from the admitted source asset; run `lykn build` again",
            ));
        }
    }
    Ok(program)
}

fn root_import_error(
    project_root: &Path,
    alias: &str,
    target: &str,
    message: impl Into<String>,
) -> DistError {
    DistError::RootImport {
        path: project_root.join("project.json"),
        alias: alias.to_owned(),
        target: target.to_owned(),
        message: message.into(),
    }
}

fn external_runtime_target(target: &str) -> bool {
    ["npm:", "jsr:", "https://", "http://"]
        .iter()
        .any(|scheme| target.starts_with(scheme))
}

// Check every existing component, including dangling symlinks, before any
// compiler output can follow a mapped build path outside the workspace.
fn validate_mapped_build_path(canonical_root: &Path, relative: &Path) -> Result<(), &'static str> {
    let mut current = canonical_root.to_path_buf();
    for component in relative.components() {
        current.push(component);
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err("mapped build target or ancestor is a symlink");
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => break,
            Err(_) => return Err("cannot inspect mapped build target or ancestor"),
        }
    }
    Ok(())
}

// Root aliases describe the whole relocated workspace. Resolve them against
// source ownership, never against possibly stale build directory contents.
fn staged_runtime_imports(
    project_root: &Path,
    imports: &IndexMap<String, String>,
    packages: &[WorkspacePackage],
) -> Result<IndexMap<String, String>, DistError> {
    let mut staged = IndexMap::new();
    let mut compatibility = Vec::new();
    for (alias, target) in imports {
        if external_runtime_target(target) {
            staged.insert(alias.clone(), target.clone());
            continue;
        }
        let invalid = |message: &str| root_import_error(project_root, alias, target, message);
        if !target.starts_with("./") || target.contains(['?', '#', '%']) {
            return Err(invalid("unsupported local target"));
        }
        let prefix = alias.ends_with('/');
        if prefix != target.ends_with('/') {
            return Err(invalid("alias and target must agree on directory prefix"));
        }
        let path = clean_relative_path(target.trim_end_matches('/'))
            .ok_or_else(|| invalid("unsafe local target"))?;
        let mut owners = Vec::new();
        for package in packages {
            let Some(member) = clean_relative_path(&package.member) else {
                continue;
            };
            if !(member.starts_with("packages") || member.starts_with("lib")) {
                continue;
            }
            let build = PathBuf::from("target/lykn/build").join(&package.short_name);
            for (base, built) in [(&member, false), (&build, true)] {
                if let Ok(relative) = path.strip_prefix(base) {
                    owners.push((
                        base.components().count(),
                        package,
                        relative.to_path_buf(),
                        built,
                    ));
                }
            }
        }
        owners.sort_by_key(|owner| std::cmp::Reverse(owner.0));
        let Some((depth, package, relative, built)) = owners.first() else {
            return Err(invalid(
                "target is outside registered source and build namespaces",
            ));
        };
        if owners.get(1).is_some_and(|next| next.0 == *depth) {
            return Err(invalid("ambiguous workspace owner"));
        }
        if package.config.lykn.kind == PackageKind::MacroModule {
            continue;
        }
        let nested = nested_workspace_members(package, packages)?;
        let entries = package_js_output_sources(&package.source, &nested)?;
        let canonical_root = project_root
            .canonicalize()
            .map_err(|source| DistError::Io {
                path: project_root.to_path_buf(),
                source,
            })?;
        if *built {
            validate_mapped_build_path(&canonical_root, &path).map_err(invalid)?;
        }
        let member = clean_relative_path(&package.member)
            .ok_or_else(|| invalid("unsafe workspace member"))?;
        let source_root = canonical_root.join(member);
        let source_relative_target = if *built && !prefix {
            let mut candidates = entries.iter().filter(|(source, output)| {
                output == relative
                    || source
                        .strip_prefix(&package.source)
                        .is_ok_and(|p| p == relative)
            });
            let Some((source, _)) = candidates.next() else {
                return Err(invalid("target has no live owned JavaScript output"));
            };
            if candidates.next().is_some() {
                return Err(invalid("target has multiple live owned JavaScript outputs"));
            }
            source
                .strip_prefix(&package.source)
                .map_err(|_| invalid("invalid source inventory"))?
        } else {
            relative.as_path()
        };
        let source_target = source_root.join(source_relative_target);
        let canonical_target = source_target
            .canonicalize()
            .map_err(|_| invalid("source target does not exist"))?;
        if canonical_target != source_target || !canonical_target.starts_with(&source_root) {
            return Err(invalid("target resolves through a symlink"));
        }
        if nested
            .iter()
            .any(|member| canonical_target.starts_with(&member.root))
        {
            return Err(invalid("target belongs to a nested workspace member"));
        }
        let mut matches = Vec::new();
        for (source, output) in entries {
            let source_relative = source
                .strip_prefix(&package.source)
                .map_err(|_| invalid("invalid source inventory"))?;
            let matches_target = if prefix {
                source_relative.starts_with(relative) && source_relative != relative
            } else {
                source_relative == relative || (*built && output == *relative)
            };
            if matches_target {
                let expected = source_root.join(source_relative);
                if source.canonicalize().ok().as_ref() != Some(&expected) {
                    return Err(invalid("owned output resolves through a symlink"));
                }
                if *built {
                    let output_path = PathBuf::from("target/lykn/build")
                        .join(&package.short_name)
                        .join(&output);
                    validate_mapped_build_path(&canonical_root, &output_path).map_err(invalid)?;
                }
                matches.push(output);
            }
        }
        if matches.is_empty() || (!prefix && matches.len() != 1) {
            return Err(invalid("target has no unique live owned JavaScript output"));
        }
        let output = if prefix {
            if !canonical_target.is_dir() {
                return Err(invalid("prefix target is not a directory"));
            }
            relative.to_path_buf()
        } else {
            matches.remove(0)
        };
        let suffix = output.to_string_lossy().replace('\\', "/");
        let destination = if prefix {
            if suffix.is_empty() {
                format!("./{}/", package.short_name)
            } else {
                format!("./{}/{suffix}/", package.short_name)
            }
        } else {
            format!("./{}/{suffix}", package.short_name)
        };
        staged.insert(alias.clone(), destination.clone());
        if prefix
            && (target.starts_with("./packages/") || target.starts_with("./target/lykn/build/"))
        {
            compatibility.push((format!("@lykn/{alias}"), destination, alias, target));
        }
    }
    for (alias, destination, original, target) in compatibility {
        if staged
            .get(&alias)
            .is_some_and(|existing| existing != &destination)
        {
            return Err(root_import_error(
                project_root,
                original,
                target,
                format!("incompatible generated alias {alias:?}"),
            ));
        }
        staged.insert(alias, destination);
    }
    Ok(staged)
}

fn member_import_error(
    package: &WorkspacePackage,
    alias: &str,
    target: &str,
    message: impl Into<String>,
) -> DistError {
    DistError::MemberImport {
        path: package.source.join("deno.json"),
        alias: alias.to_owned(),
        target: target.to_owned(),
        message: message.into(),
    }
}

// A member map is relative to its own generated directory. Resolve against
// live source ownership so a fresh build need not already contain the output.
fn staged_member_target(
    package: &WorkspacePackage,
    packages: &[WorkspacePackage],
    alias: &str,
    target: &str,
) -> Result<String, DistError> {
    let invalid = |message: &str| member_import_error(package, alias, target, message);
    if external_runtime_target(target) {
        return Ok(target.to_owned());
    }
    if !target.starts_with("./") || target.contains(['?', '#', '%', '\\']) {
        return Err(invalid("unsupported local target"));
    }
    let prefix = alias.ends_with('/');
    if prefix != target.ends_with('/') {
        return Err(invalid("alias and target must agree on directory prefix"));
    }
    let relative = if target == "./" {
        PathBuf::new()
    } else {
        clean_relative_path(target.trim_end_matches('/'))
            .ok_or_else(|| invalid("unsafe local target"))?
    };
    let root = package
        .source
        .canonicalize()
        .map_err(|_| invalid("cannot resolve member root"))?;
    validate_mapped_build_path(&root, &relative)
        .map_err(|_| invalid("target or ancestor is symlinked or cannot be inspected"))?;
    let source_target = root.join(&relative);
    let canonical = source_target.canonicalize();
    // An emitted .js spelling may name a live Lykn source whose output does
    // not yet exist. Its corresponding source is checked in the inventory.
    if prefix
        && !canonical
            .as_ref()
            .is_ok_and(|path| path == &source_target && path.is_dir())
    {
        return Err(invalid(
            "prefix target is missing, symlinked or not a directory",
        ));
    }
    if canonical.as_ref().is_ok_and(|path| path != &source_target) {
        return Err(invalid("target resolves through a symlink"));
    }
    let nested = nested_workspace_members(package, packages)?;
    if nested
        .iter()
        .any(|member| source_target.starts_with(&member.root))
    {
        return Err(invalid("target belongs to a nested workspace member"));
    }
    let entries = package_js_output_sources(&package.source, &nested)?;
    let mut matches = Vec::new();
    let mut outputs = HashSet::new();
    for (source, output) in entries {
        let source_relative = source
            .strip_prefix(&package.source)
            .map_err(|_| invalid("invalid source inventory"))?;
        let selected = if prefix {
            source_relative.starts_with(&relative)
        } else {
            source_relative == relative || output == relative
        };
        if !selected {
            continue;
        }
        if source.canonicalize().ok().as_ref() != Some(&root.join(source_relative)) {
            return Err(invalid("owned output resolves through a symlink"));
        }
        if !outputs.insert(output.clone()) {
            return Err(invalid("target has ambiguous live JavaScript outputs"));
        }
        matches.push(output);
    }
    if matches.is_empty() || (!prefix && matches.len() != 1) {
        return Err(invalid("target has no unique live owned JavaScript output"));
    }
    let output = if prefix { relative } else { matches.remove(0) };
    let suffix = output.to_string_lossy().replace('\\', "/");
    Ok(if prefix && suffix.is_empty() {
        "./".to_owned()
    } else if prefix {
        format!("./{suffix}/")
    } else {
        format!("./{suffix}")
    })
}

// Preserve each member's own map and add only aliases required by the
// root-driven legacy rewrite. Deno retains the root defaults at the root.
fn plan_member_overrides(
    project_root: &Path,
    packages: &[WorkspacePackage],
    root_imports: &IndexMap<String, String>,
) -> Result<Vec<IndexMap<String, String>>, DistError> {
    let mut plans = Vec::with_capacity(packages.len());
    for package in packages {
        let mut overrides = IndexMap::new();
        if package.config.lykn.kind != PackageKind::MacroModule {
            for (alias, target) in &package.config.imports {
                let staged = staged_member_target(package, packages, alias, target)?;
                overrides.insert(alias.clone(), staged);
            }
            let mut compatibility = Vec::new();
            for (alias, staged) in &overrides {
                for (root_alias, root_target) in root_imports {
                    if !root_alias.ends_with('/')
                        || !(root_target.starts_with("./packages/")
                            || root_target.starts_with("./target/lykn/build/"))
                    {
                        continue;
                    }
                    if alias.starts_with(root_alias) {
                        compatibility.push((
                            format!("@lykn/{alias}"),
                            staged.clone(),
                            alias.clone(),
                            root_alias.clone(),
                            root_target.clone(),
                        ));
                    } else if alias.ends_with('/') && root_alias.starts_with(alias) {
                        let suffix = &root_alias[alias.len()..];
                        compatibility.push((
                            format!("@lykn/{root_alias}"),
                            format!("{staged}{suffix}"),
                            alias.clone(),
                            root_alias.clone(),
                            root_target.clone(),
                        ));
                    }
                }
            }
            for (generated, staged, alias, root_alias, root_target) in compatibility {
                if overrides
                    .get(&generated)
                    .is_some_and(|existing| existing != &staged)
                {
                    let root = RootImportContext {
                        path: project_root.join("project.json"),
                        alias: root_alias,
                        target: root_target,
                    };
                    return Err(member_import_error(
                        package,
                        &alias,
                        &package.config.imports[&alias],
                        format!("incompatible generated alias {generated:?} (root {root})"),
                    ));
                }
                overrides.insert(generated, staged);
            }
        }
        plans.push(overrides);
    }
    Ok(plans)
}

fn staged_jsr_imports(
    imports: &IndexMap<String, String>,
    packages: &[WorkspacePackage],
) -> Result<IndexMap<String, String>, DistError> {
    let mut staged = IndexMap::new();
    for (alias, value) in imports {
        if value.starts_with("jsr:") || value.starts_with("npm:") {
            staged.insert(alias.clone(), value.clone());
            continue;
        }
        let is_prefix_alias = alias.ends_with('/');
        let normalized_value = value.trim_end_matches('/');
        let Some(value_path) = clean_relative_path(normalized_value) else {
            // Non-workspace aliases are not copied into a publishable import
            // map. If emitted runtime code uses one, the real JSR validation
            // reports it at the resolution boundary.
            continue;
        };
        for package in packages {
            if package.config.lykn.kind == PackageKind::MacroModule {
                continue;
            }
            let Some(member_package_path) = clean_relative_path(&package.member) else {
                continue;
            };
            let build_package_path = PathBuf::from("target/lykn/build").join(&package.short_name);
            let is_package_root =
                value_path == member_package_path || value_path == build_package_path;
            let relative_built_output = value_path.strip_prefix(&build_package_path).ok();
            if (is_prefix_alias && !is_package_root)
                || (!is_prefix_alias && !is_package_root && relative_built_output.is_none())
            {
                continue;
            }
            let package_exports = package_exports(&package.source, &package.config)?;
            if is_prefix_alias {
                let mut output_mappings = BTreeMap::<PathBuf, ()>::new();
                for target in package_exports.values() {
                    output_mappings.insert(target.output.clone(), ());
                }
                for output in output_mappings.into_keys() {
                    let Some(public_key) = preferred_public_export_key(&package_exports, &output)
                    else {
                        continue;
                    };
                    let public_suffix = if public_key == "." {
                        String::new()
                    } else {
                        format!("/{}", public_key.trim_start_matches("./"))
                    };
                    let specifier = format!(
                        "jsr:{}@{}{}",
                        package.config.name, package.config.version, public_suffix
                    );
                    let output = output.to_string_lossy().replace('\\', "/");
                    staged.insert(format!("{alias}{output}"), specifier);
                }
                continue;
            }

            let selected_key = if is_package_root {
                package_exports.get(".").map(|_| ".")
            } else if let Some(relative_output) = relative_built_output {
                preferred_public_export_key(&package_exports, relative_output)
            } else {
                None
            };
            if let Some(public_key) = selected_key {
                let public_suffix = if public_key == "." {
                    String::new()
                } else {
                    format!("/{}", public_key.trim_start_matches("./"))
                };
                staged.insert(
                    alias.clone(),
                    format!(
                        "jsr:{}@{}{}",
                        package.config.name, package.config.version, public_suffix
                    ),
                );
            }
        }
    }
    Ok(staged)
}

fn preferred_public_export_key<'a>(
    exports: &'a BTreeMap<String, ExportTarget>,
    output: &Path,
) -> Option<&'a str> {
    if exports
        .get(".")
        .is_some_and(|target| target.output.as_path() == output)
    {
        return Some(".");
    }
    exports
        .iter()
        .filter(|(_, target)| target.output.as_path() == output)
        .map(|(key, _)| key.as_str())
        .min()
}

fn live_js_outputs(
    package_root: &Path,
    pkg: &PackageConfig,
    assets: &[PathBuf],
    nested_members: &[NestedWorkspaceMember],
) -> Result<HashSet<PathBuf>, DistError> {
    let mut outputs = HashSet::new();
    for (path, output) in package_js_output_sources(package_root, nested_members)? {
        if !outputs.insert(output.clone()) {
            return Err(plugin_error(
                pkg,
                &path,
                format!("multiple live source files produce {}", output.display()),
            ));
        }
    }
    for asset in assets {
        if outputs.contains(asset)
            || matches!(
                asset.to_str(),
                Some(
                    "lykn-plugin.json"
                        | "deno.json"
                        | "package.json"
                        | "project.json"
                        | ".build-stamp"
                        | "README.md"
                        | "LICENSE"
                )
            )
        {
            return Err(plugin_error(
                pkg,
                &package_root.join(asset),
                "plugin asset collides with generated package output",
            ));
        }
    }
    Ok(outputs)
}

fn package_js_outputs(
    package_root: &Path,
    nested_members: &[NestedWorkspaceMember],
) -> Result<HashSet<PathBuf>, DistError> {
    Ok(package_js_output_sources(package_root, nested_members)?
        .into_iter()
        .map(|(_, output)| output)
        .collect())
}

fn package_js_output_sources(
    package_root: &Path,
    nested_members: &[NestedWorkspaceMember],
) -> Result<Vec<(PathBuf, PathBuf)>, DistError> {
    let mut sources = Vec::new();
    for path in package_files_owned_by_member(package_root, nested_members, |path| {
        path.extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| matches!(extension, "js" | "lykn" | "lyk"))
    })? {
        if !fs::metadata(&path).is_ok_and(|metadata| metadata.is_file()) {
            continue;
        }
        let relative = path.strip_prefix(package_root).unwrap_or(&path);
        let mut output = relative.to_path_buf();
        output.set_extension("js");
        sources.push((path, output));
    }
    Ok(sources)
}

fn write_plugin_descriptor(
    dist_dir: &Path,
    pkg: &PackageConfig,
    plugin: &PluginMetadata,
    exports: &BTreeMap<String, ExportTarget>,
) -> Result<(), DistError> {
    let entrypoints: BTreeMap<String, String> = plugin
        .entrypoints
        .iter()
        .filter_map(|key| {
            exports.get(key).map(|target| {
                (
                    key.clone(),
                    format!("./{}", target.output.to_string_lossy()),
                )
            })
        })
        .collect();
    let mut descriptor = serde_json::json!({
        "version": plugin.version,
        "package": pkg.name,
        "packageVersion": pkg.version,
        "entrypoints": entrypoints,
        "assets": plugin.assets,
    });
    if let Some(commands) = &plugin.commands {
        descriptor
            .as_object_mut()
            .expect("descriptor is an object")
            .insert("commands".to_owned(), serde_json::to_value(commands)?);
    }
    let content = serde_json::to_string_pretty(&descriptor)?;
    write_text(&dist_dir.join("lykn-plugin.json"), &format!("{content}\n"))
}

fn verify_plugin_outputs(
    root: &Path,
    pkg: &PackageConfig,
    exports: &BTreeMap<String, ExportTarget>,
    assets: &[PathBuf],
) -> Result<(), DistError> {
    for target in exports.values() {
        let output = root.join(&target.output);
        if !fs::metadata(&output).is_ok_and(|metadata| metadata.is_file()) {
            return Err(plugin_error(
                pkg,
                &target.source,
                format!(
                    "compiled export output {} was not produced",
                    output.display()
                ),
            ));
        }
    }
    for relative in assets {
        let output = root.join(relative);
        if !fs::metadata(&output).is_ok_and(|metadata| metadata.is_file()) {
            return Err(plugin_error(
                pkg,
                &output,
                format!("staged asset {} is missing", output.display()),
            ));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Import rewriting (Phase 3)
// ---------------------------------------------------------------------------

/// Rewrite workspace import paths in JavaScript source for npm compatibility.
///
/// For each workspace import entry in the import map (key ending in `/`,
/// value starting with `./packages/`), rewrites bare imports to use the
/// scoped `@lykn/` prefix.
///
/// For example, with an import map entry `"lang/": "./target/lykn/build/lang/"`,
/// this rewrites `from 'lang/reader.js'` to `from '@lykn/lang/reader.js'`.
fn rewrite_imports(source: &str, import_map: &IndexMap<String, String>) -> String {
    let mut result = source.to_string();
    for (key, value) in import_map {
        let is_workspace = key.ends_with('/')
            && (value.starts_with("./packages/") || value.starts_with("./target/lykn/build/"));
        if is_workspace {
            let pkg_name = key.trim_end_matches('/');
            let scoped = format!("@lykn/{pkg_name}/");

            // Rewrite single-quoted imports
            let from_single = format!("from '{key}");
            let to_single = format!("from '{scoped}");
            result = result.replace(&from_single, &to_single);

            // Rewrite double-quoted imports
            let from_double = format!("from \"{key}");
            let to_double = format!("from \"{scoped}");
            result = result.replace(&from_double, &to_double);
        }
    }
    result
}

// ---------------------------------------------------------------------------
// Per-kind builders
// ---------------------------------------------------------------------------

struct StageImports<'a> {
    plugin: Option<&'a IndexMap<String, String>>,
    root: Option<&'a IndexMap<String, String>>,
    member: Option<&'a IndexMap<String, String>>,
}

/// Stage a runtime package into `target/lykn/dist/<pkg>/` for publishing.
///
/// Reads compiled JS from `target/lykn/build/<pkg>/` (populated by
/// `build_project`), preserves bytes for plugin workspaces or applies the
/// legacy workspace rewrite otherwise, and generates metadata files.
fn stage_runtime(
    project_root: &Path,
    pkg_dir: &str,
    pkg_config: &config::PackageConfig,
    project_imports: &IndexMap<String, String>,
    imports: &StageImports<'_>,
    nested_members: &[NestedWorkspaceMember],
) -> Result<(), DistError> {
    let sname = config::short_name(&pkg_config.name);
    let dist_dir = project_root.join("target/lykn/dist").join(sname);
    let build_dir = project_root.join("target/lykn/build").join(sname);
    let pkg_path = project_root.join(pkg_dir);
    let plugin_payload = validate_plugin(&pkg_path, pkg_config)?;
    let current_outputs = if let Some((_, assets)) = &plugin_payload {
        live_js_outputs(&pkg_path, pkg_config, assets, nested_members)?
    } else {
        package_js_outputs(&pkg_path, nested_members)?
    };

    let emit_dts = pkg_config.lykn.emit_dts.unwrap_or(true);
    let generated_outputs =
        compile_lykn_sources(&pkg_path, &build_dir, emit_dts, nested_members, false)?;
    copy_js_to_build(&pkg_path, &build_dir, nested_members)?;
    if let Some((_, assets)) = &plugin_payload {
        copy_plugin_assets(&pkg_path, &build_dir, pkg_config, assets)?;
    }
    if let Some((exports, assets)) = &plugin_payload {
        verify_plugin_outputs(&build_dir, pkg_config, exports, assets)?;
    }
    prepare_dist_dir(&dist_dir)?;
    copy_js_files(
        &build_dir,
        &dist_dir,
        project_imports,
        &current_outputs,
        imports.plugin.is_some(),
    )?;
    if let Some((_, assets)) = &plugin_payload {
        copy_plugin_assets(&pkg_path, &dist_dir, pkg_config, assets)?;
    }
    if let Some((exports, assets)) = &plugin_payload {
        verify_plugin_outputs(&dist_dir, pkg_config, exports, assets)?;
    }
    let generated_declarations =
        copy_generated_dts(&build_dir, &dist_dir, &generated_outputs, emit_dts)?;
    generate_runtime_dts_stubs(&dist_dir)?;
    copy_root_files(project_root, &dist_dir);
    let public_exports = if let Some((exports, _)) = &plugin_payload {
        PublicExports::from_targets(exports, false)
    } else {
        ordinary_public_exports(&pkg_path, pkg_config, nested_members)?
    };
    let plugin_meta = pkg_config.lykn.plugin.as_ref().map(|_| &pkg_config.lykn);
    write_deno_json(
        &dist_dir,
        pkg_config,
        plugin_meta,
        Some(&public_exports.deno),
        imports.plugin.or(imports.member),
    )?;
    if let (Some(plugin), Some((exports, _))) =
        (pkg_config.lykn.plugin.as_ref(), plugin_payload.as_ref())
    {
        write_plugin_descriptor(&dist_dir, pkg_config, plugin, exports)?;
    }
    let assets = plugin_payload
        .as_ref()
        .map_or(&[][..], |(_, assets)| assets.as_slice());
    let files = admitted_files(
        &dist_dir,
        pkg_config,
        &current_outputs,
        &generated_declarations,
        assets,
        false,
        plugin_payload.is_some(),
    )?;
    verify_public_files(&dist_dir, pkg_config, &public_exports, &files)?;
    write_package_json(&dist_dir, pkg_config, imports.root, &public_exports, &files)?;
    write_build_stamp(&dist_dir)?;

    Ok(())
}

/// Stage a macro module package into `target/lykn/dist/<pkg>/` for publishing.
///
/// Copies ALL files (`.lykn` + `.js`) from source and generates a `mod.js` stub.
fn stage_macro_module(
    project_root: &Path,
    pkg_dir: &str,
    pkg_config: &config::PackageConfig,
    nested_members: &[NestedWorkspaceMember],
) -> Result<(), DistError> {
    let sname = config::short_name(&pkg_config.name);
    let dist_dir = project_root.join("target/lykn/dist").join(sname);
    let pkg_path = project_root.join(pkg_dir);

    prepare_dist_dir(&dist_dir)?;
    copy_all_files(&pkg_path, &dist_dir, nested_members)?;

    let build_dir = project_root.join("target/lykn/build").join(sname);
    if build_dir.exists() {
        let current_outputs = package_js_outputs(&pkg_path, nested_members)?;
        copy_js_to_dist_from_build(&build_dir, &dist_dir, nested_members, &current_outputs)?;
    }

    let stub = format!("export const VERSION = \"{}\";\n", pkg_config.version);
    write_text(&dist_dir.join("mod.js"), &stub)?;
    generate_dts_stubs(&dist_dir)?;

    copy_root_files(project_root, &dist_dir);
    write_deno_json(&dist_dir, pkg_config, Some(&pkg_config.lykn), None, None)?;
    let mut targets = BTreeMap::new();
    targets.insert(".".to_owned(), PathBuf::from("mod.js"));
    let public_exports = PublicExports {
        deno: serde_json::Value::String("./mod.js".to_owned()),
        targets,
    };
    let mut outputs = package_js_outputs(&pkg_path, nested_members)?;
    outputs.insert(PathBuf::from("mod.js"));
    let files = admitted_files(
        &dist_dir,
        pkg_config,
        &outputs,
        &HashSet::new(),
        &[],
        true,
        false,
    )?;
    verify_public_files(&dist_dir, pkg_config, &public_exports, &files)?;
    write_package_json(&dist_dir, pkg_config, None, &public_exports, &files)?;
    write_build_stamp(&dist_dir)?;

    Ok(())
}

/// Stage a tooling package (same behavior as runtime).
fn stage_tooling(
    project_root: &Path,
    pkg_dir: &str,
    pkg_config: &config::PackageConfig,
    project_imports: &IndexMap<String, String>,
    imports: &StageImports<'_>,
    nested_members: &[NestedWorkspaceMember],
) -> Result<(), DistError> {
    stage_runtime(
        project_root,
        pkg_dir,
        pkg_config,
        project_imports,
        imports,
        nested_members,
    )
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Validate the package's emitted JavaScript namespace before writing output.
/// Lykn source modules share the `.js` namespace with handwritten JavaScript,
/// so their output paths must be unique before an incremental build can reuse
/// or replace any artifacts.
fn source_module_inventory(
    pkg_path: &Path,
    nested_members: &[NestedWorkspaceMember],
) -> Result<HashSet<PathBuf>, DistError> {
    let package_root = pkg_path.canonicalize().map_err(|source| DistError::Io {
        path: pkg_path.to_path_buf(),
        source,
    })?;
    let mut outputs = BTreeMap::<PathBuf, PathBuf>::new();
    let mut sources = HashSet::new();

    for path in package_files_owned_by_member(pkg_path, nested_members, |path| {
        path.extension()
            .is_some_and(|extension| matches!(extension.to_str(), Some("lykn" | "lyk" | "js")))
    })? {
        let relative = path.strip_prefix(pkg_path).unwrap_or(&path).to_path_buf();
        let is_source = relative
            .extension()
            .is_some_and(|extension| matches!(extension.to_str(), Some("lykn" | "lyk")));
        if is_source {
            let canonical = path.canonicalize().map_err(|source| DistError::Io {
                path: path.clone(),
                source,
            })?;
            if !canonical.starts_with(&package_root) {
                return Err(DistError::SourceModuleImport {
                    importer: path,
                    message:
                        "Lykn source path resolves through a symlink outside its workspace member"
                            .to_owned(),
                });
            }
        }
        let output = relative.with_extension("js");
        if let Some(previous) = outputs.insert(output.clone(), relative.clone()) {
            return Err(DistError::SourceModuleImport {
                importer: path,
                message: format!(
                    "{} and {} both emit {}",
                    previous.display(),
                    relative.display(),
                    output.display()
                ),
            });
        }
        if is_source {
            sources.insert(relative);
        }
    }

    Ok(sources)
}

/// Resolve literal runtime module operands against the current package and
/// rewrite source-language suffixes to their mirrored JavaScript outputs.
/// Compiler-only calls never pass through this package-aware transformation.
fn resolve_source_module_specifier(
    specifier: &str,
    importer: &Path,
    pkg_path: &Path,
    sources: &HashSet<PathBuf>,
    nested_members: &[NestedWorkspaceMember],
) -> Result<Option<String>, DistError> {
    if !(specifier.starts_with("./") || specifier.starts_with("../"))
        || !(specifier.ends_with(".lykn") || specifier.ends_with(".lyk"))
    {
        return Ok(None);
    }

    let original = specifier;
    if original.contains('\\')
        || original.contains('?')
        || original.contains('#')
        || original.contains('%')
    {
        return Err(DistError::SourceModuleImport {
            importer: importer.to_path_buf(),
            message: format!("unsupported local module specifier {original:?}"),
        });
    }
    let importer_relative = importer.strip_prefix(pkg_path).unwrap_or(importer);
    let mut normalized = importer_relative
        .parent()
        .unwrap_or(Path::new(""))
        .to_path_buf();
    for component in Path::new(&original).components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::Normal(part) => normalized.push(part),
            std::path::Component::ParentDir => {
                if !normalized.pop() {
                    return Err(DistError::SourceModuleImport {
                        importer: importer.to_path_buf(),
                        message: format!(
                            "local module specifier {original:?} escapes its workspace member"
                        ),
                    });
                }
            }
            _ => {
                return Err(DistError::SourceModuleImport {
                    importer: importer.to_path_buf(),
                    message: format!("unsupported local module specifier {original:?}"),
                });
            }
        }
    }
    let target_path = pkg_path.join(&normalized);
    let canonical_root = pkg_path.canonicalize().map_err(|source| DistError::Io {
        path: pkg_path.to_path_buf(),
        source,
    })?;
    let canonical_target =
        target_path
            .canonicalize()
            .map_err(|_| DistError::SourceModuleImport {
                importer: importer.to_path_buf(),
                message: format!("local Lykn module {original:?} does not exist"),
            })?;
    if !canonical_target.starts_with(&canonical_root) {
        return Err(DistError::SourceModuleImport {
            importer: importer.to_path_buf(),
            message: format!(
                "local module specifier {original:?} resolves through a symlink outside its workspace member"
            ),
        });
    }
    if let Some(member) = nested_members
        .iter()
        .find(|member| canonical_target.starts_with(&member.root))
    {
        return Err(DistError::SourceModuleImport {
            importer: importer.to_path_buf(),
            message: format!(
                "local Lykn module {original:?} belongs to nested workspace member {:?}",
                member.name
            ),
        });
    }
    if !sources.contains(&normalized) {
        return Err(DistError::SourceModuleImport {
            importer: importer.to_path_buf(),
            message: format!(
                "local Lykn module {original:?} is not part of this workspace member's source inventory"
            ),
        });
    }
    Ok(Some(format!(
        "{}.js",
        original.rsplit_once('.').map_or(original, |(stem, _)| stem)
    )))
}

/// Validate every source module and compile changed `.lykn`/`.lyk` outputs.
/// Existing outputs are reused only when both timestamps and emitted bytes
/// agree; this also repairs artifacts produced by earlier compiler versions.
/// Compiled output goes to `build_dir`, not next to source.
fn compile_lykn_sources(
    pkg_path: &Path,
    build_dir: &Path,
    emit_dts: bool,
    nested_members: &[NestedWorkspaceMember],
    stable_host_hints: bool,
) -> Result<HashSet<PathBuf>, DistError> {
    for member in nested_members {
        let nested_output = build_dir.join(&member.relative);
        if nested_output.exists() {
            fs::remove_dir_all(&nested_output).map_err(|source| DistError::Io {
                path: nested_output,
                source,
            })?;
        }
    }
    let sources = match source_module_inventory(pkg_path, nested_members) {
        Ok(sources) => sources,
        Err(error) => {
            // This directory contains only generated artifacts. Removing it
            // prevents a previously successful build from surviving a newly
            // discovered source/output collision or unsafe source edge.
            let _ = fs::remove_dir_all(build_dir);
            return Err(error);
        }
    };
    let sources = std::sync::Arc::new(sources);
    let generated_outputs = sources
        .iter()
        .map(|path| {
            let relative = path.strip_prefix(pkg_path).unwrap_or(path);
            let mut output = relative.to_path_buf();
            output.set_extension("js");
            output
        })
        .collect::<HashSet<_>>();
    let imports: Option<std::collections::HashMap<String, String>> =
        config::read_project_config_optional().map(|c| c.imports.into_iter().collect());

    fs::create_dir_all(build_dir).map_err(|e| DistError::Io {
        path: build_dir.to_path_buf(),
        source: e,
    })?;

    for path in package_files_owned_by_member(pkg_path, nested_members, |p| {
        p.extension().is_some_and(|e| e == "lykn" || e == "lyk")
    })? {
        let relative = path.strip_prefix(pkg_path).unwrap_or(&path);
        let js_path = build_dir.join(relative).with_extension("js");
        let needs_compile = !js_path.exists()
            || fs::metadata(&path)
                .and_then(|src| fs::metadata(&js_path).map(|dst| (src, dst)))
                .and_then(|(src, dst)| Ok(src.modified()? > dst.modified()?))
                .unwrap_or(true);

        {
            let source = fs::read_to_string(&path).map_err(|e| DistError::Io {
                path: path.clone(),
                source: e,
            })?;
            let forms = lykn_lang::reader::read(&source).map_err(|e| DistError::Io {
                path: path.clone(),
                source: std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()),
            })?;
            let expanded = lykn_lang::expander::expand(forms, Some(&path), imports.as_ref())
                .map_err(|e| DistError::Io {
                    path: path.clone(),
                    source: std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()),
                })?;
            let resolved = lykn_lang::resolver::resolve(&expanded);
            if let Some(diagnostics) = crate::validation::first_compile_validation_group(&resolved)
            {
                return Err(DistError::Language {
                    path: path.clone(),
                    source: lykn_lang::error::LyknError::Classify(diagnostics[0].clone()),
                });
            }
            // DD-58 strict for `.lykn` surface packages; `.lyk` exempt.
            let is_lyk = path.extension().is_some_and(|e| e == "lyk");
            let classify_opts = lykn_lang::classifier::ClassifierOptions {
                strict: !is_lyk,
                kernel_only: false,
            };
            let classified = lykn_lang::classifier::classify_with_options(&resolved, classify_opts)
                .map_err(|mut diags| DistError::Language {
                    path: path.clone(),
                    source: lykn_lang::error::LyknError::Classify(diags.remove(0)),
                })?;
            let analysis = if classify_opts.strict && !classify_opts.kernel_only {
                lykn_lang::analysis::analyze_strict_source(classified)
            } else {
                lykn_lang::analysis::analyze(classified)
            };
            let unit = analysis.map_err(|failure| {
                let msg = failure
                    .diagnostics()
                    .iter()
                    .filter(|d| d.severity == lykn_lang::diagnostics::Severity::Error)
                    .map(|d| format!("{d}"))
                    .collect::<Vec<_>>()
                    .join("\n");
                DistError::Io {
                    path: path.clone(),
                    source: std::io::Error::new(std::io::ErrorKind::InvalidData, msg),
                }
            })?;
            let importer = path.clone();
            let package_path = pkg_path.to_path_buf();
            let source_inventory = std::sync::Arc::clone(&sources);
            let nested_members = nested_members.to_vec();
            let resolver: lykn_lang::codegen::format::ModuleSpecifierResolver =
                std::sync::Arc::new(move |specifier: &str, span| {
                    match resolve_source_module_specifier(
                        specifier,
                        &importer,
                        &package_path,
                        source_inventory.as_ref(),
                        &nested_members,
                    ) {
                        Ok(resolved) => Ok(resolved),
                        Err(error) => Err(lykn_lang::error::LyknError::Codegen(
                            lykn_lang::diagnostics::Diagnostic {
                                severity: lykn_lang::diagnostics::Severity::Error,
                                message: error.to_string(),
                                span,
                                suggestion: None,
                            },
                        )),
                    }
                });
            let native_stable_runtime = stable_host_hints && !is_lyk;
            let js_result = if native_stable_runtime {
                lykn_lang::emitter::emit_stable_host_module_js(&unit, resolver)
            } else {
                let kernel = lykn_lang::emitter::emit(&unit, false).map_err(|source| {
                    DistError::Language {
                        path: path.clone(),
                        source,
                    }
                })?;
                lykn_lang::codegen::emit_module_js_with_resolver(&kernel, resolver)
            };
            let js = match js_result {
                Ok(js) => js,
                Err(source) => {
                    let _ = fs::remove_dir_all(build_dir);
                    return Err(DistError::Language {
                        path: path.clone(),
                        source,
                    });
                }
            };
            let output_changed = fs::read_to_string(&js_path)
                .map(|existing| existing != js)
                .unwrap_or(true);
            if needs_compile || output_changed {
                write_text(&js_path, &js)?;
            }

            if emit_dts {
                let file_str = path.display().to_string();
                let (dts_content, dts_warnings) =
                    lykn_lang::emitter::dts::emit_dts_module(&unit, &file_str);
                for w in &dts_warnings {
                    eprintln!("{w}");
                }
                if !dts_content.is_empty() {
                    write_generated_dts(&js_path, &dts_content)?;
                } else {
                    remove_generated_dts(&js_path)?;
                }
            } else {
                remove_generated_dts(&js_path)?;
            }
        }
    }
    Ok(generated_outputs)
}

/// Remove a compiler-owned declaration paired with a Lykn output.
fn remove_generated_dts(js_path: &Path) -> Result<(), DistError> {
    let dts_path = js_path.with_extension("d.ts");
    match fs::remove_file(&dts_path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(DistError::Io {
            path: dts_path,
            source,
        }),
    }
}

/// Refresh one compiler-owned declaration without following stale symlinks.
fn write_generated_dts(js_path: &Path, contents: &str) -> Result<(), DistError> {
    let dts_path = js_path.with_extension("d.ts");
    match fs::symlink_metadata(&dts_path) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            fs::remove_file(&dts_path).map_err(|source| DistError::Io {
                path: dts_path.clone(),
                source,
            })?;
        }
        Ok(metadata) if !metadata.file_type().is_file() => {
            return Err(DistError::Io {
                path: dts_path.clone(),
                source: std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "compiler declaration path is not a regular file",
                ),
            });
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(source) => {
            return Err(DistError::Io {
                path: dts_path,
                source,
            });
        }
    }
    if fs::read_to_string(&dts_path).is_ok_and(|existing| existing == contents) {
        return Ok(());
    }
    write_text(&dts_path, contents)
}

/// Copy handwritten `.js` files from the package directory into `build_dir`.
/// Current source replaces older compiler output even when the cached target
/// has a newer timestamp, while newer byte-identical source refreshes stale
/// cached output for the compiler's mtime freshness guard.
fn copy_js_to_build(
    pkg_path: &Path,
    build_dir: &Path,
    nested_members: &[NestedWorkspaceMember],
) -> Result<(), DistError> {
    fs::create_dir_all(build_dir).map_err(|e| DistError::Io {
        path: build_dir.to_path_buf(),
        source: e,
    })?;

    for path in package_files_owned_by_member(pkg_path, nested_members, |p| {
        p.extension().is_some_and(|e| e == "js")
    })? {
        let relative = path.strip_prefix(pkg_path).unwrap_or(&path);
        let target = build_dir.join(relative);
        let source_bytes = fs::read(&path).map_err(|source| DistError::Io {
            path: path.clone(),
            source,
        })?;
        let target_matches =
            fs::read(&target).is_ok_and(|target_bytes| target_bytes == source_bytes);
        let source_is_newer = fs::metadata(&path)
            .and_then(|source| fs::metadata(&target).map(|target| (source, target)))
            .and_then(|(source, target)| Ok(source.modified()? > target.modified()?))
            .unwrap_or(true);

        if !target_matches || source_is_newer {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|e| DistError::Io {
                    path: parent.to_path_buf(),
                    source: e,
                })?;
            }
            fs::copy(&path, &target).map_err(|e| DistError::Io {
                path: path.clone(),
                source: e,
            })?;
        }
    }
    Ok(())
}

/// Remove and recreate the dist directory for a package.
fn prepare_dist_dir(dist_dir: &Path) -> Result<(), DistError> {
    let _ = fs::remove_dir_all(dist_dir);
    fs::create_dir_all(dist_dir).map_err(|e| DistError::Io {
        path: dist_dir.to_path_buf(),
        source: e,
    })
}

/// Copy live `.js` files from the build directory to dist.
///
/// Plugin workspaces preserve compiled bytes because their staged import map
/// resolves the original workspace aliases. Ordinary workspaces retain the
/// legacy text-based rewrite for npm compatibility.
fn copy_js_files(
    src: &Path,
    dst: &Path,
    project_imports: &IndexMap<String, String>,
    live_outputs: &HashSet<PathBuf>,
    preserve_bytes: bool,
) -> Result<(), DistError> {
    for path in package_files(src, |p| p.extension().is_some_and(|e| e == "js"))? {
        let relative = path.strip_prefix(src).unwrap_or(&path);
        if !live_outputs.contains(relative) {
            continue;
        }
        let target = dst.join(relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|source| DistError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        if preserve_bytes {
            fs::copy(&path, &target).map_err(|source| DistError::Io {
                path: path.clone(),
                source,
            })?;
        } else {
            let content = fs::read_to_string(&path).map_err(|source| DistError::Io {
                path: path.clone(),
                source,
            })?;
            let rewritten = rewrite_imports(&content, project_imports);
            write_text(&target, &rewritten)?;
        }
    }
    Ok(())
}

/// Copy declarations freshly generated for current, package-owned Lykn outputs.
fn copy_generated_dts(
    build_dir: &Path,
    dist_dir: &Path,
    generated_outputs: &HashSet<PathBuf>,
    emit_dts: bool,
) -> Result<HashSet<PathBuf>, DistError> {
    let mut declarations = HashSet::new();
    if !emit_dts {
        return Ok(declarations);
    }
    for output in generated_outputs {
        let mut declaration = output.clone();
        declaration.set_extension("d.ts");
        let source = build_dir.join(&declaration);
        if !fs::symlink_metadata(&source).is_ok_and(|metadata| metadata.file_type().is_file()) {
            continue;
        }
        let target = dist_dir.join(&declaration);
        if target.exists() {
            // Preserve an already staged declaration or package-owned asset.
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|source| DistError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        fs::copy(&source, &target).map_err(|source_error| DistError::Io {
            path: source,
            source: source_error,
        })?;
        declarations.insert(declaration);
    }
    Ok(declarations)
}

/// Copy compiled `.js` files from the build directory into the dist directory.
fn copy_js_to_dist_from_build(
    build_dir: &Path,
    dist_dir: &Path,
    nested_members: &[NestedWorkspaceMember],
    current_outputs: &HashSet<PathBuf>,
) -> Result<(), DistError> {
    for path in package_files_excluding_nested_outputs(build_dir, nested_members, |p| {
        p.extension().is_some_and(|e| e == "js")
    })? {
        let relative = path.strip_prefix(build_dir).unwrap_or(&path);
        if !current_outputs.contains(relative) {
            continue;
        }
        let target = dist_dir.join(relative);
        if !target.exists() {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|e| DistError::Io {
                    path: parent.to_path_buf(),
                    source: e,
                })?;
            }
            fs::copy(&path, &target).map_err(|e| DistError::Io {
                path: path.clone(),
                source: e,
            })?;
        }
    }
    Ok(())
}

/// Copy all files (`.js`, `.lykn`, etc.) from the source directory to dist.
fn copy_all_files(
    src: &Path,
    dst: &Path,
    nested_members: &[NestedWorkspaceMember],
) -> Result<(), DistError> {
    for path in package_files_owned_by_member(src, nested_members, |_| true)? {
        if path
            .file_name()
            .is_some_and(|filename| filename == "deno.json")
        {
            continue;
        }
        let relative = path.strip_prefix(src).unwrap_or(&path);
        let target = dst.join(relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| DistError::Io {
                path: parent.to_path_buf(),
                source: e,
            })?;
        }
        fs::copy(&path, &target).map_err(|e| DistError::Io {
            path: path.clone(),
            source: e,
        })?;
    }
    Ok(())
}

/// Generate `.d.ts` stub files for each `.js` file in the dist directory.
///
/// Each stub contains `export * from "./file.js";` which tells TypeScript
/// to infer types from the JS source. This satisfies JSR's requirement for
/// type declarations on JavaScript entrypoints.
fn generate_dts_stubs(dist_dir: &Path) -> Result<(), DistError> {
    for path in package_files(dist_dir, |p| p.extension().is_some_and(|e| e == "js"))? {
        if let Some(stem) = path.file_stem() {
            let dts_name = format!("{}.d.ts", stem.to_string_lossy());
            let js_name = path.file_name().unwrap().to_string_lossy();
            write_text(
                &path.with_file_name(&dts_name),
                &format!("export * from \"./{js_name}\";\n"),
            )?;
        }
    }
    Ok(())
}

/// Add inference stubs for runtime JS outputs that lack an admitted companion.
fn generate_runtime_dts_stubs(dist_dir: &Path) -> Result<(), DistError> {
    for path in package_files(dist_dir, |p| p.extension().is_some_and(|e| e == "js"))? {
        if let Some(stem) = path.file_stem() {
            let dts_name = format!("{}.d.ts", stem.to_string_lossy());
            let js_name = path.file_name().unwrap().to_string_lossy();
            let declaration = path.with_file_name(&dts_name);
            if !declaration.exists() {
                write_text(&declaration, &format!("export * from \"./{js_name}\";\n"))?;
            }
        }
    }
    Ok(())
}

/// Copy README.md and LICENSE from the project root into the dist package.
fn copy_root_files(project_root: &Path, dist_dir: &Path) {
    let _ = fs::copy(project_root.join("README.md"), dist_dir.join("README.md"));
    let _ = fs::copy(project_root.join("LICENSE"), dist_dir.join("LICENSE"));
}

/// Write a text file to disk.
fn write_text(path: &Path, content: &str) -> Result<(), DistError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| DistError::Io {
            path: parent.to_path_buf(),
            source: e,
        })?;
    }
    fs::write(path, content).map_err(|e| DistError::Io {
        path: path.to_path_buf(),
        source: e,
    })
}

fn package_files<F>(root: &Path, predicate: F) -> Result<Vec<PathBuf>, DistError>
where
    F: Fn(&Path) -> bool,
{
    let mut files = Vec::new();
    collect_package_files(root, root, &predicate, &mut files)?;
    files.sort();
    Ok(files)
}

fn package_files_owned_by_member<F>(
    root: &Path,
    nested_members: &[NestedWorkspaceMember],
    predicate: F,
) -> Result<Vec<PathBuf>, DistError>
where
    F: Fn(&Path) -> bool,
{
    package_files(root, predicate)?
        .into_iter()
        .filter_map(|path| {
            let canonical = match path.canonicalize() {
                Ok(canonical) => canonical,
                Err(source) => {
                    return Some(Err(DistError::Io {
                        path: path.clone(),
                        source,
                    }));
                }
            };
            if nested_members
                .iter()
                .any(|member| canonical.starts_with(&member.root))
            {
                None
            } else {
                Some(Ok(path))
            }
        })
        .collect()
}

fn package_files_excluding_nested_outputs<F>(
    root: &Path,
    nested_members: &[NestedWorkspaceMember],
    predicate: F,
) -> Result<Vec<PathBuf>, DistError>
where
    F: Fn(&Path) -> bool,
{
    Ok(package_files(root, predicate)?
        .into_iter()
        .filter(|path| {
            let relative = path.strip_prefix(root).unwrap_or(path);
            !nested_members
                .iter()
                .any(|member| relative.starts_with(&member.relative))
        })
        .collect())
}

fn collect_package_files<F>(
    root: &Path,
    dir: &Path,
    predicate: &F,
    files: &mut Vec<PathBuf>,
) -> Result<(), DistError>
where
    F: Fn(&Path) -> bool,
{
    let entries = fs::read_dir(dir).map_err(|e| DistError::Io {
        path: dir.to_path_buf(),
        source: e,
    })?;

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if is_ignored_package_dir(root, &path) {
                continue;
            }
            collect_package_files(root, &path, predicate, files)?;
        } else if predicate(&path) {
            files.push(path);
        }
    }

    Ok(())
}

fn is_ignored_package_dir(root: &Path, path: &Path) -> bool {
    if path == root {
        return false;
    }

    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| matches!(name, ".git" | "node_modules" | "target"))
}

/// Write a `.build-stamp` file with the current timestamp.
fn write_build_stamp(dist_dir: &Path) -> Result<(), DistError> {
    let stamp = format!(
        "{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    );
    write_text(&dist_dir.join(".build-stamp"), &stamp)
}

/// Generate a `deno.json` config for a dist package.
///
/// For runtime and tooling packages, the source `exports` field is passed
/// through (it may be a string or an object with subpath exports). For
/// macro modules, exports is always `"./mod.js"` because JSR cannot parse
/// `.lykn` files — the generated `mod.js` stub serves as the JS entry point.
fn write_deno_json(
    dist_dir: &Path,
    pkg_config: &config::PackageConfig,
    lykn_meta: Option<&config::LyknMetadata>,
    exports_override: Option<&serde_json::Value>,
    imports: Option<&IndexMap<String, String>>,
) -> Result<(), DistError> {
    let mut map = serde_json::Map::new();
    map.insert(
        "name".to_string(),
        serde_json::Value::String(pkg_config.name.clone()),
    );
    map.insert(
        "version".to_string(),
        serde_json::Value::String(pkg_config.version.clone()),
    );

    let is_macro_module =
        lykn_meta.is_some_and(|m| matches!(m.kind, config::PackageKind::MacroModule));
    let exports = if is_macro_module {
        serde_json::Value::String("./mod.js".to_string())
    } else if let Some(exports) = exports_override {
        exports.clone()
    } else {
        pkg_config.exports.clone()
    };
    map.insert("exports".to_string(), exports);

    if let Some(imports) = imports {
        map.insert("imports".to_string(), serde_json::to_value(imports)?);
    }

    if let Some(meta) = lykn_meta {
        map.insert("lykn".to_string(), serde_json::to_value(meta)?);
    }

    let mut lint_rules = serde_json::Map::new();
    lint_rules.insert("exclude".to_string(), serde_json::json!(["no-slow-types"]));
    let mut lint = serde_json::Map::new();
    lint.insert("rules".to_string(), serde_json::Value::Object(lint_rules));
    map.insert("lint".to_string(), serde_json::Value::Object(lint));

    let json = serde_json::to_string_pretty(&map)?;
    write_text(&dist_dir.join("deno.json"), &format!("{json}\n"))
}

// Select only current outputs and explicitly eligible staged files. In
// particular, a stale build artifact cannot add itself to the payload.
fn admitted_files(
    dist: &Path,
    pkg: &PackageConfig,
    outputs: &HashSet<PathBuf>,
    generated_declarations: &HashSet<PathBuf>,
    assets: &[PathBuf],
    macro_module: bool,
    plugin: bool,
) -> Result<BTreeSet<String>, DistError> {
    let mut files = BTreeSet::new();
    let mut admit = |relative: &Path| -> Result<(), DistError> {
        let path = dist.join(relative);
        if !fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.file_type().is_file()) {
            return Err(public_export_error(
                pkg,
                dist,
                format!("missing staged payload file {}", relative.display()),
            ));
        }
        let name = relative.to_str().ok_or_else(|| {
            public_export_error(
                pkg,
                dist,
                format!("non-UTF-8 payload path {}", relative.display()),
            )
        })?;
        if clean_relative_path(name).as_deref() != Some(relative)
            || name.contains(['*', '?', '[', ']', '{', '}', '!'])
        {
            return Err(public_export_error(
                pkg,
                dist,
                format!("unsafe literal payload path {name:?}"),
            ));
        }
        files.insert(name.replace('\\', "/"));
        Ok(())
    };
    for output in outputs {
        // Macro source modules need not have been compiled into JavaScript.
        if !macro_module || dist.join(output).is_file() {
            admit(output)?;
            if !macro_module {
                let mut declaration = output.clone();
                declaration.set_extension("d.ts");
                if generated_declarations.contains(&declaration)
                    && dist.join(&declaration).is_file()
                {
                    admit(&declaration)?;
                }
            }
        }
    }
    if macro_module {
        for path in package_files(dist, |path| {
            path.extension()
                .is_some_and(|extension| extension == "lykn" || extension == "lyk")
        })? {
            admit(path.strip_prefix(dist).unwrap_or(&path))?;
        }
    }
    for name in ["README.md", "LICENSE"] {
        if dist.join(name).is_file() {
            admit(Path::new(name))?;
        }
    }
    for asset in assets {
        admit(asset)?;
    }
    if plugin {
        admit(Path::new("lykn-plugin.json"))?;
    }
    Ok(files)
}

fn verify_public_files(
    dist: &Path,
    pkg: &PackageConfig,
    exports: &PublicExports,
    files: &BTreeSet<String>,
) -> Result<(), DistError> {
    for (key, target) in &exports.targets {
        let name = target.to_string_lossy().replace('\\', "/");
        if !files.contains(&name) || !dist.join(target).is_file() {
            return Err(public_export_error(
                pkg,
                dist,
                format!("export {key:?} target {name:?} is not an admitted staged file"),
            ));
        }
    }
    Ok(())
}

/// Generate a `package.json` for npm publishing.
fn write_package_json(
    dist_dir: &Path,
    pkg_config: &config::PackageConfig,
    root_imports: Option<&IndexMap<String, String>>,
    public_exports: &PublicExports,
    files: &BTreeSet<String>,
) -> Result<(), DistError> {
    let mut imports = IndexMap::new();
    if let Some(root) = root_imports {
        for (alias, target) in root {
            if target.starts_with("npm:") {
                imports.insert(alias.clone(), target.clone());
            }
        }
    }
    for (alias, target) in &pkg_config.imports {
        imports.insert(alias.clone(), target.clone());
    }
    let deps = config::extract_npm_deps(&imports, &pkg_config.version).map_err(|source| {
        DistError::NpmDependencies {
            package: pkg_config.name.clone(),
            source: Box::new(source),
        }
    })?;

    let mut deps_map = serde_json::Map::new();
    for (name, version) in &deps {
        deps_map.insert(name.clone(), serde_json::Value::String(version.clone()));
    }

    let mut package = serde_json::json!({
        "name": pkg_config.name,
        "version": pkg_config.version,
        "type": "module",
        "exports": public_exports.npm_targets(),
        "files": files,
        "keywords": ["lisp", "s-expression", "lykn"],
        "author": "Duncan McGreggor",
        "license": "Apache-2.0",
        "repository": {
            "type": "git",
            "url": "git+https://github.com/lykn-lang/lykn.git"
        },
        "publishConfig": {
            "access": "public"
        },
        "dependencies": deps_map,
    });
    if let Some(target) = public_exports.npm_targets().get(".") {
        package
            .as_object_mut()
            .expect("package is an object")
            .insert("main".to_owned(), serde_json::Value::String(target.clone()));
    }

    let json = serde_json::to_string_pretty(&package)?;
    write_text(&dist_dir.join("package.json"), &format!("{json}\n"))
}

/// Generate the top-level `target/lykn/dist/project.json` workspace config.
fn write_dist_project_json(
    project_root: &Path,
    short_names: &[String],
    runtime_imports: Option<&IndexMap<String, String>>,
    node_modules_dir: Option<&serde_json::Value>,
) -> Result<(), DistError> {
    let members: Vec<serde_json::Value> = short_names
        .iter()
        .map(|n| serde_json::Value::String(format!("./{n}")))
        .collect();

    let mut config = serde_json::json!({
        "workspace": members,
    });
    if let Some(imports) = runtime_imports
        && !imports.is_empty()
    {
        config["imports"] = serde_json::to_value(imports)?;
    }
    if let Some(policy) = node_modules_dir {
        config["nodeModulesDir"] = policy.clone();
    }

    let json = serde_json::to_string_pretty(&config)?;
    write_text(
        &project_root.join("target/lykn/dist").join("project.json"),
        &format!("{json}\n"),
    )
}

// ---------------------------------------------------------------------------
// Main entry point
// ---------------------------------------------------------------------------

/// Compile all workspace packages into `target/lykn/build/<pkg>/`.
///
/// For each workspace member, compiles `.lykn` sources and copies handwritten
/// `.js` files into the build directory. This is the local-dev compile-all
/// step that makes `lykn test` and `lykn run` work after a fresh clone.
pub fn build_project(project_root: &Path) -> Result<Vec<BuiltPackage>, DistError> {
    build_project_to(project_root, &project_root.join("target/lykn/build"), false)
}

/// Build an application into a fresh, isolated stable-host generation.
///
/// The generated tree is finalized by a directory rename only after every
/// workspace package and its receipt have been written successfully. Existing
/// generations and the ordinary build tree are left intact.
pub fn build_stable_host_application(
    project_root: &Path,
) -> Result<(Vec<BuiltPackage>, PathBuf), DistError> {
    let canonical_root = project_root
        .canonicalize()
        .map_err(|source| DistError::Io {
            path: project_root.to_path_buf(),
            source,
        })?;
    let mode_relative = Path::new("target/lykn/app-build/stable-host-v1");
    let mode_root = canonical_root.join(mode_relative);
    let invalid_output = |message: &str| DistError::ApplicationBuildOutput {
        path: mode_root.clone(),
        message: message.to_owned(),
    };
    validate_mapped_build_path(&canonical_root, mode_relative).map_err(&invalid_output)?;
    fs::create_dir_all(&mode_root).map_err(|source| DistError::Io {
        path: mode_root.clone(),
        source,
    })?;

    let staging = tempfile::Builder::new()
        .prefix(".staging-")
        .tempdir_in(&mode_root)
        .map_err(|source| DistError::Io {
            path: mode_root.clone(),
            source,
        })?;
    let packages_root = staging.path().join("packages");
    fs::create_dir(&packages_root).map_err(|source| DistError::Io {
        path: packages_root.clone(),
        source,
    })?;

    let built = build_project_to(&canonical_root, &packages_root, true)?;
    let receipt = serde_json::json!({
        "mode": "stable-host-v1",
        "compilerVersion": env!("CARGO_PKG_VERSION"),
        "emission": "native-adt-initializer-pure-v1"
    });
    let receipt_path = staging.path().join("build.json");
    let receipt_text = serde_json::to_string_pretty(&receipt)?;
    write_text(&receipt_path, &format!("{receipt_text}\n"))?;

    let staging_name = staging
        .path()
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| invalid_output("staging directory has no valid UTF-8 name"))?;
    let unique_suffix = staging_name
        .strip_prefix(".staging-")
        .ok_or_else(|| invalid_output("staging directory name lost its unique prefix"))?;
    let generation = mode_root.join(format!("generation-{unique_suffix}"));
    match fs::symlink_metadata(&generation) {
        Ok(_) => {
            return Err(invalid_output(
                "generation name already exists; retry the build",
            ));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(source) => {
            return Err(DistError::Io {
                path: generation,
                source,
            });
        }
    }
    fs::rename(staging.path(), &generation).map_err(|source| DistError::Io {
        path: generation.clone(),
        source,
    })?;
    // The TempDir owner remains live through rename; disarm cleanup only after
    // the path has become the completed generation.
    let _completed_path = staging.keep();

    Ok((built, generation))
}

fn build_project_to(
    project_root: &Path,
    build_root: &Path,
    stable_host_hints: bool,
) -> Result<Vec<BuiltPackage>, DistError> {
    let project_config = config::read_project_config(&project_root.join("project.json"))?;
    let packages = workspace_packages(project_root, &project_config)?;

    let mut built = Vec::new();

    for package in &packages {
        let nested_members = nested_workspace_members(package, &packages)?;
        let plugin_payload = validate_plugin(&package.source, &package.config)?;
        if let Some((_, assets)) = &plugin_payload {
            live_js_outputs(&package.source, &package.config, assets, &nested_members)?;
        }
        let build_dir = build_root.join(&package.short_name);

        let emit_dts = package.config.lykn.emit_dts.unwrap_or(true);
        compile_lykn_sources(
            &package.source,
            &build_dir,
            emit_dts,
            &nested_members,
            stable_host_hints && package.config.lykn.kind == PackageKind::Runtime,
        )?;
        copy_js_to_build(&package.source, &build_dir, &nested_members)?;
        if let Some((_, assets)) = &plugin_payload {
            copy_plugin_assets(&package.source, &build_dir, &package.config, assets)?;
            if let Some((exports, assets)) = &plugin_payload {
                verify_plugin_outputs(&build_dir, &package.config, exports, assets)?;
            }
        }

        built.push(BuiltPackage {
            name: package.config.name.clone(),
            short_name: package.short_name.clone(),
            version: package.config.version.clone(),
            kind: package.config.lykn.kind,
        });
    }

    Ok(built)
}

/// Stage all workspace packages into `target/lykn/dist/` for publishing.
///
/// Reads `project.json` from `project_root`, iterates each workspace member,
/// and dispatches to the appropriate staging builder based on `lykn.kind`.
///
/// Returns a list of successfully staged packages.
///
/// # Errors
///
/// Returns [`DistError::Config`], [`DistError::EmptyWorkspace`] or
/// [`DistError::WorkspaceIdentity`] for invalid configuration, missing
/// members or conflicting workspace identities. Invalid root or member
/// mappings and unsafe or ambiguous source outputs can return
/// [`DistError::RootImport`], [`DistError::MemberImport`] or
/// [`DistError::SourceModuleImport`]. Plugin validation can return
/// [`DistError::Plugin`]. Invalid ordinary public declarations or staged
/// payload validation can return [`DistError::PublicExports`]. Import planning
/// and initial export validation run before the dist directory is cleared.
///
/// Later compilation, payload validation, npm dependency metadata,
/// serialization or file operations can return [`DistError::Language`],
/// [`DistError::NpmDependencies`], [`DistError::Serialize`] or
/// [`DistError::Io`]. Sequential staging can leave partial output on failure.
pub fn build_dist(project_root: &Path) -> Result<Vec<BuiltPackage>, DistError> {
    let project_config = config::read_project_config(&project_root.join("project.json"))?;
    let packages = workspace_packages(project_root, &project_config)?;
    for package in &packages {
        if package.config.lykn.kind != PackageKind::MacroModule
            && package.config.lykn.plugin.is_none()
        {
            let nested = nested_workspace_members(package, &packages)?;
            ordinary_public_exports(&package.source, &package.config, &nested)?;
        }
    }
    let staged_imports = if packages
        .iter()
        .any(|package| package.config.lykn.plugin.is_some())
    {
        Some(staged_jsr_imports(&project_config.imports, &packages)?)
    } else {
        None
    };
    let runtime_imports = if staged_imports.is_none() {
        Some(staged_runtime_imports(
            project_root,
            &project_config.imports,
            &packages,
        )?)
    } else {
        None
    };
    let member_overrides = if runtime_imports.is_some() {
        plan_member_overrides(project_root, &packages, &project_config.imports)?
    } else {
        vec![IndexMap::new(); packages.len()]
    };
    for package in &packages {
        validate_plugin(&package.source, &package.config)?;
    }

    let dist_root = project_root.join("target/lykn/dist");
    let _ = fs::remove_dir_all(&dist_root);
    fs::create_dir_all(&dist_root).map_err(|e| DistError::Io {
        path: dist_root.clone(),
        source: e,
    })?;

    let mut built = Vec::new();
    let mut short_names = Vec::new();

    for (package, overrides) in packages.iter().zip(&member_overrides) {
        let pkg_config = &package.config;
        let sname = package.short_name.clone();
        let nested_members = nested_workspace_members(package, &packages)?;
        let imports = StageImports {
            plugin: staged_imports.as_ref(),
            root: runtime_imports.as_ref().map(|_| &project_config.imports),
            member: (!overrides.is_empty()).then_some(overrides),
        };

        match pkg_config.lykn.kind {
            PackageKind::Runtime => {
                stage_runtime(
                    project_root,
                    &package.member,
                    pkg_config,
                    &project_config.imports,
                    &imports,
                    &nested_members,
                )?;
            }
            PackageKind::MacroModule => {
                stage_macro_module(project_root, &package.member, pkg_config, &nested_members)?;
            }
            PackageKind::Tooling => {
                stage_tooling(
                    project_root,
                    &package.member,
                    pkg_config,
                    &project_config.imports,
                    &imports,
                    &nested_members,
                )?;
            }
        }

        short_names.push(sname.clone());
        built.push(BuiltPackage {
            name: pkg_config.name.clone(),
            short_name: sname,
            version: pkg_config.version.clone(),
            kind: pkg_config.lykn.kind,
        });
    }

    write_dist_project_json(
        project_root,
        &short_names,
        runtime_imports.as_ref(),
        if staged_imports.is_none() {
            project_config.node_modules_dir.as_ref()
        } else {
            None
        },
    )?;

    Ok(built)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_export_keys_accept_one_dot_slash_prefix_only() {
        assert!(clean_export_key("."));
        assert!(clean_export_key("./cli"));
        assert!(!clean_export_key("././cli"));
        assert!(!clean_export_key("cli"));
    }

    #[test]
    fn equivalent_public_keys_choose_root_then_lexical_key() {
        let exports = BTreeMap::from([
            (
                "./z-basename".to_string(),
                ExportTarget {
                    source: PathBuf::from("src/basename.lykn"),
                    output: PathBuf::from("src/basename.js"),
                },
            ),
            (
                "./basename".to_string(),
                ExportTarget {
                    source: PathBuf::from("src/basename.lykn"),
                    output: PathBuf::from("src/basename.js"),
                },
            ),
            (
                "./mod.js".to_string(),
                ExportTarget {
                    source: PathBuf::from("mod.lykn"),
                    output: PathBuf::from("mod.js"),
                },
            ),
            (
                ".".to_string(),
                ExportTarget {
                    source: PathBuf::from("mod.lykn"),
                    output: PathBuf::from("mod.js"),
                },
            ),
        ]);

        assert_eq!(
            preferred_public_export_key(&exports, Path::new("mod.js")),
            Some(".")
        );
        assert_eq!(
            preferred_public_export_key(&exports, Path::new("src/basename.js")),
            Some("./basename")
        );
    }

    // -----------------------------------------------------------------------
    // Import rewriting tests
    // -----------------------------------------------------------------------

    #[test]
    fn test_rewrite_imports_single_quote() {
        let mut imports = IndexMap::new();
        imports.insert("lang/".to_string(), "./packages/lang/".to_string());

        let source = "import { read } from 'lang/reader.js';";
        let result = rewrite_imports(source, &imports);
        assert_eq!(result, "import { read } from '@lykn/lang/reader.js';");
    }

    #[test]
    fn test_rewrite_imports_double_quote() {
        let mut imports = IndexMap::new();
        imports.insert("lang/".to_string(), "./packages/lang/".to_string());

        let source = "import { read } from \"lang/reader.js\";";
        let result = rewrite_imports(source, &imports);
        assert_eq!(result, "import { read } from \"@lykn/lang/reader.js\";");
    }

    #[test]
    fn test_rewrite_imports_multiple_entries() {
        let mut imports = IndexMap::new();
        imports.insert("lang/".to_string(), "./packages/lang/".to_string());
        imports.insert("testing/".to_string(), "./packages/testing/".to_string());

        let source =
            "import { read } from 'lang/reader.js';\nimport { assert } from 'testing/assert.js';";
        let result = rewrite_imports(source, &imports);
        assert!(result.contains("from '@lykn/lang/reader.js'"));
        assert!(result.contains("from '@lykn/testing/assert.js'"));
    }

    #[test]
    fn test_rewrite_imports_ignores_npm() {
        let mut imports = IndexMap::new();
        imports.insert("astring".to_string(), "npm:astring@^1.9.0".to_string());

        let source = "import { generate } from 'astring';";
        let result = rewrite_imports(source, &imports);
        // Should not be modified (key doesn't end with '/')
        assert_eq!(result, source);
    }

    #[test]
    fn test_rewrite_imports_no_match() {
        let mut imports = IndexMap::new();
        imports.insert("lang/".to_string(), "./packages/lang/".to_string());

        let source = "import { something } from 'other/module.js';";
        let result = rewrite_imports(source, &imports);
        assert_eq!(result, source);
    }

    #[test]
    fn test_rewrite_imports_empty_map() {
        let imports = IndexMap::new();
        let source = "import { read } from 'lang/reader.js';";
        let result = rewrite_imports(source, &imports);
        assert_eq!(result, source);
    }

    #[test]
    fn test_rewrite_imports_empty_source() {
        let mut imports = IndexMap::new();
        imports.insert("lang/".to_string(), "./packages/lang/".to_string());

        let result = rewrite_imports("", &imports);
        assert_eq!(result, "");
    }

    #[test]
    fn test_rewrite_imports_mixed_quotes_same_line() {
        let mut imports = IndexMap::new();
        imports.insert("lang/".to_string(), "./packages/lang/".to_string());

        // Only the from clause should be rewritten
        let source = "const x = 'lang/'; import { y } from \"lang/mod.js\";";
        let result = rewrite_imports(source, &imports);
        // Both occurrences with from prefix get rewritten
        assert!(result.contains("from \"@lykn/lang/mod.js\""));
    }

    // -----------------------------------------------------------------------
    // Dist build tests (filesystem-based)
    // -----------------------------------------------------------------------

    /// Create a minimal project layout in a temp directory for testing.
    ///
    /// Returns a `tempfile::TempDir` whose `path()` is the project root.
    /// The directory (and all contents) is automatically removed when the
    /// returned value is dropped.
    fn setup_test_project() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().expect("failed to create temp dir");
        let root = tmp.path();

        fs::create_dir_all(root.join("packages/lang")).unwrap();
        fs::create_dir_all(root.join("packages/browser/packages/lang")).unwrap();

        // project.json
        fs::write(
            root.join("project.json"),
            r#"{
                "workspace": ["./packages/lang", "./packages/browser"],
                "imports": {
                    "runtime-lang/": "./packages/lang/",
                    "astring": "npm:astring@^1.9.0"
                }
            }"#,
        )
        .unwrap();

        // packages/lang/deno.json
        fs::write(
            root.join("packages/lang/deno.json"),
            r#"{
                "name": "@lykn/lang",
                "version": "0.5.0",
                "exports": "./mod.js",
                "imports": {
                    "astring": "npm:astring@^1.9.0"
                }
            }"#,
        )
        .unwrap();

        // packages/lang/mod.js
        fs::write(
            root.join("packages/lang/mod.js"),
            "export function lykn() { return 42; }\n",
        )
        .unwrap();

        // packages/browser/deno.json
        fs::write(
            root.join("packages/browser/deno.json"),
            r#"{
                "name": "@lykn/browser",
                "version": "0.5.0",
                "exports": "./mod.js",
                "imports": {
                    "lang/": "./packages/lang/"
                }
            }"#,
        )
        .unwrap();

        // The member's legacy alias is relative to the member itself.
        fs::write(
            root.join("packages/browser/packages/lang/mod.js"),
            "export function lykn() { return 42; }\n",
        )
        .unwrap();

        // packages/browser/mod.js — uses workspace import
        fs::write(
            root.join("packages/browser/mod.js"),
            "import { lykn } from 'runtime-lang/mod.js';\nexport { lykn };\n",
        )
        .unwrap();

        // Root files
        fs::write(root.join("README.md"), "# Test Project\n").unwrap();
        fs::write(root.join("LICENSE"), "Apache-2.0\n").unwrap();

        tmp
    }

    /// Create a minimal project with a single macro-module package for testing.
    ///
    /// Returns a `tempfile::TempDir` whose `path()` is the project root.
    fn setup_macro_module_project() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().expect("failed to create temp dir");
        let root = tmp.path();

        fs::create_dir_all(root.join("packages/testing")).unwrap();

        fs::write(
            root.join("project.json"),
            r#"{ "workspace": ["./packages/testing"], "imports": {} }"#,
        )
        .unwrap();

        fs::write(
            root.join("packages/testing/deno.json"),
            r#"{
                "name": "@lykn/testing",
                "version": "0.5.0",
                "exports": "./mod.lykn",
                "lykn": {
                    "kind": "macro-module",
                    "macroEntry": "mod.lykn"
                }
            }"#,
        )
        .unwrap();

        fs::write(
            root.join("packages/testing/mod.lykn"),
            "(defmacro assert-eq (a b) `(if (!= ,a ,b) (throw \"assertion failed\")))\n",
        )
        .unwrap();

        fs::write(root.join("README.md"), "# Test\n").unwrap();
        fs::write(root.join("LICENSE"), "Apache-2.0\n").unwrap();

        tmp
    }

    #[test]
    fn stable_host_application_compiles_macro_adts_and_preserves_real_deno_trace() {
        let tmp = tempfile::tempdir().expect("create application root");
        let root = tmp.path();
        let app = root.join("packages/app");
        fs::create_dir_all(&app).expect("create runtime package");
        fs::write(
            root.join("project.json"),
            r#"{ "workspace": ["./packages/app"], "imports": {} }"#,
        )
        .expect("write workspace config");
        fs::write(
            app.join("deno.json"),
            r#"{
                "name": "@fixture/app",
                "version": "0.1.0",
                "exports": "./consumer.lykn",
                "lykn": { "kind": "runtime" }
            }"#,
        )
        .expect("write runtime package config");
        fs::write(
            app.join("provider.lykn"),
            "(macro declare-owner () `(type MacroOwner None Some))\n\
             (macro emit-lookalike () `(bind fake-call ((=> () 17))))\n\
             (declare-owner)\n\
             (emit-lookalike)\n\
             (exports (type MacroOwner) (type Payload))\n\
             (type Payload (Payload :string value))\n\
             (bind provider-effect (console:log \"provider-effect\"))\n",
        )
        .expect("write macro-producing provider source");
        fs::write(
            app.join("consumer.lykn"),
            "(import \"./provider.js\" (MacroOwner Payload))\n\
             (bind before-call (console:log \"before-call\"))\n\
             (bind payload (Payload:Payload (do (console:log \"argument-once\") \"payload\")))\n\
             (bind after-call (console:log \"after-call\"))\n\
             (console:log (= MacroOwner:None MacroOwner:None))\n\
             (console:log payload:value)\n",
        )
        .expect("write consumer source");

        let (_, generation) = build_stable_host_application(root).expect("stable build succeeds");
        let package_output = generation.join("packages/app");
        let provider = fs::read_to_string(package_output.join("provider.js"))
            .expect("read generated provider");
        let consumer = fs::read_to_string(package_output.join("consumer.js"))
            .expect("read generated consumer");
        assert_eq!(
            provider.matches("/* @__PURE__ */").count(),
            12,
            "seven prior ADT sites plus five host snapshots: {provider}"
        );
        assert_eq!(
            provider.matches("const lyknIntrinsic").count(),
            5,
            "{provider}"
        );
        assert_eq!(consumer.matches("/* @__PURE__ */").count(), 0, "{consumer}");
        assert!(
            provider.contains("const MacroOwner = /* @__PURE__ */ (() =>"),
            "{provider}"
        );
        assert!(
            provider.contains("const Payload = /* @__PURE__ */ (() =>"),
            "{provider}"
        );
        assert!(provider.contains("fakeCall = (() => 17)()"), "{provider}");
        assert!(
            provider
                .matches(" = /* @__PURE__ */ lyknIntrinsicSymbol")
                .count()
                == 2,
            "both owner-token allocations are hinted: {provider}"
        );
        let receipt: serde_json::Value = serde_json::from_slice(
            &fs::read(generation.join("build.json")).expect("read stable build receipt"),
        )
        .expect("receipt JSON parses");
        assert_eq!(receipt["emission"], "native-adt-initializer-pure-v1");

        let output = std::process::Command::new("deno")
            .args(["run", "consumer.js"])
            .current_dir(&package_output)
            .output()
            .expect("run generated ESM in genuine Deno");
        assert!(
            output.status.success(),
            "Deno failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "provider-effect\nbefore-call\nargument-once\nafter-call\ntrue\npayload\n"
        );
    }

    #[test]
    fn test_build_dist_creates_packages() {
        let tmp = setup_test_project();
        let root = tmp.path();
        let result = build_dist(root);
        assert!(result.is_ok());
        let built = result.unwrap();
        assert_eq!(built.len(), 2);

        // Check that dist directories exist
        assert!(root.join("target/lykn/dist/lang").is_dir());
        assert!(root.join("target/lykn/dist/browser").is_dir());
    }

    #[test]
    fn test_build_dist_generates_project_json() {
        let tmp = setup_test_project();
        let root = tmp.path();
        build_dist(root).unwrap();

        let project_json_path = root.join("target/lykn/dist/project.json");
        assert!(project_json_path.exists());

        let content = fs::read_to_string(&project_json_path).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&content).unwrap();
        let workspace = parsed["workspace"].as_array().unwrap();
        assert_eq!(workspace.len(), 2);
    }

    #[test]
    fn test_build_dist_copies_js_files() {
        let tmp = setup_test_project();
        let root = tmp.path();
        build_dist(root).unwrap();

        assert!(root.join("target/lykn/dist/lang/mod.js").exists());
        assert!(root.join("target/lykn/dist/browser/mod.js").exists());
    }

    #[test]
    fn test_build_dist_rewrites_imports_in_js() {
        let tmp = setup_test_project();
        let root = tmp.path();
        build_dist(root).unwrap();

        let content = fs::read_to_string(root.join("target/lykn/dist/browser/mod.js")).unwrap();
        assert!(
            content.contains("from '@lykn/runtime-lang/mod.js'"),
            "expected rewritten import, got: {content}"
        );
    }

    #[test]
    fn test_build_dist_generates_deno_json() {
        let tmp = setup_test_project();
        let root = tmp.path();
        build_dist(root).unwrap();

        let deno_json = fs::read_to_string(root.join("target/lykn/dist/lang/deno.json")).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&deno_json).unwrap();
        assert_eq!(parsed["name"], "@lykn/lang");
        assert_eq!(parsed["version"], "0.5.0");
        assert_eq!(parsed["exports"], "./mod.js");
    }

    #[test]
    fn test_build_dist_generates_package_json() {
        let tmp = setup_test_project();
        let root = tmp.path();
        build_dist(root).unwrap();

        let pkg_json = fs::read_to_string(root.join("target/lykn/dist/lang/package.json")).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&pkg_json).unwrap();
        assert_eq!(parsed["name"], "@lykn/lang");
        assert_eq!(parsed["version"], "0.5.0");
        assert_eq!(parsed["type"], "module");
        assert_eq!(parsed["main"], "./mod.js");
        assert_eq!(parsed["license"], "Apache-2.0");

        // Check npm deps
        let deps = parsed["dependencies"].as_object().unwrap();
        assert_eq!(deps.get("astring").unwrap(), "^1.9.0");
    }

    #[test]
    fn test_build_dist_copies_readme_and_license() {
        let tmp = setup_test_project();
        let root = tmp.path();
        build_dist(root).unwrap();

        assert!(root.join("target/lykn/dist/lang/README.md").exists());
        assert!(root.join("target/lykn/dist/lang/LICENSE").exists());
        assert!(root.join("target/lykn/dist/browser/README.md").exists());
        assert!(root.join("target/lykn/dist/browser/LICENSE").exists());
    }

    #[test]
    fn test_build_dist_creates_build_stamp() {
        let tmp = setup_test_project();
        let root = tmp.path();
        build_dist(root).unwrap();

        assert!(root.join("target/lykn/dist/lang/.build-stamp").exists());
        assert!(root.join("target/lykn/dist/browser/.build-stamp").exists());

        // Verify it is a numeric timestamp
        let stamp = fs::read_to_string(root.join("target/lykn/dist/lang/.build-stamp")).unwrap();
        assert!(stamp.parse::<u64>().is_ok());
    }

    #[test]
    fn test_build_dist_empty_workspace_errors() {
        let tmp = tempfile::tempdir().expect("failed to create temp dir");
        let root = tmp.path();
        fs::write(root.join("project.json"), r#"{ "workspace": [] }"#).unwrap();

        let result = build_dist(root);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(
            err.to_string().contains("no workspace members"),
            "expected empty workspace error, got: {err}"
        );
    }

    #[test]
    fn test_build_dist_missing_project_json_errors() {
        let tmp = tempfile::tempdir().expect("failed to create temp dir");
        let root = tmp.path();

        let result = build_dist(root);
        assert!(result.is_err());
    }

    #[test]
    fn test_build_dist_macro_module() {
        let tmp = setup_macro_module_project();
        let root = tmp.path();

        let result = build_dist(root).unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].kind, PackageKind::MacroModule);
        assert_eq!(result[0].short_name, "testing");

        // Check that .lykn file was copied
        assert!(root.join("target/lykn/dist/testing/mod.lykn").exists());

        // Check that mod.js stub was generated
        let stub = fs::read_to_string(root.join("target/lykn/dist/testing/mod.js")).unwrap();
        assert!(stub.contains("export const VERSION = \"0.5.0\""));

        // Check deno.json preserves lykn metadata
        let deno_json =
            fs::read_to_string(root.join("target/lykn/dist/testing/deno.json")).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&deno_json).unwrap();
        assert!(parsed.get("lykn").is_some());

        // The literal payload includes the current macro source and VERSION stub.
        let pkg_json =
            fs::read_to_string(root.join("target/lykn/dist/testing/package.json")).unwrap();
        let pkg_json: serde_json::Value = serde_json::from_str(&pkg_json).unwrap();
        assert_eq!(
            pkg_json["files"],
            serde_json::json!(["LICENSE", "README.md", "mod.js", "mod.lykn"])
        );
    }

    #[test]
    fn test_build_dist_built_package_fields() {
        let tmp = setup_test_project();
        let root = tmp.path();
        let built = build_dist(root).unwrap();

        let lang = built.iter().find(|p| p.short_name == "lang").unwrap();
        assert_eq!(lang.name, "@lykn/lang");
        assert_eq!(lang.version, "0.5.0");
        assert_eq!(lang.kind, PackageKind::Runtime);

        let browser = built.iter().find(|p| p.short_name == "browser").unwrap();
        assert_eq!(browser.name, "@lykn/browser");
        assert_eq!(browser.version, "0.5.0");
    }

    #[test]
    fn test_build_dist_browser_deps_include_workspace() {
        let tmp = setup_test_project();
        let root = tmp.path();
        build_dist(root).unwrap();

        let pkg_json =
            fs::read_to_string(root.join("target/lykn/dist/browser/package.json")).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&pkg_json).unwrap();
        let deps = parsed["dependencies"].as_object().unwrap();
        assert!(
            deps.contains_key("@lykn/lang"),
            "browser should depend on @lykn/lang"
        );
    }

    #[test]
    fn test_build_dist_idempotent() {
        let tmp = setup_test_project();
        let root = tmp.path();

        // Build twice — should not error
        build_dist(root).unwrap();
        let result = build_dist(root);
        assert!(result.is_ok());
    }

    // -----------------------------------------------------------------------
    // Snapshot tests
    // -----------------------------------------------------------------------

    #[test]
    fn snapshot_runtime_pkg_deno_json() {
        let tmp = setup_test_project();
        let root = tmp.path();
        build_dist(root).unwrap();

        let content = fs::read_to_string(root.join("target/lykn/dist/lang/deno.json")).unwrap();
        let value: serde_json::Value = serde_json::from_str(&content).unwrap();
        insta::assert_json_snapshot!("runtime_pkg_deno_json", value);
    }

    #[test]
    fn snapshot_runtime_pkg_package_json() {
        let tmp = setup_test_project();
        let root = tmp.path();
        build_dist(root).unwrap();

        let content = fs::read_to_string(root.join("target/lykn/dist/lang/package.json")).unwrap();
        let value: serde_json::Value = serde_json::from_str(&content).unwrap();
        insta::assert_json_snapshot!("runtime_pkg_package_json", value);
    }

    #[test]
    fn snapshot_macro_module_deno_json() {
        let tmp = setup_macro_module_project();
        let root = tmp.path();
        build_dist(root).unwrap();

        let content = fs::read_to_string(root.join("target/lykn/dist/testing/deno.json")).unwrap();
        let value: serde_json::Value = serde_json::from_str(&content).unwrap();
        insta::assert_json_snapshot!("macro_module_deno_json", value);
    }

    #[test]
    fn snapshot_macro_module_package_json() {
        let tmp = setup_macro_module_project();
        let root = tmp.path();
        build_dist(root).unwrap();

        let content =
            fs::read_to_string(root.join("target/lykn/dist/testing/package.json")).unwrap();
        let value: serde_json::Value = serde_json::from_str(&content).unwrap();
        insta::assert_json_snapshot!("macro_module_package_json", value);
    }

    #[test]
    fn snapshot_macro_module_mod_js_stub() {
        let tmp = setup_macro_module_project();
        let root = tmp.path();
        build_dist(root).unwrap();

        let content = fs::read_to_string(root.join("target/lykn/dist/testing/mod.js")).unwrap();
        insta::assert_snapshot!("macro_module_mod_js_stub", content);
    }

    #[test]
    fn snapshot_workspace_project_json() {
        let tmp = setup_test_project();
        let root = tmp.path();
        build_dist(root).unwrap();

        let content = fs::read_to_string(root.join("target/lykn/dist/project.json")).unwrap();
        let value: serde_json::Value = serde_json::from_str(&content).unwrap();
        insta::assert_json_snapshot!("workspace_project_json", value);
    }

    #[test]
    fn snapshot_import_rewriter_output() {
        let fixture_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../test/fixtures/publishing/import-rewriter-input.js");
        let source = fs::read_to_string(&fixture_path)
            .unwrap_or_else(|e| panic!("failed to read fixture {}: {e}", fixture_path.display()));

        let mut imports = IndexMap::new();
        imports.insert("lang/".to_string(), "./packages/lang/".to_string());

        let result = rewrite_imports(&source, &imports);
        insta::assert_snapshot!("import_rewriter_output", result);
    }
}
