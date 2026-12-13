//! Native package-provider registration, preparation and launch.

#[path = "package_store.rs"]
mod package_store;
#[path = "registry.rs"]
mod registry;

use super::onboarding::{self, ManifestSnapshot, OrderedJson};
use super::{PluginCommand, PluginError};
use package_store::{PackageRecord, RegistryMetadata};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

#[derive(Debug, Clone)]
pub(super) struct PackageProvider {
    dependency: String,
    package: String,
    version: String,
    specifier: String,
    entrypoint: String,
    runtime_args: Vec<OsString>,
    source_runtime_args: Vec<OsString>,
}

impl PackageProvider {
    pub(super) fn package_name(&self) -> &str {
        &self.package
    }

    pub(super) fn entrypoint(&self) -> &str {
        &self.entrypoint
    }

    pub(super) fn source_runtime_args(&self) -> &[OsString] {
        &self.source_runtime_args
    }
}

pub(super) fn ensure_local_state_directory(root: &Path, path: &Path) -> Result<(), String> {
    package_store::ensure_owned_dir(root, path)
}

pub(super) fn parse_provider(
    provider: &serde_json::Map<String, Value>,
    root_imports: Option<&Value>,
) -> Result<PackageProvider, String> {
    if let Some(key) = provider.keys().find(|key| {
        !matches!(
            key.as_str(),
            "kind" | "dependency" | "entrypoint" | "runtimeArgs"
        )
    }) {
        return Err(format!("unknown provider field {key:?}"));
    }
    let dependency = provider
        .get("dependency")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "dependency must be a non-empty project.json imports key".to_owned())?;
    let specifier = root_imports
        .and_then(Value::as_object)
        .and_then(|imports| imports.get(dependency))
        .and_then(Value::as_str)
        .ok_or_else(|| {
            format!("dependency {dependency:?} must select a root project.json imports string")
        })?;
    let (package, version) = parse_pin(specifier).ok_or_else(|| {
        format!("dependency {dependency:?} must be one exact root JSR package pin")
    })?;
    let entrypoint = provider
        .get("entrypoint")
        .and_then(Value::as_str)
        .ok_or_else(|| "entrypoint must be a public export key".to_owned())?;
    if !lykn_cli::dist::clean_export_key(entrypoint) {
        return Err("entrypoint must be `.` or a clean `./...` public export key".to_owned());
    }
    let runtime_args = match provider.get("runtimeArgs") {
        None => Vec::new(),
        Some(Value::Array(values)) => values
            .iter()
            .map(|value| value.as_str().map(str::to_owned))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| "runtimeArgs must contain only strings".to_owned())?,
        Some(_) => return Err("runtimeArgs must be an array of strings".to_owned()),
    };
    let normalized = super::normalized_runtime_args(&runtime_args)?;
    if normalized
        .iter()
        .any(|arg| arg == OsStr::new("--frozen=false"))
    {
        return Err(
            "runtimeArgs may not weaken frozen package resolution with --frozen=false".to_owned(),
        );
    }
    let source_runtime_args = normalized.clone();
    let normalized = normalized
        .into_iter()
        .filter(|arg| arg != OsStr::new("--frozen=true") && arg != OsStr::new("--cached-only"))
        .collect();
    Ok(PackageProvider {
        dependency: dependency.to_owned(),
        package,
        version,
        specifier: specifier.to_owned(),
        entrypoint: entrypoint.to_owned(),
        runtime_args: normalized,
        source_runtime_args,
    })
}

fn parse_pin(specifier: &str) -> Option<(String, String)> {
    let body = specifier.strip_prefix("jsr:")?;
    let (package, version) = body.rsplit_once('@')?;
    if !lykn_cli::dist::valid_scoped_package_name(package)
        || !lykn_cli::dist::valid_semver(version)
        || version.is_empty()
    {
        return None;
    }
    Some((package.to_owned(), version.to_owned()))
}

pub(super) struct RegistryAddRequest<'a> {
    pub specifier: &'a str,
    pub entrypoint_selector: Option<&'a str>,
    pub command_selector: Option<&'a str>,
    pub name_selector: Option<&'a str>,
    pub dependency_selector: Option<&'a str>,
    pub dry_run: bool,
    pub explicit_runtime_args: &'a [String],
    pub grants: &'a [String],
    pub offline: bool,
}

pub(super) fn add_registry(
    discovery: &super::Discovery,
    reserved: &BTreeSet<String>,
    request: RegistryAddRequest<'_>,
) -> Result<(), String> {
    add_registry_with(discovery, reserved, request, &PublicRegistry)
}

pub(super) fn is_registry_infrastructure_error(message: &str) -> bool {
    registry::is_infrastructure_message(message)
}

fn add_registry_with(
    discovery: &super::Discovery,
    reserved: &BTreeSet<String>,
    request: RegistryAddRequest<'_>,
    registry_source: &dyn RegistrySource,
) -> Result<(), String> {
    add_registry_with_activation(
        discovery,
        reserved,
        request,
        registry_source,
        package_store::write_lock_atomic,
        onboarding::commit_manifest_typed,
    )
}

