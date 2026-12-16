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

    /// Workspace identities or generated package output directories collide.
    #[error("ambiguous workspace package identity at {}: {message}", path.display())]
    WorkspaceIdentity { path: PathBuf, message: String },

    /// A source module edge cannot be represented safely in the staged ESM graph.
    #[error("invalid source module import in {}: {message}", importer.display())]
    SourceModuleImport { importer: PathBuf, message: String },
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

fn normalized_plugin_exports(exports: &BTreeMap<String, ExportTarget>) -> serde_json::Value {
    serde_json::Value::Object(
        exports
            .iter()
            .map(|(key, target)| {
                (
                    key.clone(),
                    serde_json::Value::String(format!("./{}", target.output.to_string_lossy())),
                )
            })
            .collect(),
    )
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
    staged_imports: Option<&IndexMap<String, String>>,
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
    compile_lykn_sources(&pkg_path, &build_dir, emit_dts, nested_members)?;
    copy_js_to_build(&pkg_path, &build_dir, nested_members, emit_dts)?;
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
        staged_imports.is_some(),
    )?;
    if let Some((_, assets)) = &plugin_payload {
        copy_plugin_assets(&pkg_path, &dist_dir, pkg_config, assets)?;
    }
    if let Some((exports, assets)) = &plugin_payload {
        verify_plugin_outputs(&dist_dir, pkg_config, exports, assets)?;
    }
    copy_package_docs(project_root, &pkg_path, &dist_dir)?;
    let normalized_exports = plugin_payload
        .as_ref()
        .map(|(exports, _)| normalized_plugin_exports(exports));
    let plugin_meta = pkg_config.lykn.plugin.as_ref().map(|_| &pkg_config.lykn);
    write_deno_json(
        &dist_dir,
        pkg_config,
        plugin_meta,
        normalized_exports.as_ref(),
        staged_imports,
    )?;
    write_package_json(&dist_dir, pkg_config, normalized_exports.as_ref())?;
    if let (Some(plugin), Some((exports, _))) =
        (pkg_config.lykn.plugin.as_ref(), plugin_payload.as_ref())
    {
        write_plugin_descriptor(&dist_dir, pkg_config, plugin, exports)?;
    }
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
    if pkg_config.lykn.emit_dts.unwrap_or(true) {
        write_text(
            &dist_dir.join("mod.d.ts"),
            "export const VERSION: string;\n",
        )?;
        write_text(
            &dist_dir.join("mod.js"),
            &format!("/* @ts-self-types=\"./mod.d.ts\" */\n{stub}"),
        )?;
    }

    copy_package_docs(project_root, &pkg_path, &dist_dir)?;
    write_deno_json(&dist_dir, pkg_config, Some(&pkg_config.lykn), None, None)?;
    write_package_json(&dist_dir, pkg_config, Some(&serde_json::json!("./mod.js")))?;
    write_build_stamp(&dist_dir)?;

    Ok(())
}