fn add_registry_with_activation(
    discovery: &super::Discovery,
    reserved: &BTreeSet<String>,
    request: RegistryAddRequest<'_>,
    registry_source: &dyn RegistrySource,
    write_lock: impl Fn(&Path, &package_store::ToolLock) -> Result<(), package_store::LockWriteError>,
    activate_manifest: impl FnOnce(
        &ManifestSnapshot,
        &[u8],
    ) -> Result<(), onboarding::ManifestCommitError>,
) -> Result<(), String> {
    let RegistryAddRequest {
        specifier,
        entrypoint_selector,
        command_selector,
        name_selector,
        dependency_selector,
        dry_run,
        explicit_runtime_args,
        grants,
        offline,
    } = request;
    let (package, version) = parse_pin(specifier)
        .ok_or_else(|| "plugin add requires one exact `jsr:@scope/package@X.Y.Z` pin".to_owned())?;
    let root = discovery
        .root
        .as_deref()
        .ok_or_else(|| {
            "plugin add must run inside a consumer project containing project.json".to_owned()
        })?
        .canonicalize()
        .map_err(|error| format!("cannot resolve consumer project root: {error}"))?;
    let snapshot = onboarding::registry_manifest_snapshot(discovery, &root)?;
    let imports = snapshot
        .parsed
        .get("imports")
        .and_then(OrderedJson::as_object);
    let dependency = select_dependency(imports, specifier, &package, dependency_selector)?;
    let (lock, previous_lock_bytes) = package_store::load_lock(&root)?;
    let previous = lock.packages.get(&dependency).cloned();
    if offline
        && previous
            .as_ref()
            .is_none_or(|record| record.specifier != specifier)
    {
        return Err(format!(
            "offline add requires a matching prepared lock for dependency {dependency:?}; retry online"
        ));
    }
    let selected_integrity = previous
        .as_ref()
        .filter(|record| record.specifier == specifier)
        .map(|record| record.integrity.as_str());
    let inspection = inspect_registry_package(
        &root,
        &package,
        &version,
        selected_integrity,
        offline,
        registry_source,
    )?;
    let advertised_entrypoints = inspection
        .descriptor
        .entrypoints
        .keys()
        .cloned()
        .collect::<BTreeSet<_>>();
    let selection = onboarding::plan_installation(
        package.rsplit('/').next().unwrap_or(""),
        &advertised_entrypoints,
        inspection.descriptor.commands.as_deref(),
        command_selector,
        entrypoint_selector,
        name_selector,
        grants,
    )?;
    let entrypoint = selection.entrypoint.as_str();
    let name_text = selection.name.0.as_str();
    if offline {
        let record = previous.as_ref().ok_or_else(|| {
            format!(
                "offline add requires a matching prepared lock for dependency {dependency:?}; retry online"
            )
        })?;
        package_store::validate_lock_record(&dependency, record)?;
        if !record.entrypoints.contains(&entrypoint.to_owned()) {
            return Err(format!(
                "offline add requires entrypoint {entrypoint:?} in the selected dependency lock; retry online"
            ));
        }
        if record
            .entrypoints
            .iter()
            .any(|key| !inspection.descriptor.entrypoints.contains_key(key))
        {
            return Err(format!(
                "offline add requires the selected lock's complete export set for {dependency:?}; retry online"
            ));
        }
    }
    if reserved.contains(name_text) {
        return Err(format!(
            "command name {name_text:?} is reserved by a core command or alias"
        ));
    }
    if discovery.is_disabled(name_text) {
        return Err(format!(
            "command name {name_text:?} is already claimed by a disabled registration"
        ));
    }
    let generation_path =
        package_store::cache_path(&root, &package, &version, &inspection.integrity);
    let mut runtime_args = vec![
        "--no-prompt".to_owned(),
        "--allow-env=LYKN,LYKN_PLUGIN_CONTEXT".to_owned(),
    ];
    let asset_paths = inspection
        .assets
        .iter()
        .map(|asset| {
            generation_path
                .join("files")
                .join(asset)
                .strip_prefix(&root)
                .map(Path::to_path_buf)
                .map_err(|_| {
                    format!(
                        "verified package asset {} is outside the consumer root",
                        asset.display()
                    )
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if !asset_paths.is_empty() {
        let mut values = Vec::new();
        for path in asset_paths {
            let value = path.to_str().ok_or_else(|| {
                "plugin asset path is not valid UTF-8 and cannot be granted narrowly".to_owned()
            })?;
            if value.contains(',') {
                return Err(format!(
                    "plugin asset path {value:?} contains a comma and cannot be represented as a narrow Deno read grant"
                ));
            }
            values.push(value.to_owned());
        }
        runtime_args.push(format!("--allow-read={}", values.join(",")));
    }
    if !selection.missing_grants.is_empty() {
        onboarding::print_registry_missing_consent(
            &selection,
            &runtime_args,
            explicit_runtime_args,
        );
        return Err(format!(
            "missing explicit declaration consent: {}",
            onboarding::format_registry_grants(&selection.missing_grants)
        ));
    }
    for argument in
        onboarding::validate_explicit_runtime_args_for_registry(explicit_runtime_args, &root)?
    {
        if !runtime_args.contains(&argument) {
            runtime_args.push(argument);
        }
    }
    for argument in onboarding::validate_explicit_runtime_args_for_registry(
        &selection.capability_runtime_args,
        &root,
    )? {
        if !runtime_args.contains(&argument) {
            runtime_args.push(argument);
        }
    }
    let registration = onboarding::package_registration_node(
        &selection.name,
        &dependency,
        entrypoint,
        &selection.summary,
        &runtime_args,
    );
    let mut proposed = snapshot.parsed.clone();
    onboarding::install_registry_import(&mut proposed, &dependency, specifier)?;
    let identical_registration =
        onboarding::install_registry_registration(&mut proposed, &registration)?;
    let proposed_bytes = if proposed == snapshot.parsed {
        snapshot.original.clone()
    } else {
        proposed.pretty_bytes()?
    };
    print_registry_plan(RegistryPlan {
        root: &root,
        specifier,
        dependency: &dependency,
        entrypoint,
        name: name_text,
        selection: &selection,
        runtime_args: &runtime_args,
        inspection: &inspection,
        dry_run,
    });
    if dry_run {
        return Ok(());
    }
    prepare_registry_add(
        RegistryPreparationIntent {
            root: &root,
            snapshot: &snapshot,
            proposed_manifest: &proposed_bytes,
            group: PackageGroup {
                package,
                version,
                specifier: specifier.to_owned(),
                entrypoints: BTreeSet::from([entrypoint.to_owned()]),
            },
            dependency,
            inspected_integrity: inspection.integrity,
            lock,
            previous_lock_bytes,
            offline,
        },
        registry_source,
        write_lock,
        activate_manifest,
    )?;
    if identical_registration {
        println!(
            "plugin command {name_text:?} is already configured identically; verified package state is ready"
        );
    } else {
        println!("Added registry plugin command {name_text:?} from {specifier}.");
    }
    Ok(())
}

struct RegistryInspection {
    metadata: RegistryMetadata,
    descriptor: package_store::Descriptor,
    assets: Vec<PathBuf>,
    integrity: String,
}

fn select_dependency(
    imports: Option<&indexmap::IndexMap<String, OrderedJson>>,
    specifier: &str,
    package: &str,
    explicit: Option<&str>,
) -> Result<String, String> {
    if let Some(key) = explicit {
        if key.is_empty() {
            return Err("--dependency requires a non-empty imports key".to_owned());
        }
        if let Some(value) = imports.and_then(|imports| imports.get(key))
            && value.as_str() != Some(specifier)
        {
            return Err(format!(
                "consumer import key {key:?} already selects another value"
            ));
        }
        return Ok(key.to_owned());
    }
    let matches = imports
        .into_iter()
        .flat_map(|imports| imports.iter())
        .filter_map(|(key, value)| (value.as_str() == Some(specifier)).then_some(key.clone()))
        .collect::<BTreeSet<_>>();
    if matches.len() == 1 {
        return Ok(matches.into_iter().next().unwrap());
    }
    if matches.len() > 1 {
        return Err(format!(
            "multiple project.json imports keys select {specifier}; choose one with --dependency: {}",
            matches.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    if imports.and_then(|imports| imports.get(package)).is_some() {
        return Err(format!(
            "canonical package import key {package:?} is occupied; choose an explicit --dependency key"
        ));
    }
    Ok(package.to_owned())
}

struct TemporaryRegistryDir(PathBuf);

impl TemporaryRegistryDir {
    fn create() -> Result<Self, String> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "lykn-plugin-add-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).map_err(|error| {
            format!(
                "cannot create temporary registry cache {}: {error}",
                path.display()
            )
        })?;
        Ok(Self(path))
    }
}

impl Drop for TemporaryRegistryDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn inspect_registry_package(
    root: &Path,
    package: &str,
    version: &str,
    expected_integrity: Option<&str>,
    offline: bool,
    registry_source: &dyn RegistrySource,
) -> Result<RegistryInspection, String> {
    let temporary = if offline {
        None
    } else {
        Some(TemporaryRegistryDir::create()?)
    };
    let deno_dir = temporary
        .as_ref()
        .map(|dir| dir.0.as_path())
        .unwrap_or_else(|| root);
    let metadata_parts = package.split('/').collect::<Vec<_>>();
    let metadata_key = format!("{version}_meta.json");
    let metadata_path = [metadata_parts[0], metadata_parts[1], metadata_key.as_str()];
    let cached_generation = if let Some(integrity) = expected_integrity {
        let path = package_store::cache_path(root, package, version, integrity);
        if package_store::existing_owned_path(root, &path)? {
            let metadata = fs::symlink_metadata(&path).map_err(|error| {
                format!(
                    "cannot inspect cached package generation {}: {error}",
                    path.display()
                )
            })?;
            if !metadata.is_dir() {
                return Err(format!(
                    "cached package generation {} is not an owned directory",
                    path.display()
                ));
            }
            Some(path)
        } else if offline {
            return Err(format!(
                "offline add requires the selected package generation; run online add for {package}@{version}"
            ));
        } else {
            None
        }
    } else {
        None
    };
    let (raw_metadata, mut cached_generation) = if let Some(generation) = cached_generation {
        let raw = package_store::read_regular_file(&generation.join(package_store::METADATA_FILE))
            .map_err(|error| format!("cached package generation is corrupt: {error}"))?;
        if package_store::metadata_integrity(&raw) != expected_integrity.unwrap_or_default() {
            return Err(
                "cached registry metadata integrity does not match the selected tool lock"
                    .to_owned(),
            );
        }
        (raw, Some(generation))
    } else if offline {
        return Err("offline add requires a matching prepared package generation".to_owned());
    } else {
        let raw = registry_source
            .fetch(&metadata_path, package_store::MAX_METADATA_BYTES, deno_dir)
            .map_err(|error| {
                error_context(format!("registry metadata for {package}@{version}"), error)
            })?;
        (raw, None)
    };
    let integrity = package_store::metadata_integrity(&raw_metadata);
    if expected_integrity.is_some_and(|expected| expected != integrity) {
        return Err(format!(
            "registry metadata for {package}@{version} no longer matches the committed integrity"
        ));
    }
    if cached_generation.is_none() {
        let candidate = package_store::cache_path(root, package, version, &integrity);
        if package_store::existing_owned_path(root, &candidate)? {
            let metadata = fs::symlink_metadata(&candidate).map_err(|error| {
                format!(
                    "cannot inspect cached package generation {}: {error}",
                    candidate.display()
                )
            })?;
            if !metadata.is_dir() {
                return Err(format!(
                    "cached package generation {} is not a directory",
                    candidate.display()
                ));
            }
            let cached_raw =
                package_store::read_regular_file(&candidate.join(package_store::METADATA_FILE))
                    .map_err(|error| format!("cached package generation is corrupt: {error}"))?;
            if package_store::metadata_integrity(&cached_raw) != integrity {
                return Err(format!(
                    "cached package metadata integrity is corrupt at {}",
                    candidate.display()
                ));
            }
            cached_generation = Some(candidate);
        }
    }
    let metadata = package_store::parse_metadata(&raw_metadata)?;
    let descriptor_file = metadata
        .files
        .get(package_store::DESCRIPTOR_FILE)
        .ok_or_else(|| "registry manifest does not contain lykn-plugin.json".to_owned())?;
    if descriptor_file.size > package_store::MAX_METADATA_BYTES {
        return Err(
            "published plugin descriptor exceeds the 64 MiB static inspection limit".to_owned(),
        );
    }
    let descriptor_bytes = if let Some(generation) = &cached_generation {
        let descriptor_path = generation.join("files").join(&descriptor_file.relative);
        if !package_store::existing_owned_path(root, &descriptor_path)? {
            return Err(format!(
                "cached plugin descriptor {} is missing",
                descriptor_path.display()
            ));
        }
        package_store::read_regular_file(&descriptor_path)?
    } else {
        let path = [
            metadata_parts[0],
            metadata_parts[1],
            version,
            package_store::DESCRIPTOR_FILE,
        ];
        registry_source
            .fetch(&path, descriptor_file.size, deno_dir)
            .map_err(|error| {
                error_context(format!("plugin descriptor for {package}@{version}"), error)
            })?
    };
    if descriptor_bytes.len() as u64 != descriptor_file.size
        || package_store::sha_integrity(&descriptor_bytes) != descriptor_file.checksum
    {
        return Err(
            "published plugin descriptor size or checksum does not match registry metadata"
                .to_owned(),
        );
    }
    let descriptor: package_store::Descriptor = serde_json::from_slice(&descriptor_bytes)
        .map_err(|error| format!("invalid published plugin descriptor: {error}"))?;
    let assets = package_store::validate_descriptor_members(
        &descriptor,
        package,
        version,
        &metadata.exports,
        Some(&metadata.files),
    )?;
    if let Some(generation) = cached_generation {
        package_store::verify_inventory(&generation, &metadata)?;
    }
    Ok(RegistryInspection {
        metadata,
        descriptor,
        assets,
        integrity,
    })
}

struct RegistryPlan<'a> {
    root: &'a Path,
    specifier: &'a str,
    dependency: &'a str,
    entrypoint: &'a str,
    name: &'a str,
    selection: &'a onboarding::InstallationPlan,
    runtime_args: &'a [String],
    inspection: &'a RegistryInspection,
    dry_run: bool,
}

fn print_registry_plan(plan: RegistryPlan<'_>) {
    let RegistryPlan {
        root,
        specifier,
        dependency,
        entrypoint,
        name,
        selection,
        runtime_args,
        inspection,
        dry_run,
    } = plan;
    println!(
        "{} registry plugin registration:",
        if dry_run { "Would add" } else { "Preparing" }
    );
    println!("  package: {specifier}");
    println!("  dependency key: {dependency}");
    println!("  entrypoint: {entrypoint}");
    println!("  command: {name}");
    if let Some(declaration) = &selection.declaration_name {
        println!("  selected provider declaration: {declaration:?}");
    }
    println!("  summary: {:?}", selection.summary);
    if !selection.requested_capabilities.is_empty() {
        println!(
            "  requested extra capabilities: {}",
            onboarding::format_registry_grants(&selection.requested_capabilities)
        );
        println!(
            "  explicitly acknowledged capabilities: {}",
            onboarding::format_registry_grants(&selection.provided_grants)
        );
    }
    println!("  metadata integrity: {}", inspection.integrity);
    println!(
        "  runtime grants: {}",
        super::onboarding::format_shell_arguments(runtime_args)
    );
    println!(
        "  declared assets: {}",
        inspection
            .assets
            .iter()
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!(
        "  verified package files: {}",
        inspection
            .metadata
            .files
            .keys()
            .cloned()
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!(
        "  planned changes: exact root import {dependency:?} = {specifier}; package command registration named {name:?}; verified generation and selected dependency lock"
    );
    println!(
        "  consumer project: {}",
        root.join("project.json").display()
    );
    if dry_run {
        println!(
            "  dry run fetches bounded registry metadata and descriptor but writes no persistent consumer cache, tool lock, or manifest; it does not run package graph preflight or evaluate provider code"
        );
    }
}

struct RegistryPreparationIntent<'a> {
    root: &'a Path,
    snapshot: &'a ManifestSnapshot,
    proposed_manifest: &'a [u8],
    group: PackageGroup,
    dependency: String,
    inspected_integrity: String,
    lock: package_store::ToolLock,
    previous_lock_bytes: Option<Vec<u8>>,
    offline: bool,
}

fn prepare_registry_add(
    intent: RegistryPreparationIntent<'_>,
    registry_source: &dyn RegistrySource,
    write_lock: impl Fn(&Path, &package_store::ToolLock) -> Result<(), package_store::LockWriteError>,
    activate_manifest: impl FnOnce(
        &ManifestSnapshot,
        &[u8],
    ) -> Result<(), onboarding::ManifestCommitError>,
) -> Result<(), String> {
    let RegistryPreparationIntent {
        root,
        snapshot,
        proposed_manifest,
        group,
        dependency,
        inspected_integrity,
        mut lock,
        previous_lock_bytes,
        offline,
    } = intent;
    let guard = PrepareGuard::acquire(root)?;
    let project_path = root.join("project.json");
    if fs::read(&project_path).ok().as_deref() != Some(snapshot.original.as_slice()) {
        return Err(
            "consumer project.json changed before registry preparation; retry plugin add"
                .to_owned(),
        );
    }
    if package_store::load_lock(root)?.1 != previous_lock_bytes {
        return Err(
            "consumer plugin lock changed before registry preparation; retry plugin add".to_owned(),
        );
    }
    let previous = lock.packages.get(&dependency).cloned();
    let package_intent = PackagePreparationIntent {
        snapshot: ConsumerSnapshot {
            manifest: snapshot.original.clone(),
            tool_lock: previous_lock_bytes.clone(),
        },
        aliases: BTreeMap::from([(
            dependency.clone(),
            AliasPreparation {
                group,
                previous,
                expected_integrity: Some(inspected_integrity),
                preserve_same_pin_entrypoints: true,
                prepare_command: None,
            },
        )]),
        frozen: offline,
        offline,
    };
    let mut prepared = prepare_package_state(root, package_intent, registry_source)?;
    let project_path = root.join("project.json");
    validate_prepare_snapshot(
        root,
        &project_path,
        &prepared.snapshot.manifest,
        &prepared.snapshot.tool_lock,
    )?;
    let record = prepared
        .records
        .remove(&dependency)
        .expect("registry preparation returns the requested dependency record");
    let lock_changed = lock.packages.get(&dependency) != Some(&record);
    lock.packages.insert(dependency.clone(), record);
    publish_generations(&mut prepared.generations)?;

    let expected_lock_bytes = if lock_changed {
        let mut bytes = serde_json::to_vec_pretty(&lock)
            .map_err(|error| format!("cannot encode updated tool lock: {error}"))?;
        bytes.push(b'\n');
        Some(bytes)
    } else {
        previous_lock_bytes.clone()
    };
    if lock_changed {
        match write_lock(root, &lock) {
            Ok(()) => {}
            Err(package_store::LockWriteError::BeforeCommit(message)) => {
                let state = if proposed_manifest == snapshot.original {
                    "the identical existing registration remains active"
                } else {
                    "the new command remains inactive"
                };
                return Err(format!(
                    "{message}; old tool lock remains selected, manifest activation was not attempted, and the prepared generation may be retained; {state}"
                ));
            }
            Err(package_store::LockWriteError::CommittedDurabilityUnconfirmed {
                lock_path,
                detail,
            }) => {
                let state = if proposed_manifest == snapshot.original {
                    "the identical existing registration remains active"
                } else {
                    "the new command remains inactive"
                };
                return Err(format!(
                    "plugin add COMMITTED: tool lock {} was renamed but parent-directory durability is unconfirmed: {detail}; manifest activation was not attempted; {state}",
                    lock_path.display()
                ));
            }
        }
    }
    let project_unchanged =
        fs::read(&project_path).ok().as_deref() == Some(prepared.snapshot.manifest.as_slice());
    let lock_unchanged = package_store::load_lock(root)?.1 == expected_lock_bytes;
    if !project_unchanged || !lock_unchanged {
        return Err(format!(
            "consumer project or plugin lock changed before manifest activation (project unchanged: {project_unchanged}, lock unchanged: {lock_unchanged}); activation was not attempted and prepared state is retained"
        ));
    }
    if proposed_manifest != snapshot.original {
        activate_manifest(snapshot, proposed_manifest).map_err(|error| match error {
            onboarding::ManifestCommitError::BeforeCommit(message) => {
                format!("prepared package state is committed but inactive: {message}")
            }
            onboarding::ManifestCommitError::CommittedDurability(message) => message,
        })?;
    }
    drop(guard);
    Ok(())
}

pub(super) fn prepare(
    discovery: &super::Discovery,
    names: &[String],
    frozen: bool,
    offline: bool,
) -> i32 {
    let Some(root) = discovery.root.as_deref() else {
        eprintln!("error: plugin preparation requires a project.json workspace");
        return 2;
    };
    if names.is_empty() && discovery.has_diagnostics() {
        discovery.print_diagnostics();
        eprintln!("error: select valid package plugin names explicitly to prepare them");
        return 2;
    }
    let mut selected = BTreeMap::<String, (&PluginCommand, &PackageProvider)>::new();
    if names.is_empty() {
        for plugin in discovery.commands.values() {
            if let super::Provider::Package(package) = &plugin.provider {
                selected.insert(plugin.name.0.clone(), (plugin, package));
            }
        }
    } else {
        for name in names {
            let Some(plugin) = discovery.get(name) else {
                eprintln!("error: unknown or disabled plugin command {name:?}");
                return 2;
            };
            let super::Provider::Package(package) = &plugin.provider else {
                eprintln!("error: plugin command {name:?} is not a package provider");
                return 2;
            };
            selected.insert(plugin.name.0.clone(), (plugin, package));
        }
    }
    if selected.is_empty() {
        eprintln!("error: no package plugin commands are registered");
        return 2;
    }
    match prepare_selected(root, discovery, selected, frozen, offline) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("error: {}", registry::strip_error_kind(&error));
            if registry::is_infrastructure_message(&error) {
                1
            } else {
                2
            }
        }
    }
}

pub(super) fn launch(
    plugin: &PluginCommand,
    provider: &PackageProvider,
    consumer_root: &Path,
    lykn_executable: &str,
    context: String,
    tail: &[OsString],
) -> Result<ExitStatus, PluginError> {
    launch_prepared(
        plugin,
        provider,
        consumer_root,
        lykn_executable,
        context,
        tail,
    )
}

#[derive(Debug)]
struct PackageGroup {
    package: String,
    version: String,
    specifier: String,
    entrypoints: BTreeSet<String>,
}

struct ConsumerSnapshot {
    manifest: Vec<u8>,
    tool_lock: Option<Vec<u8>>,
}

struct AliasPreparation {
    group: PackageGroup,
    previous: Option<PackageRecord>,
    expected_integrity: Option<String>,
    preserve_same_pin_entrypoints: bool,
    prepare_command: Option<String>,
}

struct PackagePreparationIntent {
    snapshot: ConsumerSnapshot,
    aliases: BTreeMap<String, AliasPreparation>,
    frozen: bool,
    offline: bool,
}

struct PreparedPackageState {
    snapshot: ConsumerSnapshot,
    generations: BTreeMap<(String, String), GenerationWork>,
    records: BTreeMap<String, PackageRecord>,
}

trait RegistrySource {
    fn fetch(&self, path: &[&str], max_bytes: u64, deno_dir: &Path) -> Result<Vec<u8>, String>;

    fn fetch_to_file(
        &self,
        path: &[&str],
        max_bytes: u64,
        deno_dir: &Path,
        destination: &Path,
    ) -> Result<registry::FileOutput, String> {
        let bytes = self.fetch(path, max_bytes, deno_dir)?;
        if bytes.len() as u64 > max_bytes {
            return Err("registry response exceeded its declared size limit".to_owned());
        }
        let mut output = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(destination)
            .map_err(|error| format!("cannot create {}: {error}", destination.display()))?;
        output
            .write_all(&bytes)
            .and_then(|_| output.sync_all())
            .map_err(|error| format!("cannot write {}: {error}", destination.display()))?;
        Ok(registry::FileOutput {
            size: bytes.len() as u64,
            checksum: package_store::sha_integrity(&bytes),
        })
    }
}

struct PublicRegistry;

impl RegistrySource for PublicRegistry {
    fn fetch(&self, path: &[&str], max_bytes: u64, deno_dir: &Path) -> Result<Vec<u8>, String> {
        registry::fetch(path, max_bytes, deno_dir).map_err(registry::error_message)
    }

    fn fetch_to_file(
        &self,
        path: &[&str],
        max_bytes: u64,
        deno_dir: &Path,
        destination: &Path,
    ) -> Result<registry::FileOutput, String> {
        registry::fetch_to_file(path, max_bytes, deno_dir, destination)
            .map_err(registry::error_message)
    }
}

struct StagingPath(PathBuf);

type GenerationBuild = (
    PathBuf,
    PathBuf,
    RegistryMetadata,
    String,
    Option<StagingPath>,
);
type CachedGeneration = Option<GenerationBuild>;

struct GenerationWork {
    generation: PathBuf,
    final_path: PathBuf,
    metadata: RegistryMetadata,
    integrity: String,
    staging: Option<StagingPath>,
}

fn prepare_package_state(
    root: &Path,
    intent: PackagePreparationIntent,
    registry_source: &dyn RegistrySource,
) -> Result<PreparedPackageState, String> {
    let mut generations = BTreeMap::<(String, String), GenerationWork>::new();
    let mut records = BTreeMap::new();
    for (alias, preparation) in intent.aliases {
        let AliasPreparation {
            group,
            previous,
            expected_integrity,
            preserve_same_pin_entrypoints,
            prepare_command,
        } = preparation;
        let same_pin = previous
            .as_ref()
            .is_some_and(|record| record.specifier == group.specifier);
        if intent.frozen {
            let record = previous.as_ref().ok_or_else(|| {
                format!(
                    "package alias {alias:?} is not prepared; run `lykn plugin prepare {}`",
                    prepare_command.as_deref().unwrap_or("")
                )
            })?;
            if record.specifier != group.specifier {
                return Err(format!(
                    "package alias {alias:?} pin changed; run `lykn plugin prepare`"
                ));
            }
            if !group
                .entrypoints
                .iter()
                .all(|key| record.entrypoints.binary_search(key).is_ok())
            {
                return Err(format!(
                    "package alias {alias:?} entrypoint is not prepared; run `lykn plugin prepare`"
                ));
            }
        }
        let mut entrypoints = group.entrypoints;
        if same_pin && preserve_same_pin_entrypoints {
            entrypoints.extend(previous.as_ref().unwrap().entrypoints.iter().cloned());
        }
        let record_integrity = if same_pin {
            previous.as_ref().unwrap().integrity.clone()
        } else {
            expected_integrity.clone().unwrap_or_default()
        };
        if expected_integrity
            .as_ref()
            .is_some_and(|expected| expected != &record_integrity)
        {
            return Err(format!(
                "inspected package metadata integrity changed for dependency {alias:?}"
            ));
        }
        let generation_key = (group.package.clone(), group.version.clone());
        if !generations.contains_key(&generation_key) {
            let expected = (!record_integrity.is_empty()).then_some(record_integrity.as_str());
            let (generation, final_path, metadata, integrity, staging) = prepare_generation(
                root,
                &group.package,
                &group.version,
                expected,
                intent.offline,
                registry_source,
            )?;
            generations.insert(
                generation_key.clone(),
                GenerationWork {
                    generation,
                    final_path,
                    metadata,
                    integrity,
                    staging,
                },
            );
        }
        let prepared = generations.get(&generation_key).unwrap();
        if !record_integrity.is_empty() && prepared.integrity != record_integrity {
            return Err(format!(
                "dependency alias {alias:?} has a conflicting locked metadata integrity for {}@{}",
                group.package, group.version
            ));
        }
        for entrypoint in &entrypoints {
            package_store::validate_descriptor(
                &prepared.generation.join("files"),
                &group.package,
                &group.version,
                entrypoint,
                &prepared.metadata.exports,
            )?;
        }
        let deno_lock = prepare_graph(GraphPreparation {
            root,
            files_root: &prepared.generation.join("files"),
            metadata: &prepared.metadata,
            entrypoints: &entrypoints,
            prior_lock: same_pin.then(|| previous.as_ref().unwrap().deno_lock.clone()),
            frozen: intent.frozen,
            offline: intent.offline,
            alias: &alias,
        })?;
        let record = PackageRecord {
            specifier: group.specifier,
            integrity: prepared.integrity.clone(),
            entrypoints: entrypoints.into_iter().collect(),
            deno_lock,
        };
        package_store::validate_lock_record(&alias, &record)?;
        records.insert(alias, record);
    }
    Ok(PreparedPackageState {
        snapshot: intent.snapshot,
        generations,
        records,
    })
}

impl Drop for StagingPath {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct PrepareGuard(PathBuf);

impl PrepareGuard {
    fn acquire(root: &Path) -> Result<Self, String> {
        let directory = root.join("target/lykn/plugins");
        package_store::ensure_owned_dir(root, &directory)?;
        let path = directory.join("prepare.guard");
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(_) => Ok(Self(path)),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                Err("another lykn plugin preparation is active".to_owned())
            }
            Err(error) => Err(format!(
                "cannot acquire preparation guard {}: {error}",
                path.display()
            )),
        }
    }
}

impl Drop for PrepareGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn prepare_selected(
    root: &Path,
    discovery: &super::Discovery,
    selected: BTreeMap<String, (&PluginCommand, &PackageProvider)>,
    frozen: bool,
    offline: bool,
) -> Result<(), String> {
    prepare_selected_with(root, discovery, selected, frozen, offline, &PublicRegistry)
}

fn prepare_selected_with(
    root: &Path,
    discovery: &super::Discovery,
    selected: BTreeMap<String, (&PluginCommand, &PackageProvider)>,
    frozen: bool,
    offline: bool,
    registry_source: &dyn RegistrySource,
) -> Result<(), String> {
    prepare_selected_impl(
        root,
        discovery,
        selected,
        frozen,
        offline,
        registry_source,
        package_store::write_lock_atomic,
    )
}

#[cfg(test)]
fn prepare_selected_with_lock_writer(
    root: &Path,
    discovery: &super::Discovery,
    selected: BTreeMap<String, (&PluginCommand, &PackageProvider)>,
    frozen: bool,
    offline: bool,
    registry_source: &dyn RegistrySource,
    write_lock: impl Fn(&Path, &package_store::ToolLock) -> Result<(), package_store::LockWriteError>,
) -> Result<(), String> {
    prepare_selected_impl(
        root,
        discovery,
        selected,
        frozen,
        offline,
        registry_source,
        write_lock,
    )
}

fn prepare_selected_impl(
    root: &Path,
    discovery: &super::Discovery,
    selected: BTreeMap<String, (&PluginCommand, &PackageProvider)>,
    frozen: bool,
    offline: bool,
    registry_source: &dyn RegistrySource,
    write_lock: impl Fn(&Path, &package_store::ToolLock) -> Result<(), package_store::LockWriteError>,
) -> Result<(), String> {
    let guard = PrepareGuard::acquire(root)?;
    package_store::ensure_owned_dir(root, &package_deno_dir(root))?;
    let project_path = root.join("project.json");
    let source_snapshot = fs::read(&project_path)
        .map_err(|error| format!("cannot read {}: {error}", project_path.display()))?;
    if discovery.project_source.as_deref() != Some(source_snapshot.as_slice()) {
        return Err(
            "consumer project.json changed during plugin discovery; retry prepare".to_owned(),
        );
    }
    let (mut lock, previous_lock_bytes) = package_store::load_lock(root)?;
    let mut groups = BTreeMap::<String, PackageGroup>::new();
    for (_, provider) in selected.values() {
        let group = groups
            .entry(provider.dependency.clone())
            .or_insert_with(|| PackageGroup {
                package: provider.package.clone(),
                version: provider.version.clone(),
                specifier: provider.specifier.clone(),
                entrypoints: BTreeSet::new(),
            });
        if group.package != provider.package || group.version != provider.version {
            return Err(format!(
                "dependency alias {:?} selects conflicting package pins",
                provider.dependency
            ));
        }
        group.entrypoints.insert(provider.entrypoint.clone());
    }

    let aliases = groups
        .into_iter()
        .map(|(alias, group)| {
            let prepare_command = selected
                .values()
                .find(|(_, provider)| provider.dependency == alias)
                .map(|(command, _)| command.name.0.clone());
            let previous = lock.packages.get(&alias).cloned();
            (
                alias,
                AliasPreparation {
                    group,
                    previous,
                    expected_integrity: None,
                    preserve_same_pin_entrypoints: !frozen,
                    prepare_command,
                },
            )
        })
        .collect();
    let mut prepared = prepare_package_state(
        root,
        PackagePreparationIntent {
            snapshot: ConsumerSnapshot {
                manifest: source_snapshot,
                tool_lock: previous_lock_bytes,
            },
            aliases,
            frozen,
            offline,
        },
        registry_source,
    )?;
    if frozen {
        validate_prepare_snapshot(
            root,
            &project_path,
            &prepared.snapshot.manifest,
            &prepared.snapshot.tool_lock,
        )?;
        publish_generations(&mut prepared.generations)?;
        drop(guard);
        return Ok(());
    }
    let mut lock_changed = false;
    for (alias, record) in &prepared.records {
        lock_changed |= lock.packages.get(alias) != Some(record);
        lock.packages.insert(alias.clone(), record.clone());
    }
    let has_staged_generation = prepared
        .generations
        .values()
        .any(|generation| generation.staging.is_some());
    if !lock_changed && !has_staged_generation {
        validate_prepare_snapshot(
            root,
            &project_path,
            &prepared.snapshot.manifest,
            &prepared.snapshot.tool_lock,
        )?;
        return Ok(());
    }
    validate_prepare_snapshot(
        root,
        &project_path,
        &prepared.snapshot.manifest,
        &prepared.snapshot.tool_lock,
    )?;
    publish_generations(&mut prepared.generations)?;
    if lock_changed {
        write_lock(root, &lock).map_err(package_store::LockWriteError::diagnostic)?;
    }
    drop(guard);
    Ok(())
}

fn publish_generations(
    generations: &mut BTreeMap<(String, String), GenerationWork>,
) -> Result<(), String> {
    for generation in generations.values_mut() {
        publish_generation(generation)?;
    }
    Ok(())
}

fn validate_prepare_snapshot(
    root: &Path,
    project_path: &Path,
    source_snapshot: &[u8],
    previous_lock_bytes: &Option<Vec<u8>>,
) -> Result<(), String> {
    if fs::read(project_path).ok().as_deref() != Some(source_snapshot) {
        return Err(
            "consumer project.json changed during preparation; no lock was committed".to_owned(),
        );
    }
    if fs::read(root.join(package_store::TOOL_LOCK)).ok().as_ref() != previous_lock_bytes.as_ref() {
        return Err(
            "consumer plugin lock changed during preparation; no lock was committed".to_owned(),
        );
    }
    Ok(())
}

fn publish_generation(generation: &mut GenerationWork) -> Result<(), String> {
    let Some(staging) = generation.staging.take() else {
        return Ok(());
    };
    match fs::symlink_metadata(&generation.final_path) {
        Ok(_) => {
            return Err(format!(
                "prepared cache generation appeared during preparation: {}",
                generation.final_path.display()
            ));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "cannot inspect prepared cache generation {}: {error}",
                generation.final_path.display()
            ));
        }
    }
    fs::rename(&staging.0, &generation.final_path).map_err(|error| {
        format!(
            "cannot publish prepared generation {}: {error}",
            generation.final_path.display()
        )
    })?;
    generation.generation = generation.final_path.clone();
    Ok(())
}

fn prepare_generation(
    root: &Path,
    package: &str,
    version: &str,
    expected_integrity: Option<&str>,
    offline: bool,
    registry_source: &dyn RegistrySource,
) -> Result<GenerationBuild, String> {
    let target = root.join("target/lykn/plugins/packages");
    package_store::ensure_owned_dir(root, &target)?;
    let metadata_version = format!("{version}_meta.json");
    let metadata_path = [
        package.split('/').next().unwrap_or(""),
        package.split('/').nth(1).unwrap_or(""),
        metadata_version.as_str(),
    ];
    let raw = if let Some(integrity) = expected_integrity {
        let old = package_store::cache_path(root, package, version, integrity);
        let parent = old
            .parent()
            .ok_or_else(|| "invalid package cache generation path".to_owned())?;
        package_store::ensure_owned_dir(root, parent)?;
        let old_present = match fs::symlink_metadata(&old) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
                return Err(format!(
                    "package cache generation {} is not an owned directory",
                    old.display()
                ));
            }
            Ok(_) => true,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
            Err(error) => {
                return Err(format!(
                    "cannot inspect package cache {}: {error}",
                    old.display()
                ));
            }
        };
        if old_present {
            let metadata_path = old.join(package_store::METADATA_FILE);
            let metadata_state = fs::symlink_metadata(&metadata_path).map_err(|error| {
                format!(
                    "cached package generation {} is corrupt: cannot inspect metadata: {error}",
                    old.display()
                )
            })?;
            if metadata_state.file_type().is_symlink() || !metadata_state.file_type().is_file() {
                return Err(format!(
                    "cached package generation {} is corrupt: metadata is not a regular file",
                    old.display()
                ));
            }
            let raw = package_store::read_regular_file(&metadata_path)?;
            if package_store::metadata_integrity(&raw) != integrity {
                return Err(format!(
                    "cached registry metadata integrity is corrupt at {}",
                    old.display()
                ));
            }
            Some((raw, old))
        } else if offline {
            return Err(format!(
                "cached package {package}@{version} is missing; run `lykn plugin prepare`"
            ));
        } else {
            let raw = registry_source
                .fetch(
                    &metadata_path,
                    package_store::MAX_METADATA_BYTES,
                    &package_deno_dir(root),
                )
                .map_err(|error| {
                    error_context(format!("registry metadata for {package}@{version}"), error)
                })?;
            if package_store::metadata_integrity(&raw) != integrity {
                return Err(format!(
                    "registry metadata for {package}@{version} no longer matches the committed integrity"
                ));
            }
            Some((raw, PathBuf::new()))
        }
    } else if offline {
        return Err(format!(
            "package {package}@{version} has no prepared integrity; run `lykn plugin prepare`"
        ));
    } else {
        if let Some(cached) = find_cached_generation(root, package, version)? {
            return Ok(cached);
        }
        Some((
            registry_source
                .fetch(
                    &metadata_path,
                    package_store::MAX_METADATA_BYTES,
                    &package_deno_dir(root),
                )
                .map_err(|error| {
                    error_context(format!("registry metadata for {package}@{version}"), error)
                })?,
            PathBuf::new(),
        ))
    };
    if let Some((raw, cached_root)) = raw {
        let integrity = package_store::metadata_integrity(&raw);
        let metadata = package_store::parse_metadata(&raw)?;
        if !cached_root.as_os_str().is_empty() {
            package_store::verify_inventory(&cached_root, &metadata)?;
            return Ok((cached_root.clone(), cached_root, metadata, integrity, None));
        }
        return build_generation(
            root,
            package,
            version,
            raw,
            metadata,
            integrity,
            registry_source,
        );
    }
    let raw = registry_source
        .fetch(
            &metadata_path,
            package_store::MAX_METADATA_BYTES,
            &package_deno_dir(root),
        )
        .map_err(|error| {
            error_context(format!("registry metadata for {package}@{version}"), error)
        })?;
    let integrity = package_store::metadata_integrity(&raw);
    if expected_integrity.is_some_and(|expected| expected != integrity) {
        return Err(format!(
            "registry metadata for {package}@{version} failed locked integrity"
        ));
    }
    let metadata = package_store::parse_metadata(&raw)?;
    build_generation(
        root,
        package,
        version,
        raw,
        metadata,
        integrity,
        registry_source,
    )
}

fn find_cached_generation(
    root: &Path,
    package: &str,
    version: &str,
) -> Result<CachedGeneration, String> {
    let marker = format!("sha256-{}", "0".repeat(64));
    let version_dir = package_store::cache_path(root, package, version, &marker)
        .parent()
        .ok_or_else(|| "invalid package cache version path".to_owned())?
        .to_path_buf();
    package_store::ensure_owned_dir(root, &version_dir)?;
    let mut found = None;
    for entry in fs::read_dir(&version_dir).map_err(|error| {
        format!(
            "cannot read package cache {}: {error}",
            version_dir.display()
        )
    })? {
        let entry =
            entry.map_err(|error| format!("cannot inspect package cache entry: {error}"))?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path)
            .map_err(|error| format!("cannot inspect {}: {error}", path.display()))?;
        if metadata.file_type().is_symlink() {
            return Err(format!("package cache contains symlink {}", path.display()));
        }
        if !metadata.is_dir() || entry.file_name().to_string_lossy().starts_with(".staging-") {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.len() != 64
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(format!(
                "package cache has an invalid generation name {}",
                path.display()
            ));
        }
        let raw = package_store::read_regular_file(&path.join(package_store::METADATA_FILE))?;
        let integrity = package_store::metadata_integrity(&raw);
        if integrity.strip_prefix("sha256-") != Some(name.as_str()) {
            return Err(format!(
                "package cache generation metadata does not match {}",
                path.display()
            ));
        }
        let package_metadata = package_store::parse_metadata(&raw)?;
        package_store::verify_inventory(&path, &package_metadata)?;
        if found.is_some() {
            return Err(format!(
                "multiple package cache generations exist for {package}@{version}"
            ));
        }
        found = Some((path.clone(), path, package_metadata, integrity, None));
    }
    Ok(found)
}

fn build_generation(
    root: &Path,
    package: &str,
    version: &str,
    raw: Vec<u8>,
    metadata: RegistryMetadata,
    integrity: String,
    registry_source: &dyn RegistrySource,
) -> Result<GenerationBuild, String> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let final_path = package_store::cache_path(root, package, version, &integrity);
    if final_path.exists() {
        return Err(format!(
            "prepared package generation exists without matching metadata: {}",
            final_path.display()
        ));
    }
    let parent = final_path
        .parent()
        .ok_or_else(|| "invalid package cache path".to_owned())?;
    package_store::ensure_owned_dir(root, parent)?;
    let staging = parent.join(format!(
        ".staging-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&staging)
        .map_err(|error| format!("cannot create {}: {error}", staging.display()))?;
    let staging = StagingPath(staging);
    package_store::initialize_generation(&staging.0, &raw)?;
    for (key, file) in &metadata.files {
        let mut segments = package.split('/').map(str::to_owned).collect::<Vec<_>>();
        segments.push(version.to_owned());
        segments.extend(key.split('/').map(str::to_owned));
        let refs = segments.iter().map(String::as_str).collect::<Vec<_>>();
        let destination = staging.0.join("files").join(&file.relative);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
        let fetched = registry_source
            .fetch_to_file(&refs, file.size, &package_deno_dir(root), &destination)
            .map_err(|error| {
                error_context(format!("package file {package}@{version}/{key}"), error)
            })?;
        if fetched.size != file.size {
            return Err(format!("package file {key:?} size mismatch"));
        }
        if fetched.checksum != file.checksum {
            return Err(format!("package file {key:?} checksum mismatch"));
        }
    }
    package_store::verify_inventory(&staging.0, &metadata)?;
    let staged_path = staging.0.clone();
    Ok((staged_path, final_path, metadata, integrity, Some(staging)))
}

fn package_deno_dir(root: &Path) -> PathBuf {
    root.join("target/lykn/plugins/deno-cache")
}

struct GraphPreparation<'a> {
    root: &'a Path,
    files_root: &'a Path,
    metadata: &'a RegistryMetadata,
    entrypoints: &'a BTreeSet<String>,
    prior_lock: Option<Option<Value>>,
    frozen: bool,
    offline: bool,
    alias: &'a str,
}