/// Stage a tooling package (same behavior as runtime).
fn stage_tooling(
    project_root: &Path,
    pkg_dir: &str,
    pkg_config: &config::PackageConfig,
    project_imports: &IndexMap<String, String>,
    staged_imports: Option<&IndexMap<String, String>>,
    nested_members: &[NestedWorkspaceMember],
) -> Result<(), DistError> {
    stage_runtime(
        project_root,
        pkg_dir,
        pkg_config,
        project_imports,
        staged_imports,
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
) -> Result<(), DistError> {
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
            let unit = lykn_lang::analysis::analyze(classified).map_err(|failure| {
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
            let kernel =
                lykn_lang::emitter::emit(&unit, false).map_err(|source| DistError::Language {
                    path: path.clone(),
                    source,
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
            let js =
                match lykn_lang::codegen::emit_module_js_with_resolver(&kernel, resolver.clone()) {
                    Ok(js) => js,
                    Err(source) => {
                        let _ = fs::remove_dir_all(build_dir);
                        return Err(DistError::Language {
                            path: path.clone(),
                            source,
                        });
                    }
                };
            let dts_path = js_path.with_extension("d.ts");
            let dts = if emit_dts {
                let file_str = path.display().to_string();
                let (content, warnings) = lykn_lang::emitter::dts::emit_dts_module_with_resolver(
                    &unit,
                    &file_str,
                    Some(&resolver),
                )
                .map_err(|source| DistError::Language {
                    path: path.clone(),
                    source,
                })?;
                for warning in warnings {
                    eprintln!("{warning}");
                }
                (!content.is_empty()).then_some(content)
            } else {
                None
            };
            let js = if dts.is_some() {
                let name = dts_path.file_name().unwrap().to_string_lossy();
                format!("/* @ts-self-types=\"./{name}\" */\n{js}")
            } else {
                js
            };
            let output_changed = fs::read_to_string(&js_path)
                .map(|existing| existing != js)
                .unwrap_or(true);
            if needs_compile || output_changed {
                write_text(&js_path, &js)?;
            }
            match dts {
                Some(content) => {
                    if fs::read_to_string(&dts_path).map_or(true, |old| old != content) {
                        write_text(&dts_path, &content)?;
                    }
                }
                None => match fs::remove_file(&dts_path) {
                    Ok(()) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(source) => {
                        return Err(DistError::Io {
                            path: dts_path,
                            source,
                        });
                    }
                },
            }
        }
    }
    Ok(())
}

/// Copy handwritten `.js` files from the package directory into `build_dir`.
/// Current source replaces older compiler output even when the cached target
/// has a newer timestamp, while newer byte-identical source refreshes stale
/// cached output for the compiler's mtime freshness guard.
fn copy_js_to_build(
    pkg_path: &Path,
    build_dir: &Path,
    nested_members: &[NestedWorkspaceMember],
    emit_dts: bool,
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
        // A raw JS source may replace a previously compiled Lykn module.
        // Only an explicit source declaration can justify retaining its sidecar.
        let declaration = path.with_extension("d.ts");
        let target_declaration = target.with_extension("d.ts");
        let bytes = if emit_dts {
            fs::read(&declaration)
        } else {
            Err(std::io::Error::from(std::io::ErrorKind::NotFound))
        };
        match bytes {
            Ok(bytes) => fs::write(&target_declaration, bytes).map_err(|source| DistError::Io {
                path: target_declaration,
                source,
            })?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                match fs::remove_file(&target_declaration) {
                    Ok(()) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(source) => {
                        return Err(DistError::Io {
                            path: target_declaration,
                            source,
                        });
                    }
                }
            }
            Err(source) => {
                return Err(DistError::Io {
                    path: declaration,
                    source,
                });
            }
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
        let sidecar = path.with_extension("d.ts");
        match fs::read_to_string(&sidecar) {
            Ok(content) => {
                let content = if preserve_bytes {
                    content
                } else {
                    rewrite_imports(&content, project_imports)
                };
                write_text(&target.with_extension("d.ts"), &content)?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(source) => {
                return Err(DistError::Io {
                    path: sidecar,
                    source,
                });
            }
        }
    }
    Ok(())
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

/// Copy package documentation, falling back to the project root.
fn copy_package_docs(
    project_root: &Path,
    package: &Path,
    dist_dir: &Path,
) -> Result<(), DistError> {
    for name in ["README.md", "LICENSE"] {
        for root in [package, project_root] {
            let source = root.join(name);
            match fs::read(&source) {
                Ok(bytes) => {
                    let target = dist_dir.join(name);
                    fs::write(&target, bytes).map_err(|source| DistError::Io {
                        path: target,
                        source,
                    })?;
                    break;
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(DistError::Io {
                        path: source,
                        source: error,
                    });
                }
            }
        }
    }
    Ok(())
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
    if let Some(license) = &pkg_config.license {
        map.insert("license".to_string(), serde_json::json!(license));
    }
    if let Some(publish) = &pkg_config.publish {
        map.insert("publish".to_string(), publish.clone());
    }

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

#[derive(serde::Serialize)]
#[serde(untagged)]
enum NpmExport {
    Typed { types: String, default: String },
    Runtime(String),
}

#[derive(serde::Serialize)]
struct NpmPackage<'a> {
    name: &'a str,
    version: &'a str,
    #[serde(rename = "type")]
    module_type: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    main: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    types: Option<String>,
    exports: BTreeMap<String, NpmExport>,
    files: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    license: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    repository: Option<&'a serde_json::Value>,
    #[serde(rename = "publishConfig")]
    publish_config: serde_json::Value,
    dependencies: BTreeMap<String, String>,
}

/// Generate npm metadata from the configured public exports and actual sidecars.
fn write_package_json(
    dist_dir: &Path,
    pkg_config: &config::PackageConfig,
    exports_override: Option<&serde_json::Value>,
) -> Result<(), DistError> {
    let configured = exports_override.unwrap_or(&pkg_config.exports);
    let mut targets = BTreeMap::new();
    if let Some(root) = configured.as_str() {
        targets.insert(".".to_string(), root.to_string());
    } else if let Some(exports) = configured.as_object() {
        for (key, value) in exports {
            if let Some(target) = value.as_str() {
                targets.insert(key.clone(), target.to_string());
            }
        }
    }
    let main = targets.get(".").cloned();
    let sidecar = |target: &str| {
        let relative = target.strip_prefix("./")?;
        let path = Path::new(relative);
        if path.extension().is_none_or(|ext| ext != "js")
            || path
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
        {
            return None;
        }
        let declaration = path.with_extension("d.ts");
        dist_dir
            .join(&declaration)
            .is_file()
            .then(|| format!("./{}", declaration.to_string_lossy().replace('\\', "/")))
    };
    let types = main.as_deref().and_then(sidecar);
    let exports = targets
        .into_iter()
        .map(|(key, target)| {
            let export = match sidecar(&target) {
                Some(types) => NpmExport::Typed {
                    types,
                    default: target,
                },
                None => NpmExport::Runtime(target),
            };
            (key, export)
        })
        .collect();
    let mut files = vec![
        "*.js".into(),
        "*.d.ts".into(),
        "README.md".into(),
        "LICENSE".into(),
    ];
    if pkg_config.lykn.kind == PackageKind::MacroModule {
        files.extend(["*.lykn".into(), "*.lyk".into()]);
    }
    if let Some(plugin) = &pkg_config.lykn.plugin {
        files.extend(plugin.assets.iter().cloned());
        for path in package_files(dist_dir, |p| {
            p.extension().is_some_and(|e| e == "js" || e == "ts")
        })? {
            if let Ok(relative) = path.strip_prefix(dist_dir) {
                files.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let package = NpmPackage {
        name: &pkg_config.name,
        version: &pkg_config.version,
        module_type: "module",
        main,
        types,
        exports,
        files,
        license: pkg_config.license.as_deref(),
        repository: pkg_config.repository.as_ref(),
        publish_config: serde_json::json!({"access": "public"}),
        dependencies: config::extract_npm_deps(&pkg_config.imports, &pkg_config.version)
            .into_iter()
            .collect(),
    };

    let json = serde_json::to_string_pretty(&package)?;
    write_text(&dist_dir.join("package.json"), &format!("{json}\n"))
}

/// Generate the top-level `target/lykn/dist/project.json` workspace config.
fn write_dist_project_json(project_root: &Path, short_names: &[String]) -> Result<(), DistError> {
    let members: Vec<serde_json::Value> = short_names
        .iter()
        .map(|n| serde_json::Value::String(format!("./{n}")))
        .collect();

    let config = serde_json::json!({
        "workspace": members,
    });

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
    let project_config = config::read_project_config(&project_root.join("project.json"))?;
    let packages = workspace_packages(project_root, &project_config)?;

    let mut built = Vec::new();

    for package in &packages {
        let nested_members = nested_workspace_members(package, &packages)?;
        let plugin_payload = validate_plugin(&package.source, &package.config)?;
        if let Some((_, assets)) = &plugin_payload {
            live_js_outputs(&package.source, &package.config, assets, &nested_members)?;
        }
        let build_dir = project_root
            .join("target/lykn/build")
            .join(&package.short_name);

        let emit_dts = package.config.lykn.emit_dts.unwrap_or(true);
        compile_lykn_sources(&package.source, &build_dir, emit_dts, &nested_members)?;
        copy_js_to_build(&package.source, &build_dir, &nested_members, emit_dts)?;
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
pub fn build_dist(project_root: &Path) -> Result<Vec<BuiltPackage>, DistError> {
    let project_config = config::read_project_config(&project_root.join("project.json"))?;
    let packages = workspace_packages(project_root, &project_config)?;
    let staged_imports = if packages
        .iter()
        .any(|package| package.config.lykn.plugin.is_some())
    {
        Some(staged_jsr_imports(&project_config.imports, &packages)?)
    } else {
        None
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

    for package in &packages {
        let pkg_config = &package.config;
        let sname = package.short_name.clone();
        let nested_members = nested_workspace_members(package, &packages)?;

        match pkg_config.lykn.kind {
            PackageKind::Runtime => {
                stage_runtime(
                    project_root,
                    &package.member,
                    pkg_config,
                    &project_config.imports,
                    staged_imports.as_ref(),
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
                    staged_imports.as_ref(),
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

    write_dist_project_json(project_root, &short_names)?;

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
        fs::create_dir_all(root.join("packages/browser")).unwrap();

        // project.json
        fs::write(
            root.join("project.json"),
            r#"{
                "workspace": ["./packages/lang", "./packages/browser"],
                "imports": {
                    "lang/": "./packages/lang/",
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

        // packages/browser/mod.js — uses workspace import
        fs::write(
            root.join("packages/browser/mod.js"),
            "import { lykn } from 'lang/mod.js';\nexport { lykn };\n",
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
            content.contains("from '@lykn/lang/mod.js'"),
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
        assert!(parsed.get("license").is_none());
        assert!(parsed.get("repository").is_none());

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
    fn package_docs_prefer_local_and_propagate_io_errors() {
        let tmp = setup_test_project();
        let root = tmp.path();
        fs::write(root.join("packages/lang/README.md"), "lang readme").unwrap();
        fs::write(root.join("packages/browser/README.md"), "browser readme").unwrap();
        build_dist(root).unwrap();
        let dist = root.join("target/lykn/dist");
        assert_eq!(
            fs::read_to_string(dist.join("lang/README.md")).unwrap(),
            "lang readme"
        );
        assert_eq!(
            fs::read_to_string(dist.join("browser/README.md")).unwrap(),
            "browser readme"
        );
        assert_eq!(
            fs::read_to_string(dist.join("lang/LICENSE")).unwrap(),
            "Apache-2.0\n"
        );
        fs::remove_file(root.join("packages/lang/README.md")).unwrap();
        fs::create_dir(root.join("packages/lang/README.md")).unwrap();
        assert!(copy_package_docs(root, &root.join("packages/lang"), &dist.join("lang")).is_err());
    }

    #[test]
    fn declaration_lifecycle_and_metadata_follow_live_outputs() {
        let tmp = tempfile::tempdir().unwrap();
        let source = tmp.path().join("source");
        let build = tmp.path().join("build");
        fs::create_dir(&source).unwrap();
        fs::write(source.join("mod.lykn"), "(export (bind VERSION \"1\"))\n").unwrap();
        compile_lykn_sources(&source, &build, true, &[]).unwrap();
        let js = fs::read_to_string(build.join("mod.js")).unwrap();
        assert!(js.starts_with("/* @ts-self-types=\"./mod.d.ts\" */"));
        fs::remove_file(build.join("mod.d.ts")).unwrap();
        compile_lykn_sources(&source, &build, true, &[]).unwrap();
        assert_eq!(fs::read_to_string(build.join("mod.js")).unwrap(), js);
        assert_eq!(
            fs::read_to_string(build.join("mod.d.ts")).unwrap(),
            "export const VERSION: string;\n"
        );
        compile_lykn_sources(&source, &build, false, &[]).unwrap();
        assert!(!build.join("mod.d.ts").exists());
        assert!(
            !fs::read_to_string(build.join("mod.js"))
                .unwrap()
                .contains("@ts-self-types")
        );
        fs::write(source.join("mod.lykn"), "(export (bind VERSION \"2\"))\n").unwrap();
        compile_lykn_sources(&source, &build, true, &[]).unwrap();
        fs::remove_file(source.join("mod.lykn")).unwrap();
        fs::write(source.join("mod.js"), "export const raw = 1;\n").unwrap();
        copy_js_to_build(&source, &build, &[], true).unwrap();
        assert!(!build.join("mod.d.ts").exists());
        fs::write(source.join("mod.d.ts"), "export const raw: number;\n").unwrap();
        copy_js_to_build(&source, &build, &[], true).unwrap();
        assert_eq!(
            fs::read_to_string(build.join("mod.d.ts")).unwrap(),
            "export const raw: number;\n"
        );
        copy_js_to_build(&source, &build, &[], false).unwrap();
        assert!(!build.join("mod.d.ts").exists());
        fs::remove_file(source.join("mod.js")).unwrap();
        fs::remove_file(source.join("mod.d.ts")).unwrap();
        fs::write(source.join("mod.lykn"), "(bind local-value 1)\n").unwrap();
        compile_lykn_sources(&source, &build, true, &[]).unwrap();
        assert!(!build.join("mod.d.ts").exists());
        assert!(
            !fs::read_to_string(build.join("mod.js"))
                .unwrap()
                .contains("@ts-self-types")
        );
    }

    #[test]
    fn metadata_preserves_configured_exports_and_only_real_types() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("entry.d.ts"), "export const x: string;\n").unwrap();
        let config: PackageConfig = serde_json::from_str(r#"{
            "name":"@example/pkg", "version":"1.0.0",
            "exports":{".":"./entry.js","./raw":"./raw.js"},
            "license":"Apache-2.0", "repository":{"type":"git","url":"git+https://example.org/pkg.git"},
            "publish":{"include":["./*.js"]}
        }"#).unwrap();
        write_package_json(tmp.path(), &config, None).unwrap();
        let text = fs::read_to_string(tmp.path().join("package.json")).unwrap();
        let json: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(json["exports"]["."]["types"], "./entry.d.ts");
        assert_eq!(json["exports"]["./raw"], "./raw.js");
        assert_eq!(json["types"], "./entry.d.ts");
        assert_eq!(Some(&json["repository"]), config.repository.as_ref());
        assert_eq!(json["license"], "Apache-2.0");
        assert!(
            text.contains("\"types\": \"./entry.d.ts\",\n      \"default\": \"./entry.js\""),
            "{text}"
        );
        write_deno_json(tmp.path(), &config, None, None, None).unwrap();
        let deno: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(tmp.path().join("deno.json")).unwrap())
                .unwrap();
        assert_eq!(deno["publish"], config.publish.unwrap());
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

        // Check package.json includes .lykn and .lyk in files
        let pkg_json =
            fs::read_to_string(root.join("target/lykn/dist/testing/package.json")).unwrap();
        assert!(pkg_json.contains("*.lykn"));
        assert!(pkg_json.contains("*.lyk"));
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