fn prepare_graph(request: GraphPreparation<'_>) -> Result<Option<Value>, String> {
    let GraphPreparation {
        root,
        files_root,
        metadata,
        entrypoints,
        prior_lock,
        frozen,
        offline,
        alias,
    } = request;
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let imports = package_store::published_imports(files_root, metadata)?;
    let descriptor = package_store::read_descriptor(files_root)?;
    let runtime_root = root.join("target/lykn/plugins/runtime-inputs");
    package_store::ensure_owned_dir(root, &runtime_root)?;
    let alias_hash = package_store::sha_integrity(alias.as_bytes())
        .trim_start_matches("sha256-")
        .to_owned();
    let work = runtime_root.join(format!(
        "{}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed),
        &alias_hash[..12]
    ));
    fs::create_dir(&work).map_err(|error| format!("cannot create {}: {error}", work.display()))?;
    let result = (|| {
        let import_map = work.join("imports.json");
        fs::write(
            &import_map,
            serde_json::to_vec(&serde_json::json!({"imports": imports}))
                .map_err(|error| error.to_string())?,
        )
        .map_err(|error| format!("cannot write {}: {error}", import_map.display()))?;
        let lock_path = work.join("deno.lock");
        if let Some(Some(lock)) = &prior_lock {
            fs::write(
                &lock_path,
                serde_json::to_vec_pretty(lock).map_err(|error| error.to_string())?,
            )
            .map_err(|error| format!("cannot write {}: {error}", lock_path.display()))?;
        }
        let mut args = vec![
            "install".to_owned(),
            "--entrypoint".to_owned(),
            "--no-config".to_owned(),
            "--no-prompt".to_owned(),
            "--node-modules-dir=none".to_owned(),
            format!("--lock={}", lock_path.display()),
            format!("--import-map={}", import_map.display()),
        ];
        if frozen || offline {
            args.push("--frozen-lockfile".to_owned());
            if offline {
                args.push("--cached-only".to_owned());
            }
        } else {
            args.push("--frozen=false".to_owned());
        }
        for entrypoint in entrypoints {
            let target = descriptor
                .entrypoints
                .get(entrypoint)
                .ok_or_else(|| format!("descriptor lost selected entrypoint {entrypoint:?}"))?;
            let relative = target
                .strip_prefix("./")
                .ok_or_else(|| format!("unsafe selected export target {target:?}"))?;
            let path = files_root.join(relative);
            if !metadata.files.contains_key(relative) {
                return Err(format!(
                    "selected export target {relative:?} is absent from the verified manifest"
                ));
            }
            args.push(path.to_string_lossy().into_owned());
        }
        let deno_dir = root.join("target/lykn/plugins/deno-cache");
        fs::create_dir_all(&deno_dir)
            .map_err(|error| format!("cannot create {}: {error}", deno_dir.display()))?;
        let output = registry::run_deno(
            &args,
            &deno_dir,
            if offline {
                Duration::from_secs(30)
            } else {
                Duration::from_secs(300)
            },
        )
        .map_err(|error| {
            error_context(
                format!("dependency {alias:?} graph preparation"),
                registry::error_message(error),
            )
        })?;
        if !output.status.success() {
            let detail = String::from_utf8_lossy(&output.stderr);
            let truncated = if output.stderr_truncated {
                " [diagnostic truncated]"
            } else {
                ""
            };
            return Err(format!(
                "dependency {alias:?} entrypoint graph preparation failed ({}): {detail}{truncated}",
                output.status
            ));
        }
        let produced = match fs::read(&lock_path) {
            Ok(bytes) => {
                let lock: Value = serde_json::from_slice(&bytes)
                    .map_err(|error| format!("Deno produced an invalid lock: {error}"))?;
                if !lock.is_object() {
                    return Err("Deno produced a non-object lock".to_owned());
                }
                Some(lock)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(format!("cannot read Deno lock: {error}")),
        };
        if (frozen || offline) && produced != prior_lock.flatten() {
            return Err("frozen entrypoint preflight changed or failed to reproduce the committed Deno lock".to_owned());
        }
        Ok(produced)
    })();
    let _ = fs::remove_dir_all(&work);
    result
}

fn launch_prepared(
    plugin: &PluginCommand,
    provider: &PackageProvider,
    consumer_root: &Path,
    lykn_executable: &str,
    context: String,
    tail: &[OsString],
) -> Result<ExitStatus, PluginError> {
    let mut invocation = prepare_package_invocation(
        plugin,
        provider,
        consumer_root,
        lykn_executable,
        context,
        tail,
    )?;
    let mut child = invocation
        .command
        .spawn()
        .map_err(|source| PluginError::Spawn {
            command: plugin.name.0.clone(),
            source,
        })?;
    let _cleanup = invocation.cleanup;
    child.wait().map_err(|source| PluginError::Wait {
        command: plugin.name.0.clone(),
        source,
    })
}

struct PreparedPackageInvocation {
    command: Command,
    cleanup: RuntimeCleanup,
}

fn prepare_package_invocation(
    plugin: &PluginCommand,
    provider: &PackageProvider,
    consumer_root: &Path,
    lykn_executable: &str,
    context: String,
    tail: &[OsString],
) -> Result<PreparedPackageInvocation, PluginError> {
    let root = consumer_root
        .canonicalize()
        .map_err(|error| PluginError::Configuration {
            command: plugin.name.0.clone(),
            path: consumer_root.to_path_buf(),
            message: format!("cannot resolve consumer root: {error}"),
        })?;
    let config_path = root.join("project.json");
    let source = fs::read(&config_path).map_err(|error| PluginError::Configuration {
        command: plugin.name.0.clone(),
        path: config_path.clone(),
        message: format!("cannot read consumer project: {error}"),
    })?;
    let project: Value =
        serde_json::from_slice(&source).map_err(|error| PluginError::Configuration {
            command: plugin.name.0.clone(),
            path: config_path.clone(),
            message: format!("cannot parse consumer project: {error}"),
        })?;
    let specifier = project
        .get("imports")
        .and_then(|value| value.get(&provider.dependency))
        .and_then(Value::as_str);
    if specifier != Some(provider.specifier.as_str()) {
        return Err(package_configuration(
            plugin,
            &config_path,
            "consumer dependency pin changed; run `lykn plugin prepare`",
        ));
    }
    let (lock, _) = package_store::load_lock(&root).map_err(|message| {
        package_configuration(plugin, root.join(package_store::TOOL_LOCK), message)
    })?;
    let record = lock.packages.get(&provider.dependency).ok_or_else(|| {
        package_configuration(
            plugin,
            root.join(package_store::TOOL_LOCK),
            "package command is not prepared; run `lykn plugin prepare`",
        )
    })?;
    if record.specifier != provider.specifier
        || record
            .entrypoints
            .binary_search(&provider.entrypoint)
            .is_err()
    {
        return Err(package_configuration(
            plugin,
            root.join(package_store::TOOL_LOCK),
            "package pin or entrypoint is not prepared; run `lykn plugin prepare`",
        ));
    }
    let generation = package_store::cache_path(
        &root,
        &provider.package,
        &provider.version,
        &record.integrity,
    );
    let generation_parent = generation.parent().ok_or_else(|| {
        package_configuration(
            plugin,
            &generation,
            "prepared package cache path is invalid",
        )
    })?;
    package_store::ensure_owned_dir(&root, generation_parent)
        .map_err(|message| package_configuration(plugin, generation_parent, message))?;
    match fs::symlink_metadata(&generation) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
            return Err(package_configuration(
                plugin,
                &generation,
                "prepared package generation is corrupt or unsafe; run lykn plugin prepare",
            ));
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(package_configuration(
                plugin,
                &generation,
                "prepared package is missing; run lykn plugin prepare",
            ));
        }
        Err(error) => {
            return Err(package_configuration(
                plugin,
                &generation,
                format!("cannot inspect prepared package generation: {error}"),
            ));
        }
    }
    let raw = package_store::read_regular_file(&generation.join(package_store::METADATA_FILE))
        .map_err(|message| {
            package_configuration(
                plugin,
                &generation,
                format!("prepared package generation is corrupt or unsafe: {message}"),
            )
        })?;
    if package_store::metadata_integrity(&raw) != record.integrity {
        return Err(package_configuration(
            plugin,
            &generation,
            "prepared package metadata integrity is corrupt; run `lykn plugin prepare`",
        ));
    }
    let metadata = package_store::parse_metadata(&raw)
        .map_err(|message| package_configuration(plugin, &generation, message))?;
    package_store::verify_inventory(&generation, &metadata).map_err(|message| {
        package_configuration(
            plugin,
            &generation,
            format!("{message}; run `lykn plugin prepare`"),
        )
    })?;
    package_store::validate_descriptor(
        &generation.join("files"),
        &provider.package,
        &provider.version,
        &provider.entrypoint,
        &metadata.exports,
    )
    .map_err(|message| {
        package_configuration(
            plugin,
            &generation,
            format!("{message}; run `lykn plugin prepare`"),
        )
    })?;

    let lock_inputs = root.join("target/lykn/plugins/runtime-inputs");
    package_store::ensure_owned_dir(&root, &lock_inputs)
        .map_err(|message| package_configuration(plugin, &lock_inputs, message))?;
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let runtime = lock_inputs.join(format!(
        "run-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&runtime)
        .map_err(|error| package_configuration(plugin, &runtime, error.to_string()))?;
    let cleanup = RuntimeCleanup(runtime.clone());
    let runtime_lock_path = runtime.join("runtime-deno.lock");
    let preflight_lock_path = runtime.join("preflight-deno.lock");
    let mut args = vec![
        "install".to_owned(),
        "--entrypoint".to_owned(),
        "--no-config".to_owned(),
        "--no-prompt".to_owned(),
        "--node-modules-dir=none".to_owned(),
        "--frozen-lockfile".to_owned(),
        "--cached-only".to_owned(),
    ];
    let mut run_args = vec![
        "run".to_owned(),
        "--no-config".to_owned(),
        "--no-prompt".to_owned(),
        "--node-modules-dir=none".to_owned(),
        "--frozen-lockfile".to_owned(),
        "--cached-only".to_owned(),
    ];
    if let Some(lock_value) = &record.deno_lock {
        let bytes = serde_json::to_vec_pretty(lock_value).map_err(|error| {
            package_configuration(plugin, &runtime_lock_path, error.to_string())
        })?;
        fs::write(&runtime_lock_path, &bytes).map_err(|error| {
            package_configuration(plugin, &runtime_lock_path, error.to_string())
        })?;
        fs::write(&preflight_lock_path, bytes).map_err(|error| {
            package_configuration(plugin, &preflight_lock_path, error.to_string())
        })?;
    }
    args.push(format!("--lock={}", preflight_lock_path.display()));
    run_args.push(format!("--lock={}", runtime_lock_path.display()));
    let import_map = runtime.join("imports.json");
    let imports = package_store::published_imports(&generation.join("files"), &metadata)
        .map_err(|message| package_configuration(plugin, &generation, message))?;
    fs::write(
        &import_map,
        serde_json::to_vec(&serde_json::json!({"imports": imports})).unwrap_or_default(),
    )
    .map_err(|error| package_configuration(plugin, &import_map, error.to_string()))?;
    args.push(format!("--import-map={}", import_map.display()));
    run_args.push(format!("--import-map={}", import_map.display()));
    let descriptor = package_store::read_descriptor(&generation.join("files"))
        .map_err(|message| package_configuration(plugin, &generation, message))?;
    let target = descriptor
        .entrypoints
        .get(&provider.entrypoint)
        .ok_or_else(|| package_configuration(plugin, &generation, "selected export is missing"))?;
    let relative = target.strip_prefix("./").ok_or_else(|| {
        package_configuration(plugin, &generation, "selected export path is invalid")
    })?;
    let entrypoint = generation.join("files").join(relative);
    if !metadata.files.contains_key(relative) {
        return Err(package_configuration(
            plugin,
            &entrypoint,
            "selected export is absent from the manifest",
        ));
    }
    args.push(entrypoint.to_string_lossy().into_owned());
    let deno_dir = root.join("target/lykn/plugins/deno-cache");
    package_store::ensure_owned_dir(&root, &deno_dir)
        .map_err(|message| package_configuration(plugin, &deno_dir, message))?;
    let output = registry::run_deno(&args, &deno_dir, Duration::from_secs(30)).map_err(
        |error| match error {
            registry::RegistryError::Infrastructure(message) => {
                PluginError::PackageInfrastructure {
                    command: plugin.name.0.clone(),
                    message,
                }
            }
            registry::RegistryError::Operation(message) => package_configuration(
                plugin,
                &entrypoint,
                format!("cannot preflight package command: {message}"),
            ),
        },
    )?;
    if !output.status.success() {
        return Err(package_configuration(
            plugin,
            &entrypoint,
            format!(
                "prepared entrypoint graph is unavailable: {}; run `lykn plugin prepare`",
                String::from_utf8_lossy(&output.stderr)
            ),
        ));
    }
    run_args.extend(
        provider
            .runtime_args
            .iter()
            .map(|arg| arg.to_string_lossy().into_owned()),
    );
    run_args.push(entrypoint.to_string_lossy().into_owned());
    let mut command = package_invocation_command(&run_args, tail, &root);
    command
        .env("DENO_DIR", deno_dir)
        .env("DENO_NO_PACKAGE_JSON", "1")
        .env("LYKN", lykn_executable)
        .env("LYKN_PLUGIN_CONTEXT", context);
    Ok(PreparedPackageInvocation { command, cleanup })
}

fn package_invocation_command(
    run_args: &[String],
    tail: &[OsString],
    consumer_root: &Path,
) -> Command {
    let mut command = Command::new("deno");
    command.args(run_args).args(tail).current_dir(consumer_root);
    command
}

struct RuntimeCleanup(PathBuf);

impl Drop for RuntimeCleanup {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn package_configuration(
    plugin: &PluginCommand,
    path: impl Into<PathBuf>,
    message: impl Into<String>,
) -> PluginError {
    PluginError::Configuration {
        command: plugin.name.0.clone(),
        path: path.into(),
        message: message.into(),
    }
}

fn error_context(context: String, message: String) -> String {
    if registry::is_infrastructure_message(&message) {
        format!(
            "[host-tool] {context}: {}",
            registry::strip_error_kind(&message)
        )
    } else {
        format!("{context}: {message}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[cfg(unix)]
    struct RestorePermissions {
        path: PathBuf,
        original: fs::Permissions,
    }

    #[cfg(unix)]
    impl Drop for RestorePermissions {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.path, self.original.clone());
        }
    }

    #[cfg(unix)]
    #[test]
    fn invocation_command_preserves_non_utf8_tail_as_native_argument() {
        use std::os::unix::ffi::{OsStrExt, OsStringExt};

        let root = Path::new("/consumer/root");
        let tail = OsString::from_vec(b"word-\xff".to_vec());
        let command =
            package_invocation_command(&["run".to_owned(), "entry.js".to_owned()], &[tail], root);
        let args = command.get_args().collect::<Vec<_>>();
        assert_eq!(args.last().unwrap().as_bytes(), b"word-\xff");
        assert_eq!(command.get_current_dir(), Some(root));
    }

    #[test]
    fn exact_pin_parser_rejects_ranges_subpaths_and_non_jsr_roots() {
        assert_eq!(
            parse_pin("jsr:@scope/tool@1.2.3"),
            Some(("@scope/tool".into(), "1.2.3".into()))
        );
        for value in [
            "npm:@scope/tool@1.2.3",
            "jsr:@scope/tool@^1.2.3",
            "jsr:@scope/tool@1.2.3/cli",
            "jsr:@scope/tool@1.2.3@latest",
            "jsr:tool@1.2.3",
            "jsr:@scope/tool@01.2.3",
        ] {
            assert_eq!(parse_pin(value), None, "accepted {value}");
        }
    }

    #[test]
    fn registry_dependency_selection_is_exact_and_never_retargets_imports() {
        use indexmap::IndexMap;
        let specifier = "jsr:@lykn/plugin-fixture@0.1.0";
        let imports = IndexMap::from([
            (
                "fixture".to_owned(),
                OrderedJson::String(specifier.to_owned()),
            ),
            (
                "unrelated".to_owned(),
                OrderedJson::String("jsr:@scope/other@1.0.0".to_owned()),
            ),
        ]);
        assert_eq!(
            select_dependency(Some(&imports), specifier, "@lykn/plugin-fixture", None).unwrap(),
            "fixture"
        );
        assert_eq!(
            select_dependency(
                Some(&imports),
                specifier,
                "@lykn/plugin-fixture",
                Some("fixture")
            )
            .unwrap(),
            "fixture"
        );
        assert!(
            select_dependency(
                Some(&imports),
                specifier,
                "@lykn/plugin-fixture",
                Some("unrelated")
            )
            .unwrap_err()
            .contains("already selects another value")
        );
        assert_eq!(
            select_dependency(
                Some(&imports),
                specifier,
                "@lykn/plugin-fixture",
                Some("new-key")
            )
            .unwrap(),
            "new-key"
        );

        let ambiguous = IndexMap::from([
            ("z".to_owned(), OrderedJson::String(specifier.to_owned())),
            ("a".to_owned(), OrderedJson::String(specifier.to_owned())),
        ]);
        let error = select_dependency(Some(&ambiguous), specifier, "@lykn/plugin-fixture", None)
            .unwrap_err();
        assert!(error.contains("a, z"), "{error}");
        assert_eq!(
            select_dependency(None, specifier, "@lykn/plugin-fixture", None).unwrap(),
            "@lykn/plugin-fixture"
        );
        let occupied = IndexMap::from([(
            "@lykn/plugin-fixture".to_owned(),
            OrderedJson::String("jsr:@scope/other@1.0.0".to_owned()),
        )]);
        assert!(
            select_dependency(Some(&occupied), specifier, "@lykn/plugin-fixture", None)
                .unwrap_err()
                .contains("canonical package import key")
        );
    }

    #[test]
    fn static_descriptor_admission_requires_declared_manifest_members() {
        let descriptor = package_store::Descriptor {
            version: 1,
            package: "@scope/tool".to_owned(),
            package_version: "1.2.3".to_owned(),
            entrypoints: BTreeMap::from([("./cli".to_owned(), "./cli.js".to_owned())]),
            assets: vec!["assets/data.txt".to_owned()],
            commands: None,
        };
        let exports = BTreeMap::from([("./cli".to_owned(), "./cli.js".to_owned())]);
        let files = BTreeMap::from([
            (
                "cli.js".to_owned(),
                package_store::MetadataFile {
                    relative: PathBuf::from("cli.js"),
                    size: 1,
                    checksum: "sha256-00".to_owned(),
                },
            ),
            (
                "assets/data.txt".to_owned(),
                package_store::MetadataFile {
                    relative: PathBuf::from("assets/data.txt"),
                    size: 1,
                    checksum: "sha256-00".to_owned(),
                },
            ),
        ]);
        let admitted = package_store::validate_descriptor_members(
            &descriptor,
            "@scope/tool",
            "1.2.3",
            &exports,
            Some(&files),
        )
        .unwrap();
        assert_eq!(admitted, [PathBuf::from("assets/data.txt")]);

        let missing = BTreeMap::from([("cli.js".to_owned(), files["cli.js"].clone())]);
        assert!(
            package_store::validate_descriptor_members(
                &descriptor,
                "@scope/tool",
                "1.2.3",
                &exports,
                Some(&missing),
            )
            .unwrap_err()
            .contains("absent from the verified manifest")
        );

        let v2: package_store::Descriptor = serde_json::from_str(
            r#"{"version":2,"package":"@scope/tool","packageVersion":"1.2.3","entrypoints":{"./cli":"./cli.js"},"assets":[],"commands":[{"name":"tool","entrypoint":"./cli","summary":"Run the tool"}]}"#,
        )
        .unwrap();
        assert!(
            package_store::validate_descriptor_members(
                &v2,
                "@scope/tool",
                "1.2.3",
                &exports,
                Some(&files),
            )
            .is_ok()
        );
        let invalid_v1: package_store::Descriptor = serde_json::from_str(
            r#"{"version":1,"package":"@scope/tool","packageVersion":"1.2.3","entrypoints":{"./cli":"./cli.js"},"assets":[],"commands":[]}"#,
        )
        .unwrap();
        assert!(
            package_store::validate_descriptor_members(
                &invalid_v1,
                "@scope/tool",
                "1.2.3",
                &exports,
                Some(&files),
            )
            .unwrap_err()
            .contains("version 1 plugin metadata must omit commands")
        );
    }

    #[test]
    fn registry_descriptor_version_presence_matrix_is_strict() {
        let exports = BTreeMap::from([("./cli".to_owned(), "./cli.js".to_owned())]);
        let valid = [
            r#"{"version":1,"package":"@scope/tool","packageVersion":"1.2.3","entrypoints":{"./cli":"./cli.js"},"assets":[]}"#,
            r#"{"version":2,"package":"@scope/tool","packageVersion":"1.2.3","entrypoints":{"./cli":"./cli.js"},"assets":[]}"#,
            r#"{"version":2,"package":"@scope/tool","packageVersion":"1.2.3","entrypoints":{"./cli":"./cli.js"},"assets":[],"commands":[]}"#,
            r#"{"version":2,"package":"@scope/tool","packageVersion":"1.2.3","entrypoints":{"./cli":"./cli.js"},"assets":[],"commands":[{"name":"tool","entrypoint":"./cli"}]}"#,
        ];
        for source in valid {
            let descriptor: package_store::Descriptor = serde_json::from_str(source).unwrap();
            assert!(
                package_store::validate_descriptor_members(
                    &descriptor,
                    "@scope/tool",
                    "1.2.3",
                    &exports,
                    None,
                )
                .is_ok(),
                "{source}"
            );
        }
        for source in [
            r#"{"version":1,"package":"@scope/tool","packageVersion":"1.2.3","entrypoints":{"./cli":"./cli.js"},"assets":[],"commands":null}"#,
            r#"{"version":2,"package":"@scope/tool","packageVersion":"1.2.3","entrypoints":{"./cli":"./cli.js"},"assets":[],"commands":null}"#,
            r#"{"version":2,"package":"@scope/tool","packageVersion":"1.2.3","entrypoints":{"./cli":"./cli.js"},"assets":[],"future":true}"#,
            r#"{"version":2,"version":2,"package":"@scope/tool","packageVersion":"1.2.3","entrypoints":{"./cli":"./cli.js"},"assets":[]}"#,
        ] {
            assert!(serde_json::from_str::<package_store::Descriptor>(source).is_err());
        }
        for host in [
            "example.org:+80",
            "example.org:-1",
            "example.org:",
            "example.org:port",
            "example.org:80:90",
            "example.org:65536",
        ] {
            let source = serde_json::json!({
                "version": 2,
                "package": "@scope/tool",
                "packageVersion": "1.2.3",
                "entrypoints": {"./cli": "./cli.js"},
                "assets": [],
                "commands": [{
                    "name": "tool",
                    "entrypoint": "./cli",
                    "capabilities": [{"kind": "net", "host": host}]
                }]
            });
            let descriptor: package_store::Descriptor = serde_json::from_value(source).unwrap();
            assert!(
                package_store::validate_descriptor_members(
                    &descriptor,
                    "@scope/tool",
                    "1.2.3",
                    &exports,
                    None,
                )
                .is_err(),
                "{host:?}"
            );
        }
        for host in ["example.org:0", "example.org:65535"] {
            let source = serde_json::json!({
                "version": 2,
                "package": "@scope/tool",
                "packageVersion": "1.2.3",
                "entrypoints": {"./cli": "./cli.js"},
                "assets": [],
                "commands": [{
                    "name": "tool",
                    "entrypoint": "./cli",
                    "capabilities": [{"kind": "net", "host": host}]
                }]
            });
            let descriptor: package_store::Descriptor = serde_json::from_value(source).unwrap();
            assert!(
                package_store::validate_descriptor_members(
                    &descriptor,
                    "@scope/tool",
                    "1.2.3",
                    &exports,
                    None,
                )
                .is_ok(),
                "{host:?}"
            );
        }
        let legacy_commands: package_store::Descriptor = serde_json::from_str(
            r#"{"version":1,"package":"@scope/tool","packageVersion":"1.2.3","entrypoints":{"./cli":"./cli.js"},"assets":[],"commands":[]}"#,
        )
        .unwrap();
        assert!(
            package_store::validate_descriptor_members(
                &legacy_commands,
                "@scope/tool",
                "1.2.3",
                &exports,
                None,
            )
            .is_err()
        );
    }

    #[test]
    fn registry_runtime_preview_uses_the_shared_whole_argument_renderer() {
        let arguments = vec![
            "--allow-read=data/with spaces/$()".to_owned(),
            "--allow-write=output/quote'`λ".to_owned(),
        ];
        assert_eq!(
            super::super::onboarding::format_shell_arguments(&arguments),
            r#"'--allow-read=data/with spaces/$()' '--allow-write=output/quote'"'"'`λ'"#
        );
    }

    #[test]
    fn registry_v2_selection_requires_consent_and_uses_declared_summary() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let specifier = "jsr:@scope/registry-greeter@1.2.3";
        fs::write(root.join("project.json"), b"{\"name\":\"consumer\"}\n").unwrap();
        let cli = crate::compile::compile_source(
            r#"(console:log "registry greeting")"#,
            Some(Path::new("cli.lykn")),
            false,
            false,
        )
        .unwrap()
        .into_bytes();
        let descriptor = br#"{"version":2,"package":"@scope/registry-greeter","packageVersion":"1.2.3","entrypoints":{"./cli":"./cli.js"},"assets":[],"commands":[{"name":"registry-greeter","entrypoint":"./cli","summary":"Greet from registry","capabilities":[{"kind":"env","name":"REGISTRY_TOKEN"}]}]}"#.to_vec();
        let files = BTreeMap::from([
            ("cli.js".to_owned(), cli),
            (package_store::DESCRIPTOR_FILE.to_owned(), descriptor),
        ]);
        let manifest = files
            .iter()
            .map(|(path, bytes)| {
                (
                    format!("/{path}"),
                    serde_json::json!({
                        "size": bytes.len(),
                        "checksum": package_store::sha_integrity(bytes),
                    }),
                )
            })
            .collect::<serde_json::Map<_, _>>();
        let mut responses = BTreeMap::from([(
            "@scope/registry-greeter/1.2.3_meta.json".to_owned(),
            serde_json::to_vec(&serde_json::json!({
                "exports": {"./cli":"./cli.js"},
                "manifest": manifest,
            }))
            .unwrap(),
        )]);
        for (path, bytes) in files {
            responses.insert(format!("@scope/registry-greeter/1.2.3/{path}"), bytes);
        }
        let registry = FixtureRegistry {
            responses,
            requests: Mutex::new(Vec::new()),
            mutate_after_request: None,
        };
        let discovery = super::super::discover(root, &BTreeSet::new());
        let original = fs::read(root.join("project.json")).unwrap();
        let missing = add_registry_with(
            &discovery,
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: None,
                command_selector: None,
                name_selector: Some("registry-alias"),
                dependency_selector: None,
                dry_run: true,
                explicit_runtime_args: &["--allow-env=REGISTRY_TOKEN".to_owned()],
                grants: &[],
                offline: false,
            },
            &registry,
        )
        .unwrap_err();
        assert!(
            missing.contains("missing explicit declaration consent"),
            "{missing}"
        );
        assert_eq!(fs::read(root.join("project.json")).unwrap(), original);
        assert!(!root.join("target").exists());
        assert!(!root.join(package_store::TOOL_LOCK).exists());

        add_registry_with(
            &super::super::discover(root, &BTreeSet::new()),
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: None,
                command_selector: Some("registry-greeter"),
                name_selector: Some("registry-alias"),
                dependency_selector: None,
                dry_run: false,
                explicit_runtime_args: &[],
                grants: &["env=REGISTRY_TOKEN".to_owned()],
                offline: false,
            },
            &registry,
        )
        .unwrap();
        let project: Value =
            serde_json::from_slice(&fs::read(root.join("project.json")).unwrap()).unwrap();
        let command = &project["lykn"]["plugins"]["commands"][0];
        assert_eq!(command["name"], "registry-alias");
        assert_eq!(command["summary"], "Greet from registry");
        assert_eq!(command["provider"]["entrypoint"], "./cli");
        assert!(
            command["provider"]["runtimeArgs"]
                .as_array()
                .unwrap()
                .iter()
                .any(|argument| argument == "--allow-env=REGISTRY_TOKEN")
        );
    }

    #[cfg(unix)]
    #[test]
    fn registry_v2_root_symlink_capabilities_are_rejected_before_preview_or_activation() {
        use std::os::unix::fs::symlink;

        let specifier = "jsr:@scope/root-scope-tool@1.2.3";
        let mut failures = Vec::new();
        for kind in ["read", "write"] {
            for dry_run in [true, false] {
                let temp = tempfile::tempdir().unwrap();
                let root = temp.path();
                fs::write(root.join("project.json"), b"{\"name\":\"consumer\"}\n").unwrap();
                symlink("/", root.join("root-link")).unwrap();
                let original = fs::read(root.join("project.json")).unwrap();
                let registry = registry_v2_read_write_fixture(kind, "root-link");
                let grant = format!("{kind}=root-link");
                let result = add_registry_with(
                    &super::super::discover(root, &BTreeSet::new()),
                    &BTreeSet::new(),
                    RegistryAddRequest {
                        specifier,
                        entrypoint_selector: None,
                        command_selector: Some("root-scope-tool"),
                        name_selector: None,
                        dependency_selector: None,
                        dry_run,
                        explicit_runtime_args: &[],
                        grants: &[grant],
                        offline: false,
                    },
                    &registry,
                );
                let label = format!("{kind} dry_run={dry_run}");
                match result {
                    Err(error) if error.contains("filesystem root") => {}
                    other => {
                        failures.push(format!("{label}: expected root refusal, got {other:?}"))
                    }
                }
                if fs::read(root.join("project.json")).ok().as_deref() != Some(original.as_slice())
                {
                    failures.push(format!("{label}: project.json changed"));
                }
                if root.join(package_store::TOOL_LOCK).exists() {
                    failures.push(format!("{label}: tool lock was created"));
                }
                if root.join("target").exists() {
                    failures.push(format!("{label}: target/cache was created"));
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[cfg(unix)]
    #[test]
    fn registry_v2_scoped_paths_remain_admitted_for_preview_and_activation() {
        use std::os::unix::fs::symlink;

        let specifier = "jsr:@scope/root-scope-tool@1.2.3";
        let mut failures = Vec::new();
        for kind in ["read", "write"] {
            for (path, use_symlink) in [("config", false), (".", false), ("linked-config", true)] {
                for dry_run in [true, false] {
                    let temp = tempfile::tempdir().unwrap();
                    let root = temp.path();
                    fs::write(root.join("project.json"), b"{\"name\":\"consumer\"}\n").unwrap();
                    fs::create_dir(root.join("config")).unwrap();
                    if use_symlink {
                        symlink("config", root.join("linked-config")).unwrap();
                    }
                    let original = fs::read(root.join("project.json")).unwrap();
                    let registry = registry_v2_read_write_fixture(kind, path);
                    let grant = format!("{kind}={path}");
                    let label = format!("{kind} path={path:?} dry_run={dry_run}");
                    let result = add_registry_with(
                        &super::super::discover(root, &BTreeSet::new()),
                        &BTreeSet::new(),
                        RegistryAddRequest {
                            specifier,
                            entrypoint_selector: None,
                            command_selector: Some("root-scope-tool"),
                            name_selector: None,
                            dependency_selector: None,
                            dry_run,
                            explicit_runtime_args: &[],
                            grants: &[grant],
                            offline: false,
                        },
                        &registry,
                    );
                    if result.is_err() {
                        failures.push(format!("{label}: expected success, got {result:?}"));
                    }
                    let manifest = fs::read(root.join("project.json")).ok();
                    if dry_run && manifest.as_deref() != Some(original.as_slice()) {
                        failures.push(format!("{label}: preview changed project.json"));
                    }
                    if !dry_run && manifest.as_deref() == Some(original.as_slice()) {
                        failures.push(format!("{label}: activation did not update project.json"));
                    }
                    if dry_run && root.join(package_store::TOOL_LOCK).exists() {
                        failures.push(format!("{label}: preview created tool lock"));
                    }
                    if !dry_run && !root.join(package_store::TOOL_LOCK).exists() {
                        failures.push(format!("{label}: activation did not create tool lock"));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn readonly_cache_probe_does_not_create_missing_components() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let path = root.join("target/lykn/plugins/packages/missing");
        assert!(!package_store::existing_owned_path(root, &path).unwrap());
        assert!(!root.join("target").exists());
    }

    #[test]
    fn offline_add_refuses_missing_selected_generation_without_fetch_or_activation() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let specifier = "jsr:@scope/registry-tool@1.2.3";
        let project = br#"{"imports":{"@scope/registry-tool":"jsr:@scope/registry-tool@1.2.3"}}"#;
        fs::write(root.join("project.json"), project).unwrap();
        let lock = package_store::ToolLock {
            version: 1,
            packages: BTreeMap::from([(
                "@scope/registry-tool".to_owned(),
                PackageRecord {
                    specifier: specifier.to_owned(),
                    integrity:
                        "sha256-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
                            .to_owned(),
                    entrypoints: vec!["./cli".to_owned()],
                    deno_lock: Some(serde_json::json!({"version":"5"})),
                },
            )]),
        };
        package_store::write_lock_atomic(root, &lock).unwrap();
        let lock_bytes = fs::read(root.join(package_store::TOOL_LOCK)).unwrap();
        let discovery = super::super::discover(root, &BTreeSet::new());
        let registry = FixtureRegistry {
            responses: BTreeMap::new(),
            requests: Mutex::new(Vec::new()),
            mutate_after_request: None,
        };
        let error = add_registry_with(
            &discovery,
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: None,
                command_selector: None,
                name_selector: Some("fixture-tool"),
                dependency_selector: None,
                dry_run: false,
                explicit_runtime_args: &[],
                grants: &[],
                offline: true,
            },
            &registry,
        )
        .unwrap_err();
        assert!(
            error.contains("offline add requires the selected package generation"),
            "{error}"
        );
        assert_eq!(registry.requests.lock().unwrap().len(), 0);
        assert_eq!(fs::read(root.join("project.json")).unwrap(), project);
        assert_eq!(
            fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
            lock_bytes
        );
        assert!(!root.join("target").exists());
    }

    #[test]
    fn registry_add_commits_import_lock_then_manifest_with_selected_file_grant() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let specifier = "jsr:@scope/registry-tool@1.2.3";
        fs::write(root.join("project.json"), b"{\"name\":\"consumer\"}\n").unwrap();
        let cli = crate::compile::compile_source(
            r#"(console:log "first export")"#,
            Some(Path::new("cli.lykn")),
            false,
            false,
        )
        .unwrap()
        .into_bytes();
        let check = crate::compile::compile_source(
            r#"(console:log "second export")"#,
            Some(Path::new("check.lykn")),
            false,
            false,
        )
        .unwrap()
        .into_bytes();
        let asset = b"greeting asset".to_vec();
        let descriptor = br#"{"version":1,"package":"@scope/registry-tool","packageVersion":"1.2.3","entrypoints":{"./check":"./check.js","./cli":"./cli.js"},"assets":["assets/greeting.txt"]}"#.to_vec();
        let files = BTreeMap::from([
            ("cli.js".to_owned(), cli),
            ("check.js".to_owned(), check),
            ("assets/greeting.txt".to_owned(), asset),
            (package_store::DESCRIPTOR_FILE.to_owned(), descriptor),
        ]);
        let manifest = files
            .iter()
            .map(|(path, bytes)| {
                (
                    format!("/{path}"),
                    serde_json::json!({
                        "size": bytes.len(),
                        "checksum": package_store::sha_integrity(bytes),
                    }),
                )
            })
            .collect::<serde_json::Map<_, _>>();
        let raw_metadata = serde_json::to_vec(&serde_json::json!({
            "exports": {"./check":"./check.js", "./cli":"./cli.js"},
            "manifest": manifest,
        }))
        .unwrap();
        let mut responses = BTreeMap::from([(
            "@scope/registry-tool/1.2.3_meta.json".to_owned(),
            raw_metadata,
        )]);
        for (path, bytes) in files {
            responses.insert(format!("@scope/registry-tool/1.2.3/{path}"), bytes);
        }
        let registry = FixtureRegistry {
            responses,
            requests: Mutex::new(Vec::new()),
            mutate_after_request: None,
        };
        let discovery = super::super::discover(root, &BTreeSet::new());
        let original_project = fs::read(root.join("project.json")).unwrap();
        add_registry_with(
            &discovery,
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: Some("./cli"),
                command_selector: None,
                name_selector: Some("fixture-tool"),
                dependency_selector: None,
                dry_run: true,
                explicit_runtime_args: &[],
                grants: &[],
                offline: false,
            },
            &registry,
        )
        .unwrap();
        assert_eq!(
            fs::read(root.join("project.json")).unwrap(),
            original_project
        );
        assert!(!root.join("target").exists());
        assert!(!root.join(package_store::TOOL_LOCK).exists());
        assert_eq!(
            registry.requests.lock().unwrap().as_slice(),
            [
                "@scope/registry-tool/1.2.3_meta.json",
                "@scope/registry-tool/1.2.3/lykn-plugin.json"
            ]
        );
        add_registry_with(
            &discovery,
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: Some("./cli"),
                command_selector: None,
                name_selector: Some("fixture-tool"),
                dependency_selector: None,
                dry_run: false,
                explicit_runtime_args: &[],
                grants: &[],
                offline: false,
            },
            &registry,
        )
        .unwrap();

        let project: Value =
            serde_json::from_slice(&fs::read(root.join("project.json")).unwrap()).unwrap();
        assert_eq!(project["imports"]["@scope/registry-tool"], specifier);
        let command = &project["lykn"]["plugins"]["commands"][0];
        assert_eq!(command["name"], "fixture-tool");
        assert_eq!(command["summary"], "Run fixture-tool plugin");
        assert_eq!(command["provider"]["kind"], "package");
        assert_eq!(command["provider"]["dependency"], "@scope/registry-tool");
        assert!(
            command["provider"]["runtimeArgs"]
                .as_array()
                .unwrap()
                .iter()
                .any(
                    |argument| argument.as_str().unwrap().starts_with("--allow-read=")
                        && argument.as_str().unwrap().contains("assets/greeting.txt")
                )
        );
        let lock: package_store::ToolLock =
            serde_json::from_slice(&fs::read(root.join(package_store::TOOL_LOCK)).unwrap())
                .unwrap();
        let record = lock.packages.get("@scope/registry-tool").unwrap();
        assert_eq!(record.entrypoints, ["./cli"]);
        let generation =
            package_store::cache_path(root, "@scope/registry-tool", "1.2.3", &record.integrity);
        assert!(generation.join("files/cli.js").is_file());
        assert!(generation.join("files/check.js").is_file());
        assert!(generation.join("files/assets/greeting.txt").is_file());
        let expected_asset_grant = format!(
            "--allow-read={}",
            generation
                .join("files/assets/greeting.txt")
                .strip_prefix(root)
                .unwrap()
                .display()
        );
        assert!(
            command["provider"]["runtimeArgs"]
                .as_array()
                .unwrap()
                .iter()
                .any(|argument| argument.as_str() == Some(expected_asset_grant.as_str()))
        );
        assert!(!expected_asset_grant.contains(&root.to_string_lossy().to_string()));
        assert!(!root.join("target/lykn/plugins/prepare.guard").exists());

        add_registry_with(
            &super::super::discover(root, &BTreeSet::new()),
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: Some("./check"),
                command_selector: None,
                name_selector: Some("fixture-second"),
                dependency_selector: Some("@scope/registry-tool"),
                dry_run: false,
                explicit_runtime_args: &[],
                grants: &[],
                offline: false,
            },
            &registry,
        )
        .unwrap();
        let lock: package_store::ToolLock =
            serde_json::from_slice(&fs::read(root.join(package_store::TOOL_LOCK)).unwrap())
                .unwrap();
        let record = lock.packages.get("@scope/registry-tool").unwrap();
        assert_eq!(record.entrypoints, ["./check", "./cli"]);
        assert!(record.deno_lock.is_none(), "fixture graph should be empty");

        let manifest_after_add = fs::read(root.join("project.json")).unwrap();
        let lock_after_add = fs::read(root.join(package_store::TOOL_LOCK)).unwrap();
        let request_count = registry.requests.lock().unwrap().len();
        let discovery = super::super::discover(root, &BTreeSet::new());
        add_registry_with(
            &discovery,
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: Some("./cli"),
                command_selector: None,
                name_selector: Some("fixture-tool"),
                dependency_selector: Some("@scope/registry-tool"),
                dry_run: true,
                explicit_runtime_args: &[],
                grants: &[],
                offline: true,
            },
            &registry,
        )
        .unwrap();
        assert_eq!(
            fs::read(root.join("project.json")).unwrap(),
            manifest_after_add
        );
        assert_eq!(
            fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
            lock_after_add
        );
        assert_eq!(registry.requests.lock().unwrap().len(), request_count);

        let mut lock_without_entrypoint = lock.clone();
        lock_without_entrypoint
            .packages
            .get_mut("@scope/registry-tool")
            .unwrap()
            .entrypoints
            .clear();
        package_store::write_lock_atomic(root, &lock_without_entrypoint).unwrap();
        let invalid_entrypoint_bytes = fs::read(root.join(package_store::TOOL_LOCK)).unwrap();
        for dry_run in [true, false] {
            let error = add_registry_with(
                &discovery,
                &BTreeSet::new(),
                RegistryAddRequest {
                    specifier,
                    entrypoint_selector: Some("./cli"),
                    command_selector: None,
                    name_selector: Some("missing-entrypoint"),
                    dependency_selector: Some("@scope/registry-tool"),
                    dry_run,
                    explicit_runtime_args: &[],
                    grants: &[],
                    offline: true,
                },
                &registry,
            )
            .unwrap_err();
            assert!(error.contains("offline add requires entrypoint"), "{error}");
            assert_eq!(
                fs::read(root.join("project.json")).unwrap(),
                manifest_after_add
            );
            assert_eq!(
                fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
                invalid_entrypoint_bytes
            );
            assert_eq!(registry.requests.lock().unwrap().len(), request_count);
        }
        fs::write(root.join(package_store::TOOL_LOCK), &lock_after_add).unwrap();

        add_registry_with(
            &discovery,
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: Some("./cli"),
                command_selector: None,
                name_selector: Some("fixture-tool"),
                dependency_selector: None,
                dry_run: false,
                explicit_runtime_args: &[],
                grants: &[],
                offline: true,
            },
            &registry,
        )
        .unwrap();
        assert_eq!(
            fs::read(root.join("project.json")).unwrap(),
            manifest_after_add
        );
        assert_eq!(
            fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
            lock_after_add
        );
        assert_eq!(registry.requests.lock().unwrap().len(), request_count);

        add_registry_with(
            &discovery,
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: Some("./cli"),
                command_selector: None,
                name_selector: Some("fixture-again"),
                dependency_selector: Some("@scope/registry-tool"),
                dry_run: false,
                explicit_runtime_args: &[],
                grants: &[],
                offline: true,
            },
            &registry,
        )
        .unwrap();
        assert_eq!(
            fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
            lock_after_add
        );
        assert_eq!(registry.requests.lock().unwrap().len(), request_count);
        let project: Value =
            serde_json::from_slice(&fs::read(root.join("project.json")).unwrap()).unwrap();
        assert_eq!(
            project["lykn"]["plugins"]["commands"]
                .as_array()
                .unwrap()
                .len(),
            3
        );
        let discovery = super::super::discover(root, &BTreeSet::new());
        let executable = std::env::current_exe()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        for (name, expected) in [
            ("fixture-tool", "first export"),
            ("fixture-second", "second export"),
        ] {
            let plugin = discovery.get(name).unwrap();
            let super::super::Provider::Package(provider) = &plugin.provider else {
                panic!("expected generated package provider")
            };
            let mut invocation = prepare_package_invocation(
                plugin,
                provider,
                root,
                &executable,
                "{}".to_owned(),
                &[],
            )
            .unwrap();
            let output = invocation.command.output().unwrap();
            assert!(output.status.success());
            assert!(
                String::from_utf8_lossy(&output.stdout).contains(expected),
                "command {name} did not invoke its retained export: {}",
                String::from_utf8_lossy(&output.stdout)
            );
        }
    }

    #[test]
    fn registry_add_and_prepare_do_not_execute_before_same_no_tail_invocation() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let specifier = "jsr:@scope/marker-tool@1.2.3";
        fs::write(root.join("project.json"), b"{\"name\":\"consumer\"}\n").unwrap();
        let project_before = fs::read(root.join("project.json")).unwrap();
        let marker = root.join("provider-evaluated");
        let source = format!(
            "(Deno:writeTextFileSync {:?} \"executed\") (console:log \"no-tail provider sentinel\")",
            marker.to_string_lossy()
        );
        let cli =
            crate::compile::compile_source(&source, Some(Path::new("cli.lykn")), false, false)
                .unwrap()
                .into_bytes();
        let descriptor = br#"{"version":1,"package":"@scope/marker-tool","packageVersion":"1.2.3","entrypoints":{"./cli":"./cli.js"},"assets":[]}"#.to_vec();
        let files = BTreeMap::from([
            ("cli.js".to_owned(), cli),
            (package_store::DESCRIPTOR_FILE.to_owned(), descriptor),
        ]);
        let manifest = files
            .iter()
            .map(|(path, bytes)| {
                (
                    format!("/{path}"),
                    serde_json::json!({
                        "size": bytes.len(),
                        "checksum": package_store::sha_integrity(bytes),
                    }),
                )
            })
            .collect::<serde_json::Map<_, _>>();
        let raw_metadata = serde_json::to_vec(&serde_json::json!({
            "exports": {"./cli":"./cli.js"},
            "manifest": manifest,
        }))
        .unwrap();
        let mut responses = BTreeMap::from([(
            "@scope/marker-tool/1.2.3_meta.json".to_owned(),
            raw_metadata,
        )]);
        for (path, bytes) in files {
            responses.insert(format!("@scope/marker-tool/1.2.3/{path}"), bytes);
        }
        let registry = FixtureRegistry {
            responses,
            requests: Mutex::new(Vec::new()),
            mutate_after_request: None,
        };
        // This permission is explicit and belongs only to this test fixture's
        // positive execution control; generated defaults remain covered below.
        let explicit_runtime_args = [format!("--allow-write={}", marker.display())];
        let discovery = super::super::discover(root, &BTreeSet::new());
        add_registry_with(
            &discovery,
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: Some("./cli"),
                command_selector: None,
                name_selector: Some("marker-tool"),
                dependency_selector: None,
                dry_run: true,
                explicit_runtime_args: &explicit_runtime_args,
                grants: &[],
                offline: false,
            },
            &registry,
        )
        .unwrap();
        assert!(!marker.exists(), "dry-run evaluated provider code");
        assert_eq!(fs::read(root.join("project.json")).unwrap(), project_before);
        assert!(!root.join("target").exists());
        assert!(!root.join(package_store::TOOL_LOCK).exists());

        add_registry_with(
            &super::super::discover(root, &BTreeSet::new()),
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: Some("./cli"),
                command_selector: None,
                name_selector: Some("marker-tool"),
                dependency_selector: None,
                dry_run: false,
                explicit_runtime_args: &explicit_runtime_args,
                grants: &[],
                offline: false,
            },
            &registry,
        )
        .unwrap();
        assert!(!marker.exists(), "actual add evaluated provider code");
        let project_after_add = fs::read(root.join("project.json")).unwrap();
        let lock_after_add = fs::read(root.join(package_store::TOOL_LOCK)).unwrap();
        let project: Value = serde_json::from_slice(&project_after_add).unwrap();
        let command = &project["lykn"]["plugins"]["commands"][0];
        assert_eq!(command["name"], "marker-tool");
        assert!(
            command["provider"]["runtimeArgs"]
                .as_array()
                .unwrap()
                .iter()
                .any(|argument| argument.as_str() == Some(explicit_runtime_args[0].as_str()))
        );
        let lock: package_store::ToolLock = serde_json::from_slice(&lock_after_add).unwrap();
        assert_eq!(
            lock.packages.get("@scope/marker-tool").unwrap().entrypoints,
            ["./cli"]
        );

        let discovery = super::super::discover(root, &BTreeSet::new());
        prepare_selected_with(
            root,
            &discovery,
            choose(&discovery, &["marker-tool"]),
            false,
            false,
            &registry,
        )
        .unwrap();
        assert!(!marker.exists(), "normal prepare evaluated provider code");
        assert_eq!(
            fs::read(root.join("project.json")).unwrap(),
            project_after_add
        );
        assert_eq!(
            fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
            lock_after_add
        );

        let discovery = super::super::discover(root, &BTreeSet::new());
        prepare_selected_with(
            root,
            &discovery,
            choose(&discovery, &["marker-tool"]),
            true,
            true,
            &registry,
        )
        .unwrap();
        assert!(
            !marker.exists(),
            "frozen offline prepare evaluated provider code"
        );
        assert_eq!(
            fs::read(root.join("project.json")).unwrap(),
            project_after_add
        );
        assert_eq!(
            fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
            lock_after_add
        );

        let output = invoke_package_command(root, "marker-tool");
        assert!(output.status.success());
        assert_eq!(fs::read(&marker).unwrap(), b"executed");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "no-tail provider sentinel"
        );
    }

    #[test]
    fn generated_package_runtime_denies_ungranted_resources_and_accepts_scoped_grants() {
        use std::process::Output;

        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let specifier = "jsr:@scope/probe-tool@1.2.3";
        let read_path = root.join("private-read.txt");
        let write_path = root.join("scoped-write.txt");
        fs::write(&read_path, "private-package-value").unwrap();
        fs::write(root.join("project.json"), b"{\"name\":\"consumer\"}\n").unwrap();
        let source = format!(
            r#"(bind action (get Deno:args 0))
(if (= action "env")
  (console:log (Deno:env:get "ARC06_SECRET"))
  (if (= action "read")
    (console:log (Deno:readTextFileSync "{}"))
    (if (= action "write")
      (Deno:writeTextFileSync "{}" "bounded-write")
      (if (= action "net")
        (block
          (bind listener (Deno:listen (obj :hostname "127.0.0.1" :port 0)))
          (listener:close))
        (Deno:exit 2)))))"#,
            read_path.display(),
            write_path.display()
        );
        let cli =
            crate::compile::compile_source(&source, Some(Path::new("cli.lykn")), false, false)
                .unwrap()
                .into_bytes();
        let descriptor = br#"{"version":1,"package":"@scope/probe-tool","packageVersion":"1.2.3","entrypoints":{"./cli":"./cli.js"},"assets":[]}"#.to_vec();
        let files = BTreeMap::from([
            ("cli.js".to_owned(), cli),
            (package_store::DESCRIPTOR_FILE.to_owned(), descriptor),
        ]);
        let manifest = files
            .iter()
            .map(|(path, bytes)| {
                (
                    format!("/{path}"),
                    serde_json::json!({
                        "size": bytes.len(),
                        "checksum": package_store::sha_integrity(bytes),
                    }),
                )
            })
            .collect::<serde_json::Map<_, _>>();
        let raw_metadata = serde_json::to_vec(&serde_json::json!({
            "exports": {"./cli":"./cli.js"},
            "manifest": manifest,
        }))
        .unwrap();
        let mut responses =
            BTreeMap::from([("@scope/probe-tool/1.2.3_meta.json".to_owned(), raw_metadata)]);
        for (path, bytes) in files {
            responses.insert(format!("@scope/probe-tool/1.2.3/{path}"), bytes);
        }
        let registry = FixtureRegistry {
            responses,
            requests: Mutex::new(Vec::new()),
            mutate_after_request: None,
        };
        let discovery = super::super::discover(root, &BTreeSet::new());
        add_registry_with(
            &discovery,
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: None,
                command_selector: None,
                name_selector: None,
                dependency_selector: None,
                dry_run: false,
                explicit_runtime_args: &[],
                grants: &[],
                offline: false,
            },
            &registry,
        )
        .unwrap();
        let discovery = super::super::discover(root, &BTreeSet::new());
        let lykn_executable = std::env::current_exe()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let run = |name: &str, action: &str, scoped: bool| -> Output {
            let plugin = discovery.get(name).unwrap();
            let super::super::Provider::Package(provider) = &plugin.provider else {
                panic!("expected generated package provider")
            };
            let mut invocation = prepare_package_invocation(
                plugin,
                provider,
                root,
                &lykn_executable,
                "{}".to_owned(),
                &[OsString::from(action)],
            )
            .unwrap();
            if scoped {
                invocation.command.env("ARC06_SECRET", "bounded-env-value");
            }
            invocation.command.output().unwrap()
        };

        for (action, diagnostic) in [
            ("env", "Requires env access"),
            ("read", "Requires read access"),
            ("write", "Requires write access"),
            ("net", "Requires net access"),
        ] {
            let denied = run("probe-tool", action, false);
            assert!(!denied.status.success(), "{action} unexpectedly passed");
            assert!(
                String::from_utf8_lossy(&denied.stderr).contains(diagnostic),
                "{}",
                String::from_utf8_lossy(&denied.stderr)
            );
            assert!(denied.stdout.is_empty(), "denied {action} produced output");
        }
        assert!(!write_path.exists());

        let scoped_args = vec![
            format!("--allow-read={}", read_path.display()),
            format!("--allow-write={}", write_path.display()),
            "--allow-env=ARC06_SECRET".to_owned(),
            "--allow-net=127.0.0.1".to_owned(),
        ];
        add_registry_with(
            &discovery,
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: None,
                command_selector: None,
                name_selector: Some("scoped-tool"),
                dependency_selector: None,
                dry_run: false,
                explicit_runtime_args: &scoped_args,
                grants: &[],
                offline: false,
            },
            &registry,
        )
        .unwrap();
        let discovery = super::super::discover(root, &BTreeSet::new());
        for (action, expected) in [
            ("env", "bounded-env-value"),
            ("read", "private-package-value"),
            ("write", ""),
            ("net", ""),
        ] {
            let plugin = discovery.get("scoped-tool").unwrap();
            let super::super::Provider::Package(provider) = &plugin.provider else {
                panic!("expected generated scoped package provider")
            };
            let mut invocation = prepare_package_invocation(
                plugin,
                provider,
                root,
                &lykn_executable,
                "{}".to_owned(),
                &[OsString::from(action)],
            )
            .unwrap();
            invocation.command.env("ARC06_SECRET", "bounded-env-value");
            let output = invocation.command.output().unwrap();
            assert!(
                output.status.success(),
                "scoped {action} failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(String::from_utf8_lossy(&output.stdout).contains(expected));
        }
        assert_eq!(fs::read_to_string(write_path).unwrap(), "bounded-write");
    }

    #[test]
    fn manifest_activation_failures_keep_inactive_or_committed_state_truthful() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let specifier = "jsr:@scope/transaction-tool@1.2.3";
        fs::write(root.join("project.json"), b"{\"name\":\"consumer\"}\n").unwrap();
        let cli = crate::compile::compile_source(
            r#"(console:log "healthy package command")"#,
            Some(Path::new("cli.lykn")),
            false,
            false,
        )
        .unwrap()
        .into_bytes();
        let descriptor = br#"{"version":1,"package":"@scope/transaction-tool","packageVersion":"1.2.3","entrypoints":{"./cli":"./cli.js"},"assets":[]}"#.to_vec();
        let files = BTreeMap::from([
            ("cli.js".to_owned(), cli),
            (package_store::DESCRIPTOR_FILE.to_owned(), descriptor),
        ]);
        let manifest = files
            .iter()
            .map(|(path, bytes)| {
                (
                    format!("/{path}"),
                    serde_json::json!({
                        "size": bytes.len(),
                        "checksum": package_store::sha_integrity(bytes),
                    }),
                )
            })
            .collect::<serde_json::Map<_, _>>();
        let raw_metadata = serde_json::to_vec(&serde_json::json!({
            "exports": {"./cli":"./cli.js"},
            "manifest": manifest,
        }))
        .unwrap();
        let mut responses = BTreeMap::from([(
            "@scope/transaction-tool/1.2.3_meta.json".to_owned(),
            raw_metadata,
        )]);
        for (path, bytes) in files {
            responses.insert(format!("@scope/transaction-tool/1.2.3/{path}"), bytes);
        }
        let registry = FixtureRegistry {
            responses,
            requests: Mutex::new(Vec::new()),
            mutate_after_request: None,
        };
        let discovery = super::super::discover(root, &BTreeSet::new());
        add_registry_with(
            &discovery,
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: None,
                command_selector: None,
                name_selector: Some("healthy-tool"),
                dependency_selector: None,
                dry_run: false,
                explicit_runtime_args: &[],
                grants: &[],
                offline: false,
            },
            &registry,
        )
        .unwrap();
        let project_before_failure = fs::read(root.join("project.json")).unwrap();
        let lock_before_failure = fs::read(root.join(package_store::TOOL_LOCK)).unwrap();
        let discovery = super::super::discover(root, &BTreeSet::new());
        let before_rename = root.join(".injected-before-rename.tmp");
        let result = add_registry_with_activation(
            &discovery,
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: None,
                command_selector: None,
                name_selector: Some("second-tool"),
                dependency_selector: Some("second-alias"),
                dry_run: false,
                explicit_runtime_args: &[],
                grants: &[],
                offline: false,
            },
            &registry,
            package_store::write_lock_atomic,
            |snapshot, proposed| {
                onboarding::commit_manifest_at_typed(
                    snapshot,
                    proposed,
                    &before_rename,
                    || Ok(()),
                    || {
                        Err(std::io::Error::other(
                            "injected pre-rename activation failure",
                        ))
                    },
                    |directory| directory.sync_all(),
                )
            },
        );
        let error = result.unwrap_err();
        assert!(
            error.contains("prepared package state is committed but inactive"),
            "{error}"
        );
        assert!(
            error.contains("injected pre-rename activation failure"),
            "{error}"
        );
        assert!(!before_rename.exists());
        assert_eq!(
            fs::read(root.join("project.json")).unwrap(),
            project_before_failure
        );
        let prepared_lock = fs::read(root.join(package_store::TOOL_LOCK)).unwrap();
        assert_ne!(prepared_lock, lock_before_failure);
        let parsed_lock: package_store::ToolLock = serde_json::from_slice(&prepared_lock).unwrap();
        assert!(parsed_lock.packages.contains_key("second-alias"));

        let lykn_executable = std::env::current_exe()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let healthy_discovery = super::super::discover(root, &BTreeSet::new());
        let healthy_plugin = healthy_discovery.get("healthy-tool").unwrap();
        let super::super::Provider::Package(healthy_provider) = &healthy_plugin.provider else {
            panic!("expected package provider")
        };
        let mut healthy = prepare_package_invocation(
            healthy_plugin,
            healthy_provider,
            root,
            &lykn_executable,
            "{}".to_owned(),
            &[],
        )
        .unwrap();
        let healthy_output = healthy.command.output().unwrap();
        assert!(healthy_output.status.success());
        assert!(
            String::from_utf8_lossy(&healthy_output.stdout).contains("healthy package command")
        );

        let retry_discovery = super::super::discover(root, &BTreeSet::new());
        add_registry_with(
            &retry_discovery,
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: None,
                command_selector: None,
                name_selector: Some("second-tool"),
                dependency_selector: Some("second-alias"),
                dry_run: false,
                explicit_runtime_args: &[],
                grants: &[],
                offline: false,
            },
            &registry,
        )
        .unwrap();
        let project_after_retry = fs::read(root.join("project.json")).unwrap();
        let lock_after_retry = fs::read(root.join(package_store::TOOL_LOCK)).unwrap();

        let committed_sync = root.join(".injected-after-rename.tmp");
        let committed = add_registry_with_activation(
            &super::super::discover(root, &BTreeSet::new()),
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: None,
                command_selector: None,
                name_selector: Some("third-tool"),
                dependency_selector: Some("third-alias"),
                dry_run: false,
                explicit_runtime_args: &[],
                grants: &[],
                offline: false,
            },
            &registry,
            package_store::write_lock_atomic,
            |snapshot, proposed| {
                onboarding::commit_manifest_at_typed(
                    snapshot,
                    proposed,
                    &committed_sync,
                    || Ok(()),
                    || Ok(()),
                    |_| {
                        Err(std::io::Error::other(
                            "injected post-rename directory sync failure",
                        ))
                    },
                )
            },
        )
        .unwrap_err();
        assert!(committed.contains("COMMITTED"), "{committed}");
        assert!(
            committed.contains("injected post-rename directory sync failure"),
            "{committed}"
        );
        assert_ne!(
            fs::read(root.join("project.json")).unwrap(),
            project_after_retry
        );
        assert_ne!(
            fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
            lock_after_retry
        );
        assert!(!committed_sync.exists());
        let active_discovery = super::super::discover(root, &BTreeSet::new());
        let active_plugin = active_discovery.get("third-tool").unwrap();
        let super::super::Provider::Package(active_provider) = &active_plugin.provider else {
            panic!("expected committed package provider")
        };
        let mut active = prepare_package_invocation(
            active_plugin,
            active_provider,
            root,
            &lykn_executable,
            "{}".to_owned(),
            &[],
        )
        .unwrap();
        let active_output = active.command.output().unwrap();
        assert!(active_output.status.success());
        assert!(String::from_utf8_lossy(&active_output.stdout).contains("healthy package command"));
    }

    #[test]
    fn package_registration_uses_only_root_imports_and_rejects_frozen_false() {
        let imports = serde_json::json!({"@alias/tool": "jsr:@scope/tool@1.2.3"});
        let provider =
            serde_json::from_value::<serde_json::Map<String, Value>>(serde_json::json!({
                "kind": "package",
                "dependency": "@alias/tool",
                "entrypoint": "./cli",
                "runtimeArgs": ["--frozen=true", "--cached-only"]
            }))
            .unwrap();
        let parsed = parse_provider(&provider, Some(&imports)).unwrap();
        assert_eq!(parsed.package, "@scope/tool");
        assert_eq!(parsed.specifier, "jsr:@scope/tool@1.2.3");
        assert!(parsed.runtime_args.is_empty());
        assert_eq!(
            parsed.source_runtime_args,
            [
                OsString::from("--cached-only"),
                OsString::from("--frozen=true")
            ]
        );

        let repeated_prefix =
            serde_json::from_value::<serde_json::Map<String, Value>>(serde_json::json!({
                "kind": "package",
                "dependency": "@alias/tool",
                "entrypoint": "././cli"
            }))
            .unwrap();
        assert!(
            parse_provider(&repeated_prefix, Some(&imports))
                .unwrap_err()
                .contains("public export key")
        );

        let weak = serde_json::from_value::<serde_json::Map<String, Value>>(serde_json::json!({
            "kind": "package",
            "dependency": "@alias/tool",
            "entrypoint": "./cli",
            "runtimeArgs": ["--frozen=false"]
        }))
        .unwrap();
        assert!(
            parse_provider(&weak, Some(&imports))
                .unwrap_err()
                .contains("frozen package resolution")
        );
        assert!(
            parse_provider(&provider, None)
                .unwrap_err()
                .contains("root project.json imports")
        );
    }

    #[test]
    fn mapless_compiled_package_graph_prepares_without_ambient_imports() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let files_root = root.join("published/files");
        fs::create_dir_all(&files_root).unwrap();
        let compiled = crate::compile::compile_source(
            r#"(console:log "mapless package")"#,
            Some(Path::new("cli.lykn")),
            false,
            false,
        )
        .unwrap();
        let descriptor = br#"{"version":1,"package":"@scope/mapless","packageVersion":"1.2.3","entrypoints":{".":"./cli.js"},"assets":[]}"#;
        fs::write(files_root.join("cli.js"), &compiled).unwrap();
        fs::write(files_root.join(package_store::DESCRIPTOR_FILE), descriptor).unwrap();
        let metadata = RegistryMetadata {
            exports: BTreeMap::from([(".".to_owned(), "./cli.js".to_owned())]),
            files: BTreeMap::from([
                (
                    "cli.js".to_owned(),
                    package_store::MetadataFile {
                        relative: PathBuf::from("cli.js"),
                        size: compiled.len() as u64,
                        checksum: package_store::sha_integrity(compiled.as_bytes()),
                    },
                ),
                (
                    package_store::DESCRIPTOR_FILE.to_owned(),
                    package_store::MetadataFile {
                        relative: PathBuf::from(package_store::DESCRIPTOR_FILE),
                        size: descriptor.len() as u64,
                        checksum: package_store::sha_integrity(descriptor),
                    },
                ),
            ]),
        };
        let lock = prepare_graph(GraphPreparation {
            root,
            files_root: &files_root,
            metadata: &metadata,
            entrypoints: &BTreeSet::from([".".to_owned()]),
            prior_lock: None,
            frozen: false,
            offline: false,
            alias: "mapless",
        })
        .unwrap();
        assert!(lock.is_none_or(|value| value.is_object()));
        assert!(!files_root.join("deno.json").exists());
    }

    struct FixtureRegistry {
        responses: BTreeMap<String, Vec<u8>>,
        requests: Mutex<Vec<String>>,
        mutate_after_request: Option<(usize, PathBuf, Vec<u8>)>,
    }

    impl RegistrySource for FixtureRegistry {
        fn fetch(
            &self,
            path: &[&str],
            _max_bytes: u64,
            _deno_dir: &Path,
        ) -> Result<Vec<u8>, String> {
            let key = path.join("/");
            let count = {
                let mut requests = self.requests.lock().unwrap();
                requests.push(key.clone());
                requests.len()
            };
            if let Some((after, path, bytes)) = &self.mutate_after_request
                && count == *after
            {
                fs::write(path, bytes)
                    .map_err(|error| format!("cannot mutate conflict fixture: {error}"))?;
            }
            self.responses
                .get(&key)
                .cloned()
                .ok_or_else(|| format!("fixture has no {key}"))
        }
    }

    fn registry_v2_read_write_fixture(kind: &str, path: &str) -> FixtureRegistry {
        let cli = crate::compile::compile_source(
            r#"(console:log "must not be invoked")"#,
            Some(Path::new("cli.lykn")),
            false,
            false,
        )
        .unwrap()
        .into_bytes();
        let descriptor = serde_json::to_vec(&serde_json::json!({
            "version": 2,
            "package": "@scope/root-scope-tool",
            "packageVersion": "1.2.3",
            "entrypoints": {"./cli": "./cli.js"},
            "assets": [],
            "commands": [{
                "name": "root-scope-tool",
                "entrypoint": "./cli",
                "capabilities": [{"kind": kind, "base": "consumer", "path": path}]
            }]
        }))
        .unwrap();
        let files = BTreeMap::from([
            ("cli.js".to_owned(), cli),
            (package_store::DESCRIPTOR_FILE.to_owned(), descriptor),
        ]);
        let manifest = files
            .iter()
            .map(|(path, bytes)| {
                (
                    format!("/{path}"),
                    serde_json::json!({
                        "size": bytes.len(),
                        "checksum": package_store::sha_integrity(bytes),
                    }),
                )
            })
            .collect::<serde_json::Map<_, _>>();
        let mut responses = BTreeMap::from([(
            "@scope/root-scope-tool/1.2.3_meta.json".to_owned(),
            serde_json::to_vec(&serde_json::json!({
                "exports": {"./cli": "./cli.js"},
                "manifest": manifest,
            }))
            .unwrap(),
        )]);
        for (path, bytes) in files {
            responses.insert(format!("@scope/root-scope-tool/1.2.3/{path}"), bytes);
        }
        FixtureRegistry {
            responses,
            requests: Mutex::new(Vec::new()),
            mutate_after_request: None,
        }
    }

    #[test]
    fn registry_lock_commit_failures_stop_before_manifest_and_retry() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let specifier = "jsr:@scope/lock-tool@1.2.3";
        fs::write(root.join("project.json"), b"{\"name\":\"consumer\"}\n").unwrap();
        let cli = crate::compile::compile_source(
            r#"(console:log "healthy lock command")"#,
            Some(Path::new("cli.lykn")),
            false,
            false,
        )
        .unwrap()
        .into_bytes();
        let descriptor = br#"{"version":1,"package":"@scope/lock-tool","packageVersion":"1.2.3","entrypoints":{"./cli":"./cli.js"},"assets":[]}"#.to_vec();
        let files = BTreeMap::from([
            ("cli.js".to_owned(), cli),
            (package_store::DESCRIPTOR_FILE.to_owned(), descriptor),
        ]);
        let manifest = files
            .iter()
            .map(|(path, bytes)| {
                (
                    format!("/{path}"),
                    serde_json::json!({
                        "size": bytes.len(),
                        "checksum": package_store::sha_integrity(bytes),
                    }),
                )
            })
            .collect::<serde_json::Map<_, _>>();
        let raw_metadata = serde_json::to_vec(&serde_json::json!({
            "exports": {"./cli":"./cli.js"},
            "manifest": manifest,
        }))
        .unwrap();
        let mut responses =
            BTreeMap::from([("@scope/lock-tool/1.2.3_meta.json".to_owned(), raw_metadata)]);
        for (path, bytes) in files {
            responses.insert(format!("@scope/lock-tool/1.2.3/{path}"), bytes);
        }
        let registry = FixtureRegistry {
            responses,
            requests: Mutex::new(Vec::new()),
            mutate_after_request: None,
        };
        add_registry_with(
            &super::super::discover(root, &BTreeSet::new()),
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: None,
                command_selector: None,
                name_selector: Some("healthy-tool"),
                dependency_selector: Some("healthy-alias"),
                dry_run: false,
                explicit_runtime_args: &[],
                grants: &[],
                offline: false,
            },
            &registry,
        )
        .unwrap();
        let project_before = fs::read(root.join("project.json")).unwrap();
        let lock_before = fs::read(root.join(package_store::TOOL_LOCK)).unwrap();
        let mut activation_attempted = false;
        let temporary_observed = Mutex::new(false);
        let before_error = add_registry_with_activation(
            &super::super::discover(root, &BTreeSet::new()),
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: None,
                command_selector: None,
                name_selector: Some("before-tool"),
                dependency_selector: Some("before-alias"),
                dry_run: false,
                explicit_runtime_args: &[],
                grants: &[],
                offline: false,
            },
            &registry,
            |root, lock| {
                package_store::write_lock_atomic_with_hooks(
                    root,
                    lock,
                    |temporary, lock_path| {
                        assert!(temporary.is_file());
                        assert_eq!(lock_path, root.join(package_store::TOOL_LOCK));
                        let written: package_store::ToolLock =
                            serde_json::from_slice(&fs::read(temporary)?)?;
                        assert!(written.packages.contains_key("before-alias"));
                        *temporary_observed.lock().unwrap() = true;
                        Err(std::io::Error::other("injected before-rename failure"))
                    },
                    |directory| directory.sync_all(),
                )
            },
            |snapshot, proposed| {
                activation_attempted = true;
                onboarding::commit_manifest_typed(snapshot, proposed)
            },
        )
        .unwrap_err();
        assert!(
            before_error.contains("old tool lock remains selected"),
            "{before_error}"
        );
        assert!(
            before_error.contains("new command remains inactive"),
            "{before_error}"
        );
        assert!(
            before_error.contains("injected before-rename failure"),
            "{before_error}"
        );
        assert!(*temporary_observed.lock().unwrap());
        assert!(!activation_attempted);
        assert_eq!(fs::read(root.join("project.json")).unwrap(), project_before);
        assert_eq!(
            fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
            lock_before
        );
        assert!(!root.join("target/lykn/plugins/prepare.guard").exists());
        let entries = fs::read_dir(root)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert!(entries.iter().all(|entry| {
            !entry
                .file_name()
                .to_string_lossy()
                .starts_with(".lykn.plugins.lock.")
        }));
        let initial_lock: package_store::ToolLock = serde_json::from_slice(&lock_before).unwrap();
        let initial_record = initial_lock.packages.get("healthy-alias").unwrap();
        assert!(
            package_store::cache_path(root, "@scope/lock-tool", "1.2.3", &initial_record.integrity)
                .is_dir()
        );
        let healthy = invoke_package_command(root, "healthy-tool");
        assert!(healthy.status.success());
        assert!(String::from_utf8_lossy(&healthy.stdout).contains("healthy lock command"));

        add_registry_with(
            &super::super::discover(root, &BTreeSet::new()),
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: None,
                command_selector: None,
                name_selector: Some("before-tool"),
                dependency_selector: Some("before-alias"),
                dry_run: false,
                explicit_runtime_args: &[],
                grants: &[],
                offline: false,
            },
            &registry,
        )
        .unwrap();
        assert!(
            super::super::discover(root, &BTreeSet::new())
                .get("before-tool")
                .is_some()
        );

        let project_before_postcommit = fs::read(root.join("project.json")).unwrap();
        let lock_before_postcommit = fs::read(root.join(package_store::TOOL_LOCK)).unwrap();
        let mut post_activation_attempted = false;
        let postcommit_error = add_registry_with_activation(
            &super::super::discover(root, &BTreeSet::new()),
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: None,
                command_selector: None,
                name_selector: Some("after-tool"),
                dependency_selector: Some("after-alias"),
                dry_run: false,
                explicit_runtime_args: &[],
                grants: &[],
                offline: false,
            },
            &registry,
            |root, lock| {
                package_store::write_lock_atomic_with_sync(root, lock, |_| {
                    Err(std::io::Error::other("injected post-rename sync failure"))
                })
            },
            |snapshot, proposed| {
                post_activation_attempted = true;
                onboarding::commit_manifest_typed(snapshot, proposed)
            },
        )
        .unwrap_err();
        assert!(postcommit_error.contains("COMMITTED"), "{postcommit_error}");
        assert!(
            postcommit_error.contains("manifest activation was not attempted"),
            "{postcommit_error}"
        );
        assert!(postcommit_error.contains("new command remains inactive"));
        assert!(!post_activation_attempted);
        assert_eq!(
            fs::read(root.join("project.json")).unwrap(),
            project_before_postcommit
        );
        let committed_lock_bytes = fs::read(root.join(package_store::TOOL_LOCK)).unwrap();
        assert_ne!(committed_lock_bytes, lock_before_postcommit);
        let committed_lock: package_store::ToolLock =
            serde_json::from_slice(&committed_lock_bytes).unwrap();
        assert!(committed_lock.packages.contains_key("after-alias"));
        assert!(
            super::super::discover(root, &BTreeSet::new())
                .get("after-tool")
                .is_none()
        );
        assert!(!root.join("target/lykn/plugins/prepare.guard").exists());
        let healthy = invoke_package_command(root, "healthy-tool");
        assert!(healthy.status.success());
        assert!(String::from_utf8_lossy(&healthy.stdout).contains("healthy lock command"));

        add_registry_with(
            &super::super::discover(root, &BTreeSet::new()),
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: None,
                command_selector: None,
                name_selector: Some("after-tool"),
                dependency_selector: Some("after-alias"),
                dry_run: false,
                explicit_runtime_args: &[],
                grants: &[],
                offline: false,
            },
            &registry,
        )
        .unwrap();
        assert!(
            super::super::discover(root, &BTreeSet::new())
                .get("after-tool")
                .is_some()
        );

        let mut lock = package_store::load_lock(root).unwrap().0;
        lock.packages.remove("healthy-alias");
        package_store::write_lock_atomic(root, &lock).unwrap();
        let active_project = fs::read(root.join("project.json")).unwrap();
        let active_lock_before = fs::read(root.join(package_store::TOOL_LOCK)).unwrap();
        let mut identical_activation_attempted = false;
        let identical_error = add_registry_with_activation(
            &super::super::discover(root, &BTreeSet::new()),
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: None,
                command_selector: None,
                name_selector: Some("healthy-tool"),
                dependency_selector: Some("healthy-alias"),
                dry_run: false,
                explicit_runtime_args: &[],
                grants: &[],
                offline: false,
            },
            &registry,
            |root, lock| {
                package_store::write_lock_atomic_with_sync(root, lock, |_| {
                    Err(std::io::Error::other("injected active-repeat sync failure"))
                })
            },
            |snapshot, proposed| {
                identical_activation_attempted = true;
                onboarding::commit_manifest_typed(snapshot, proposed)
            },
        )
        .unwrap_err();
        assert!(identical_error.contains("COMMITTED"), "{identical_error}");
        assert!(
            identical_error.contains("identical existing registration remains active"),
            "{identical_error}"
        );
        assert!(!identical_error.contains("new command remains inactive"));
        assert!(!identical_activation_attempted);
        assert_eq!(fs::read(root.join("project.json")).unwrap(), active_project);
        assert_ne!(
            fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
            active_lock_before
        );
        let healthy = invoke_package_command(root, "healthy-tool");
        assert!(healthy.status.success());
        assert!(String::from_utf8_lossy(&healthy.stdout).contains("healthy lock command"));
        let restored_lock_bytes = fs::read(root.join(package_store::TOOL_LOCK)).unwrap();
        add_registry_with(
            &super::super::discover(root, &BTreeSet::new()),
            &BTreeSet::new(),
            RegistryAddRequest {
                specifier,
                entrypoint_selector: None,
                command_selector: None,
                name_selector: Some("healthy-tool"),
                dependency_selector: Some("healthy-alias"),
                dry_run: false,
                explicit_runtime_args: &[],
                grants: &[],
                offline: false,
            },
            &registry,
        )
        .unwrap();
        assert_eq!(
            fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
            restored_lock_bytes
        );
        assert_eq!(fs::read(root.join("project.json")).unwrap(), active_project);
    }

    fn choose<'a>(
        discovery: &'a super::super::Discovery,
        names: &[&str],
    ) -> BTreeMap<String, (&'a PluginCommand, &'a PackageProvider)> {
        discovery
            .commands
            .iter()
            .filter_map(|(name, plugin)| {
                if !names.contains(&name.0.as_str()) {
                    return None;
                }
                let super::super::Provider::Package(provider) = &plugin.provider else {
                    panic!("expected package provider")
                };
                Some((name.0.clone(), (plugin, provider)))
            })
            .collect()
    }

    fn invoke_package_command(root: &Path, name: &str) -> std::process::Output {
        let discovery = super::super::discover(root, &BTreeSet::new());
        let plugin = discovery.get(name).unwrap();
        let super::super::Provider::Package(provider) = &plugin.provider else {
            panic!("expected package provider")
        };
        let executable = std::env::current_exe()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let mut invocation =
            prepare_package_invocation(plugin, provider, root, &executable, "{}".to_owned(), &[])
                .unwrap();
        invocation.command.output().unwrap()
    }

    #[test]
    fn explicit_prepare_commits_verified_generation_then_offline_reuses_it() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let source = r#"(import "local-helper" (local-render)) (console:log (local-render))"#;
        let compiled =
            crate::compile::compile_source(source, Some(Path::new("cli.lykn")), false, false)
                .unwrap();
        let compiled_root = crate::compile::compile_source(
            r#"(console:log "root package")"#,
            Some(Path::new("mod.lykn")),
            false,
            false,
        )
        .unwrap();
        let compiled_helper = crate::compile::compile_source(
            r#"(exports local-render) (func local-render :args () :returns :string :body "relative helper resolved")"#,
            Some(Path::new("helper.lykn")),
            false,
            false,
        )
        .unwrap();
        let deno_json =
            br#"{"exports":{".":"./mod.js","./cli":"./cli.js"},"imports":{"local-helper":"./helper.js"}}"#.to_vec();
        let descriptor = br#"{"version":1,"package":"@scope/tool","packageVersion":"1.2.3","entrypoints":{".":"./mod.js","./cli":"./cli.js"},"assets":[]}"#.to_vec();
        let files = BTreeMap::from([
            ("cli.js".to_owned(), compiled.into_bytes()),
            ("mod.js".to_owned(), compiled_root.into_bytes()),
            ("helper.js".to_owned(), compiled_helper.into_bytes()),
            ("deno.json".to_owned(), deno_json),
            (package_store::DESCRIPTOR_FILE.to_owned(), descriptor),
        ]);
        let mut manifest = serde_json::Map::new();
        for (path, bytes) in &files {
            manifest.insert(
                format!("/{path}"),
                serde_json::json!({
                    "size": bytes.len(),
                    "checksum": package_store::sha_integrity(bytes),
                }),
            );
        }
        let raw_metadata = serde_json::to_vec(&serde_json::json!({
            "exports": {".":"./mod.js", "./cli":"./cli.js"},
            "manifest": manifest,
        }))
        .unwrap();
        let mut responses =
            BTreeMap::from([("@scope/tool/1.2.3_meta.json".to_owned(), raw_metadata)]);
        let file_count = files.len();
        for (path, bytes) in files {
            responses.insert(format!("@scope/tool/1.2.3/{path}"), bytes);
        }
        let metadata_integrity = package_store::metadata_integrity(
            responses.get("@scope/tool/1.2.3_meta.json").unwrap(),
        );
        let registry = FixtureRegistry {
            responses,
            requests: Mutex::new(Vec::new()),
            mutate_after_request: None,
        };
        let project = serde_json::json!({
            "imports": {
                "tool-alias": "jsr:@scope/tool@1.2.3",
                "other-alias": "jsr:@scope/tool@1.2.3"
            },
            "lykn": {"plugins": {"version": 1, "commands": [
                {"name":"fixture-tool","summary":"Fixture package","provider":{"kind":"package","dependency":"tool-alias","entrypoint":"./cli","runtimeArgs":[]}},
                {"name":"fixture-root","summary":"Fixture root export","provider":{"kind":"package","dependency":"tool-alias","entrypoint":".","runtimeArgs":[]}},
                {"name":"other-tool","summary":"Same package under another alias","provider":{"kind":"package","dependency":"other-alias","entrypoint":"./cli","runtimeArgs":[]}}
            ]}}
        });
        let project_bytes = serde_json::to_vec(&project).unwrap();
        fs::write(root.join("project.json"), &project_bytes).unwrap();
        let discovery = super::super::discover(root, &BTreeSet::new());
        assert!(!discovery.has_diagnostics());

        let mut invalid_later_alias = project.clone();
        invalid_later_alias["lykn"]["plugins"]["commands"][0]["provider"]["entrypoint"] =
            serde_json::json!("./missing");
        fs::write(
            root.join("project.json"),
            serde_json::to_vec(&invalid_later_alias).unwrap(),
        )
        .unwrap();
        let invalid_discovery = super::super::discover(root, &BTreeSet::new());
        assert!(
            prepare_selected_with(
                root,
                &invalid_discovery,
                choose(&invalid_discovery, &["fixture-tool", "other-tool"]),
                false,
                false,
                &registry,
            )
            .unwrap_err()
            .contains("does not admit entrypoint")
        );
        let unpublished_generation =
            package_store::cache_path(root, "@scope/tool", "1.2.3", &metadata_integrity);
        assert!(!unpublished_generation.exists());
        assert!(
            fs::read_dir(unpublished_generation.parent().unwrap())
                .unwrap()
                .next()
                .is_none()
        );
        assert!(!root.join(package_store::TOOL_LOCK).exists());
        assert_eq!(registry.requests.lock().unwrap().len(), file_count + 1);

        fs::write(root.join("project.json"), &project_bytes).unwrap();
        let discovery = super::super::discover(root, &BTreeSet::new());
        prepare_selected_with(
            root,
            &discovery,
            choose(&discovery, &["fixture-tool", "other-tool"]),
            false,
            false,
            &registry,
        )
        .unwrap();
        let lock_bytes = fs::read(root.join(package_store::TOOL_LOCK)).unwrap();
        let lock: package_store::ToolLock = serde_json::from_slice(&lock_bytes).unwrap();
        let record = lock.packages.get("tool-alias").unwrap();
        assert_eq!(record.entrypoints, ["./cli"]);
        let integrity = record.integrity.clone();
        let generation = package_store::cache_path(root, "@scope/tool", "1.2.3", &integrity);
        assert!(generation.join("files/cli.js").is_file());
        assert!(generation.join("files/deno.json").is_file());
        let requests_after_prepare = registry.requests.lock().unwrap().len();
        assert_eq!(requests_after_prepare, 2 * (file_count + 1));
        assert_eq!(
            lock.packages.get("other-alias").unwrap().entrypoints,
            ["./cli"]
        );

        prepare_selected_with(
            root,
            &discovery,
            choose(&discovery, &["fixture-root", "other-tool"]),
            false,
            false,
            &registry,
        )
        .unwrap();
        let union_bytes = fs::read(root.join(package_store::TOOL_LOCK)).unwrap();
        let union_lock: package_store::ToolLock = serde_json::from_slice(&union_bytes).unwrap();
        assert_eq!(
            union_lock.packages.get("tool-alias").unwrap().entrypoints,
            [".", "./cli"]
        );
        assert_eq!(
            union_lock.packages.get("other-alias").unwrap().entrypoints,
            ["./cli"]
        );
        let metadata_path = generation.join(package_store::METADATA_FILE);
        let saved_metadata = fs::read(&metadata_path).unwrap();
        fs::remove_file(&metadata_path).unwrap();
        let requests_before_corrupt = registry.requests.lock().unwrap().len();
        let corrupt_generation = prepare_selected_with(
            root,
            &discovery,
            choose(&discovery, &["fixture-tool"]),
            true,
            false,
            &registry,
        );
        assert!(corrupt_generation.unwrap_err().contains("is corrupt"));
        assert_eq!(
            registry.requests.lock().unwrap().len(),
            requests_before_corrupt
        );
        fs::write(&metadata_path, saved_metadata).unwrap();
        let mut changed_project = project.clone();
        changed_project["lykn"]["plugins"]["commands"][1]["provider"]["entrypoint"] =
            serde_json::json!("./missing");
        fs::write(
            root.join("project.json"),
            serde_json::to_vec(&changed_project).unwrap(),
        )
        .unwrap();
        let changed_discovery = super::super::discover(root, &BTreeSet::new());
        let failed = prepare_selected_with(
            root,
            &changed_discovery,
            choose(&changed_discovery, &["fixture-tool", "fixture-root"]),
            false,
            false,
            &registry,
        );
        assert!(failed.unwrap_err().contains("does not admit entrypoint"));
        assert_eq!(
            fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
            union_bytes
        );
        fs::write(root.join("project.json"), &project_bytes).unwrap();
        let restored_discovery = super::super::discover(root, &BTreeSet::new());
        let previously_prepared = choose(&restored_discovery, &["fixture-tool"]);
        let (plugin, provider) = previously_prepared.get("fixture-tool").unwrap();
        let executable = std::env::current_exe().unwrap();
        let status = launch_prepared(
            plugin,
            provider,
            root,
            executable.to_str().unwrap(),
            "{}".to_owned(),
            &[],
        )
        .unwrap();
        assert!(status.success());
        assert_eq!(
            fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
            union_bytes
        );
        assert_eq!(
            registry.requests.lock().unwrap().len(),
            requests_after_prepare
        );

        prepare_selected_with(
            root,
            &discovery,
            choose(&discovery, &["fixture-tool"]),
            true,
            true,
            &registry,
        )
        .unwrap();
        assert_eq!(
            registry.requests.lock().unwrap().len(),
            requests_after_prepare
        );
        assert_eq!(
            fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
            union_bytes
        );

        fs::remove_dir_all(&generation).unwrap();
        prepare_selected_with(
            root,
            &discovery,
            choose(&discovery, &["fixture-tool"]),
            true,
            false,
            &registry,
        )
        .unwrap();
        assert!(generation.join("files/cli.js").is_file());
        assert_eq!(
            fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
            union_bytes
        );

        let mut added_alias = project.clone();
        added_alias["imports"]["new-alias"] = serde_json::json!("jsr:@scope/tool@1.2.3");
        added_alias["lykn"]["plugins"]["commands"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({
                "name": "new-tool",
                "summary": "New package alias",
                "provider": {
                    "kind": "package",
                    "dependency": "new-alias",
                    "entrypoint": "./cli",
                    "runtimeArgs": []
                }
            }));
        fs::write(
            root.join("project.json"),
            serde_json::to_vec(&added_alias).unwrap(),
        )
        .unwrap();
        let added_discovery = super::super::discover(root, &BTreeSet::new());
        let previous_bytes = fs::read(root.join(package_store::TOOL_LOCK)).unwrap();
        #[cfg(unix)]
        {
            let restore = RestorePermissions {
                path: root.to_path_buf(),
                original: fs::metadata(root).unwrap().permissions(),
            };
            use std::os::unix::fs::PermissionsExt;
            let original_mode = fs::metadata(root).unwrap().permissions().mode();
            fs::set_permissions(root, fs::Permissions::from_mode(0o300)).unwrap();
            let precommit_error = prepare_selected_with(
                root,
                &added_discovery,
                choose(&added_discovery, &["new-tool"]),
                false,
                false,
                &registry,
            )
            .unwrap_err();
            drop(restore);
            assert_eq!(
                fs::metadata(root).unwrap().permissions().mode(),
                original_mode
            );
            assert!(precommit_error.contains("before committing tool lock"));
            assert!(!precommit_error.contains("COMMITTED"));
            assert_eq!(
                fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
                previous_bytes
            );
        }
        let old_selection = choose(&added_discovery, &["fixture-tool"]);
        let (old_plugin, old_provider) = old_selection.get("fixture-tool").unwrap();
        let old_status = launch_prepared(
            old_plugin,
            old_provider,
            root,
            executable.to_str().unwrap(),
            "{}".to_owned(),
            &[],
        )
        .unwrap();
        assert!(old_status.success());
        assert_eq!(
            fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
            previous_bytes
        );

        let new_selection = choose(&added_discovery, &["new-tool"]);
        let postcommit_error = prepare_selected_with_lock_writer(
            root,
            &added_discovery,
            new_selection,
            false,
            false,
            &registry,
            |root, lock| {
                package_store::write_lock_atomic_with_sync(root, lock, |_parent| {
                    assert_ne!(
                        fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
                        previous_bytes
                    );
                    Err(std::io::Error::other("controlled directory sync failure"))
                })
            },
        )
        .unwrap_err();
        assert!(postcommit_error.contains("COMMITTED"));
        assert!(postcommit_error.contains(package_store::TOOL_LOCK));
        assert!(postcommit_error.contains("activated the new prepared state"));
        assert!(postcommit_error.contains("durability is unconfirmed"));
        assert!(postcommit_error.contains("controlled directory sync failure"));
        let committed_bytes = fs::read(root.join(package_store::TOOL_LOCK)).unwrap();
        assert_ne!(committed_bytes, previous_bytes);
        let committed: package_store::ToolLock = serde_json::from_slice(&committed_bytes).unwrap();
        assert!(committed.packages.contains_key("new-alias"));
        let new_selection = choose(&added_discovery, &["new-tool"]);
        let (new_plugin, new_provider) = new_selection.get("new-tool").unwrap();
        let new_status = launch_prepared(
            new_plugin,
            new_provider,
            root,
            executable.to_str().unwrap(),
            "{}".to_owned(),
            &[],
        )
        .unwrap();
        assert!(new_status.success());
        assert_eq!(
            fs::read(root.join(package_store::TOOL_LOCK)).unwrap(),
            committed_bytes
        );
    }

    #[test]
    fn concurrent_project_change_aborts_multi_alias_commit() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let compiled = crate::compile::compile_source(
            r#"(console:log "fixture")"#,
            Some(Path::new("cli.lykn")),
            false,
            false,
        )
        .unwrap()
        .into_bytes();
        let files = BTreeMap::from([
            ("cli.js".to_owned(), compiled),
            ("deno.json".to_owned(), br#"{"exports":{"./cli":"./cli.js"},"imports":{}}"#.to_vec()),
            (package_store::DESCRIPTOR_FILE.to_owned(), br#"{"version":1,"package":"@scope/tool","packageVersion":"1.2.3","entrypoints":{"./cli":"./cli.js"},"assets":[]}"#.to_vec()),
        ]);
        let manifest = files.iter().map(|(path, bytes)| (
            format!("/{path}"), serde_json::json!({"size":bytes.len(),"checksum":package_store::sha_integrity(bytes)})
        )).collect::<serde_json::Map<_, _>>();
        let raw = serde_json::to_vec(
            &serde_json::json!({"exports":{"./cli":"./cli.js"},"manifest":manifest}),
        )
        .unwrap();
        let mut responses = BTreeMap::from([("@scope/tool/1.2.3_meta.json".to_owned(), raw)]);
        for (path, bytes) in files {
            responses.insert(format!("@scope/tool/1.2.3/{path}"), bytes);
        }
        let project = serde_json::json!({
            "imports":{"first":"jsr:@scope/tool@1.2.3","second":"jsr:@scope/tool@1.2.3"},
            "lykn":{"plugins":{"version":1,"commands":[
                {"name":"first-tool","summary":"First alias","provider":{"kind":"package","dependency":"first","entrypoint":"./cli"}},
                {"name":"second-tool","summary":"Second alias","provider":{"kind":"package","dependency":"second","entrypoint":"./cli"}}
            ]}}
        });
        let original = serde_json::to_vec(&project).unwrap();
        fs::write(root.join("project.json"), &original).unwrap();
        let discovery = super::super::discover(root, &BTreeSet::new());
        let changed = [original.as_slice(), b"\n"].concat();
        let registry = FixtureRegistry {
            responses,
            requests: Mutex::new(Vec::new()),
            mutate_after_request: Some((1, root.join("project.json"), changed)),
        };
        let result = prepare_selected_with(
            root,
            &discovery,
            choose(&discovery, &["first-tool", "second-tool"]),
            false,
            false,
            &registry,
        );
        assert!(result.unwrap_err().contains("changed during preparation"));
        assert!(!root.join(package_store::TOOL_LOCK).exists());
        let version_dir = package_store::cache_path(
            root,
            "@scope/tool",
            "1.2.3",
            &format!("sha256-{}", "0".repeat(64)),
        )
        .parent()
        .unwrap()
        .to_path_buf();
        if version_dir.exists() {
            assert!(!fs::read_dir(version_dir).unwrap().any(|entry| {
                entry
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".staging-")
            }));
        }
    }
}
