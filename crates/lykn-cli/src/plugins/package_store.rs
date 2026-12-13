//! Native validation and durable state for prepared package providers.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

pub(super) const TOOL_LOCK: &str = "lykn.plugins.lock.json";
pub(super) const METADATA_FILE: &str = "version_meta.json";
pub(super) const DESCRIPTOR_FILE: &str = "lykn-plugin.json";
pub(super) const MAX_METADATA_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct ToolLock {
    pub(super) version: u64,
    pub(super) packages: BTreeMap<String, PackageRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct PackageRecord {
    pub(super) specifier: String,
    pub(super) integrity: String,
    pub(super) entrypoints: Vec<String>,
    #[serde(
        rename = "denoLock",
        deserialize_with = "deserialize_required_nullable"
    )]
    pub(super) deno_lock: Option<Value>,
}

fn deserialize_required_nullable<'de, D>(deserializer: D) -> Result<Option<Value>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Option::<Value>::deserialize(deserializer)
}

#[derive(Debug, Clone)]
pub(super) struct MetadataFile {
    pub(super) relative: PathBuf,
    pub(super) size: u64,
    pub(super) checksum: String,
}

#[derive(Debug, Clone)]
pub(super) struct RegistryMetadata {
    pub(super) exports: BTreeMap<String, String>,
    pub(super) files: BTreeMap<String, MetadataFile>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Descriptor {
    pub(super) version: u8,
    pub(super) package: String,
    #[serde(rename = "packageVersion")]
    pub(super) package_version: String,
    pub(super) entrypoints: BTreeMap<String, String>,
    pub(super) assets: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_present_non_null")]
    pub(super) commands: Option<Vec<crate::config::PluginCommandMetadata>>,
}

fn deserialize_present_non_null<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

pub(super) fn load_lock(root: &Path) -> Result<(ToolLock, Option<Vec<u8>>), String> {
    let path = root.join(TOOL_LOCK);
    match fs::symlink_metadata(&path) {
        Ok(metadata) => {
            if !metadata.file_type().is_file() || metadata.file_type().is_symlink() {
                return Err(format!("{} is not a regular file", path.display()));
            }
            let bytes = fs::read(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            let lock: ToolLock = serde_json::from_slice(&bytes)
                .map_err(|error| format!("invalid {}: {error}", path.display()))?;
            if lock.version != 1 {
                return Err(format!("{} has unsupported version", path.display()));
            }
            for (alias, record) in &lock.packages {
                validate_lock_record(alias, record)?;
            }
            Ok((lock, Some(bytes)))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok((
            ToolLock {
                version: 1,
                packages: BTreeMap::new(),
            },
            None,
        )),
        Err(error) => Err(format!("cannot inspect {}: {error}", path.display())),
    }
}

pub(super) fn validate_lock_record(alias: &str, record: &PackageRecord) -> Result<(), String> {
    if alias.is_empty() || record.specifier.is_empty() {
        return Err("tool lock contains an empty alias or specifier".to_owned());
    }
    if !valid_integrity(&record.integrity) {
        return Err(format!(
            "tool lock alias {alias:?} has invalid metadata integrity"
        ));
    }
    if record
        .entrypoints
        .iter()
        .any(|key| !lykn_cli::dist::clean_export_key(key))
        || record.entrypoints.windows(2).any(|pair| pair[0] >= pair[1])
    {
        return Err(format!(
            "tool lock alias {alias:?} entrypoints must be sorted unique public keys"
        ));
    }
    if record
        .deno_lock
        .as_ref()
        .is_some_and(|lock| !lock.is_object())
    {
        return Err(format!(
            "tool lock alias {alias:?} denoLock must be an object or null"
        ));
    }
    Ok(())
}

pub(super) fn parse_metadata(raw: &[u8]) -> Result<RegistryMetadata, String> {
    if raw.len() as u64 > MAX_METADATA_BYTES {
        return Err("registry version metadata exceeds 64 MiB".to_owned());
    }
    let value: Value = serde_json::from_slice(raw)
        .map_err(|error| format!("invalid registry version metadata: {error}"))?;
    let exports_value = value
        .get("exports")
        .and_then(Value::as_object)
        .ok_or_else(|| "registry metadata has no exports object".to_owned())?;
    let mut exports = BTreeMap::new();
    for (key, target) in exports_value {
        let target = target
            .as_str()
            .ok_or_else(|| format!("registry export {key:?} target is not a string"))?;
        if !lykn_cli::dist::clean_export_key(key)
            || !target.starts_with("./")
            || target.starts_with("././")
        {
            return Err(format!(
                "registry export {key:?} has an unsafe key or target"
            ));
        }
        let relative = clean_file_path(target.strip_prefix("./").unwrap_or_default())
            .ok_or_else(|| format!("registry export {key:?} has an unsafe target"))?;
        exports.insert(key.clone(), format!("./{}", relative.to_string_lossy()));
    }
    let manifest = value
        .get("manifest")
        .and_then(Value::as_object)
        .ok_or_else(|| "registry metadata has no manifest object".to_owned())?;
    let mut files = BTreeMap::new();
    let mut normalized = BTreeSet::new();
    for (key, entry) in manifest {
        let relative_text = key
            .strip_prefix('/')
            .ok_or_else(|| format!("manifest key {key:?} must have one leading slash"))?;
        let relative = clean_file_path(relative_text)
            .ok_or_else(|| format!("manifest key {key:?} is unsafe"))?;
        let normalized_key = relative.to_string_lossy().into_owned();
        if !normalized.insert(normalized_key.clone()) {
            return Err(format!("manifest path collision at {normalized_key:?}"));
        }
        let size = entry
            .get("size")
            .and_then(Value::as_u64)
            .ok_or_else(|| format!("manifest file {key:?} has invalid size"))?;
        let checksum = entry
            .get("checksum")
            .and_then(Value::as_str)
            .filter(|value| valid_integrity(value))
            .ok_or_else(|| format!("manifest file {key:?} has invalid checksum"))?
            .to_owned();
        files.insert(
            normalized_key,
            MetadataFile {
                relative,
                size,
                checksum,
            },
        );
    }
    if !files.contains_key(DESCRIPTOR_FILE) {
        return Err(format!("registry manifest omits {DESCRIPTOR_FILE}"));
    }
    Ok(RegistryMetadata { exports, files })
}

pub(super) fn metadata_integrity(raw: &[u8]) -> String {
    format!("sha256-{:x}", Sha256::digest(raw))
}

pub(super) fn read_regular_file(path: &Path) -> Result<Vec<u8>, String> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("cannot inspect {}: {error}", path.display()))?;
    if !metadata.file_type().is_file() || metadata.file_type().is_symlink() {
        return Err(format!("{} is not a regular file", path.display()));
    }
    fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))
}

pub(super) fn existing_owned_path(root: &Path, path: &Path) -> Result<bool, String> {
    let relative = path.strip_prefix(root).map_err(|_| {
        format!(
            "owned cache path {} is outside {}",
            path.display(),
            root.display()
        )
    })?;
    let mut current = root.to_path_buf();
    let root_metadata = fs::symlink_metadata(&current)
        .map_err(|error| format!("cannot inspect owned root {}: {error}", current.display()))?;
    if root_metadata.file_type().is_symlink() || !root_metadata.is_dir() {
        return Err(format!(
            "owned root {} is not a regular directory",
            current.display()
        ));
    }
    for (index, component) in relative.components().enumerate() {
        current.push(component.as_os_str());
        match fs::symlink_metadata(&current) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() {
                    return Err(format!(
                        "owned cache path contains symlink {}",
                        current.display()
                    ));
                }
                if index + 1 < relative.components().count() && !metadata.is_dir() {
                    return Err(format!(
                        "owned cache path component {} is not a directory",
                        current.display()
                    ));
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(error) => {
                return Err(format!(
                    "cannot inspect owned cache path {}: {error}",
                    current.display()
                ));
            }
        }
    }
    Ok(true)
}

pub(super) fn validate_descriptor_members(
    descriptor: &Descriptor,
    package: &str,
    version: &str,
    exports: &BTreeMap<String, String>,
    files: Option<&BTreeMap<String, MetadataFile>>,
) -> Result<Vec<PathBuf>, String> {
    if !matches!(descriptor.version, 1 | 2)
        || descriptor.package != package
        || descriptor.package_version != version
    {
        return Err(format!(
            "{} identity/version does not match the exact pin",
            DESCRIPTOR_FILE
        ));
    }
    let advertised = descriptor
        .entrypoints
        .keys()
        .cloned()
        .collect::<BTreeSet<_>>();
    crate::config::validate_plugin_declarations(
        descriptor.version,
        descriptor.commands.as_deref(),
        &advertised,
    )
    .map_err(|error| format!("{DESCRIPTOR_FILE}: {error}"))?;
    if descriptor.entrypoints.is_empty()
        || descriptor
            .entrypoints
            .keys()
            .any(|key| !lykn_cli::dist::clean_export_key(key))
        || descriptor
            .assets
            .iter()
            .any(|asset| clean_file_path(asset).is_none())
        || descriptor.assets.iter().collect::<BTreeSet<_>>().len() != descriptor.assets.len()
    {
        return Err(format!(
            "{} has invalid entrypoint or asset paths",
            DESCRIPTOR_FILE
        ));
    }
    for (key, target) in &descriptor.entrypoints {
        if exports.get(key) != Some(target) || !target.ends_with(".js") {
            return Err(format!(
                "published descriptor export {key:?} disagrees with version exports"
            ));
        }
        let relative = clean_file_path(target.strip_prefix("./").unwrap_or_default())
            .ok_or_else(|| format!("published export target {target:?} is unsafe"))?;
        if files.is_some_and(|files| !files.contains_key(&relative.to_string_lossy().into_owned()))
        {
            return Err(format!(
                "published export target {target:?} is absent from the verified manifest"
            ));
        }
    }
    let mut assets = Vec::new();
    for asset in &descriptor.assets {
        let relative = clean_file_path(asset)
            .ok_or_else(|| format!("published asset path {asset:?} is unsafe"))?;
        if files.is_some_and(|files| !files.contains_key(&relative.to_string_lossy().into_owned()))
        {
            return Err(format!(
                "published asset {asset:?} is absent from the verified manifest"
            ));
        }
        assets.push(relative);
    }
    Ok(assets)
}

pub(super) fn validate_descriptor(
    files_root: &Path,
    package: &str,
    version: &str,
    entrypoint: &str,
    exports: &BTreeMap<String, String>,
) -> Result<(), String> {
    let descriptor = read_descriptor(files_root)?;
    let assets = validate_descriptor_members(&descriptor, package, version, exports, None)?;
    let selected = descriptor
        .entrypoints
        .get(entrypoint)
        .ok_or_else(|| format!("published descriptor does not admit entrypoint {entrypoint:?}"))?;
    for (key, target) in &descriptor.entrypoints {
        if exports.get(key) != Some(target) || !target.ends_with(".js") {
            return Err(format!(
                "published descriptor export {key:?} disagrees with version exports"
            ));
        }
        let relative = clean_file_path(target.strip_prefix("./").unwrap_or_default())
            .ok_or_else(|| format!("published export target {target:?} is unsafe"))?;
        let target_path = files_root.join(relative);
        if !target_path.is_file() {
            return Err(format!(
                "published export target {} is missing",
                target_path.display()
            ));
        }
    }
    if !selected.ends_with(".js") {
        return Err(format!(
            "selected public export {entrypoint:?} is not compiled JavaScript"
        ));
    }
    for relative in assets {
        if !files_root.join(&relative).is_file() {
            return Err(format!(
                "published asset {:?} is missing",
                relative.display()
            ));
        }
    }
    Ok(())
}

pub(super) fn read_descriptor(files_root: &Path) -> Result<Descriptor, String> {
    let path = files_root.join(DESCRIPTOR_FILE);
    let bytes =
        fs::read(&path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|error| format!("invalid {}: {error}", path.display()))
}

pub(super) fn published_imports(
    files_root: &Path,
    metadata: &RegistryMetadata,
) -> Result<BTreeMap<String, String>, String> {
    if !metadata.files.contains_key("deno.json") {
        return Ok(BTreeMap::new());
    }
    let path = files_root.join("deno.json");
    let bytes = fs::read(&path)
        .map_err(|error| format!("cannot read published {}: {error}", path.display()))?;
    let value: Value = serde_json::from_slice(&bytes)
        .map_err(|error| format!("invalid published {}: {error}", path.display()))?;
    let Some(imports) = value.get("imports") else {
        return Ok(BTreeMap::new());
    };
    let imports = imports
        .as_object()
        .ok_or_else(|| format!("published {} imports must be an object", path.display()))?;
    imports
        .iter()
        .map(|(key, value)| {
            let value = value
                .as_str()
                .ok_or_else(|| format!("published import {key:?} is not a string"))?;
            let value = rebase_published_import(files_root, metadata, value)?;
            Ok((key.clone(), value))
        })
        .collect()
}

fn rebase_published_import(
    files_root: &Path,
    metadata: &RegistryMetadata,
    value: &str,
) -> Result<String, String> {
    if value.starts_with("./") {
        let trailing_slash = value.ends_with('/');
        let relative_text = value.strip_prefix("./").unwrap_or_default();
        if relative_text.is_empty() || relative_text.starts_with("./") {
            return Err(format!(
                "published local import {value:?} is not normalized"
            ));
        }
        let relative_text = if trailing_slash {
            relative_text.strip_suffix('/').unwrap_or_default()
        } else {
            relative_text
        };
        let relative = clean_file_path(relative_text)
            .ok_or_else(|| format!("published local import {value:?} is unsafe"))?;
        let key = relative.to_string_lossy().into_owned();
        if trailing_slash {
            let prefix = format!("{key}/");
            if !metadata.files.keys().any(|path| path.starts_with(&prefix)) {
                return Err(format!(
                    "published import prefix {value:?} is outside the verified package inventory"
                ));
            }
        } else if !metadata.files.contains_key(&key) {
            return Err(format!(
                "published import {value:?} is outside the verified package inventory"
            ));
        }
        return file_import_url(&files_root.join(relative), trailing_slash);
    }
    if value.starts_with("file:")
        || value.starts_with('/')
        || value.as_bytes().get(1) == Some(&b':')
    {
        return Err(format!(
            "published import {value:?} is an absolute or file URL target"
        ));
    }
    let (scheme, _) = value.split_once(':').ok_or_else(|| {
        format!("published import {value:?} is not a URL or package-relative path")
    })?;
    let mut chars = scheme.chars();
    if !chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        || !chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '-' | '.'))
    {
        return Err(format!(
            "published import {value:?} has an invalid URL scheme"
        ));
    }
    Ok(value.to_owned())
}

fn file_import_url(path: &Path, trailing_slash: bool) -> Result<String, String> {
    if !path.is_absolute() {
        return Err(format!(
            "published import path {} is not absolute",
            path.display()
        ));
    }
    let text = path.to_str().ok_or_else(|| {
        format!(
            "published import path {} is not representable as UTF-8",
            path.display()
        )
    })?;
    let normalized = text.replace('\\', "/");
    let mut url = if normalized.as_bytes().get(1) == Some(&b':') {
        format!("file:///{}", percent_encode_path(&normalized))
    } else {
        format!("file://{}", percent_encode_path(&normalized))
    };
    if trailing_slash && !url.ends_with('/') {
        url.push('/');
    }
    Ok(url)
}

fn percent_encode_path(path: &str) -> String {
    let mut encoded = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b':' | b'-' | b'.' | b'_' | b'~') {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

pub(super) fn initialize_generation(stage: &Path, raw_metadata: &[u8]) -> Result<(), String> {
    fs::create_dir_all(stage.join("files"))
        .map_err(|error| format!("cannot create package staging directory: {error}"))?;
    fs::write(stage.join(METADATA_FILE), raw_metadata)
        .map_err(|error| format!("cannot write staged registry metadata: {error}"))?;
    Ok(())
}

pub(super) fn verify_inventory(root: &Path, metadata: &RegistryMetadata) -> Result<(), String> {
    let root_metadata = fs::symlink_metadata(root).map_err(|error| {
        format!(
            "cannot inspect prepared package root {}: {error}",
            root.display()
        )
    })?;
    if !root_metadata.is_dir() || root_metadata.file_type().is_symlink() {
        return Err(format!(
            "prepared package root {} is not a regular directory",
            root.display()
        ));
    }
    let files_root = root.join("files");
    let mut found = BTreeSet::new();
    collect_regular_files(&files_root, &files_root, &mut found)?;
    let expected = metadata.files.keys().cloned().collect::<BTreeSet<_>>();
    if found != expected {
        return Err(
            "prepared package file inventory does not match the registry manifest".to_owned(),
        );
    }
    for (key, file) in &metadata.files {
        let path = files_root.join(&file.relative);
        let metadata = fs::symlink_metadata(&path)
            .map_err(|error| format!("cannot inspect {}: {error}", path.display()))?;
        if !metadata.file_type().is_file() || metadata.file_type().is_symlink() {
            return Err(format!(
                "prepared package file {key:?} is not a regular file"
            ));
        }
        let mut input = fs::File::open(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        let mut hasher = Sha256::new();
        let mut size = 0u64;
        let mut buffer = [0u8; 64 * 1024];
        loop {
            let count = input
                .read(&mut buffer)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            if count == 0 {
                break;
            }
            size = size.saturating_add(count as u64);
            hasher.update(&buffer[..count]);
        }
        let checksum = format!("sha256-{:x}", hasher.finalize());
        if size != file.size || checksum != file.checksum {
            return Err(format!(
                "prepared package file {key:?} failed native verification"
            ));
        }
    }
    Ok(())
}

pub(super) fn cache_path(root: &Path, package: &str, version: &str, integrity: &str) -> PathBuf {
    let digest = integrity.strip_prefix("sha256-").unwrap_or(integrity);
    let mut parts = package.trim_start_matches('@').split('/');
    let scope = parts.next().unwrap_or_default();
    let name = parts.next().unwrap_or_default();
    root.join("target/lykn/plugins/packages")
        .join(scope)
        .join(name)
        .join(version)
        .join(digest)
}

pub(super) fn ensure_owned_dir(root: &Path, path: &Path) -> Result<(), String> {
    let relative = path
        .strip_prefix(root)
        .map_err(|_| format!("owned output path {} escapes consumer root", path.display()))?;
    let mut current = root.to_path_buf();
    let root_metadata = fs::symlink_metadata(root)
        .map_err(|error| format!("cannot inspect consumer root {}: {error}", root.display()))?;
    if !root_metadata.is_dir() || root_metadata.file_type().is_symlink() {
        return Err(format!(
            "consumer root {} is not a regular directory",
            root.display()
        ));
    }
    for component in relative.components() {
        let std::path::Component::Normal(name) = component else {
            return Err(format!(
                "owned output path {} is not normalized",
                path.display()
            ));
        };
        current.push(name);
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {}
            Ok(_) => {
                return Err(format!(
                    "owned output path {} contains a non-directory or symlink",
                    current.display()
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                fs::create_dir(&current).map_err(|error| {
                    format!(
                        "cannot create owned directory {}: {error}",
                        current.display()
                    )
                })?;
            }
            Err(error) => {
                return Err(format!(
                    "cannot inspect owned directory {}: {error}",
                    current.display()
                ));
            }
        }
    }
    Ok(())
}

pub(super) fn sha_integrity(bytes: &[u8]) -> String {
    format!("sha256-{:x}", Sha256::digest(bytes))
}

fn valid_integrity(value: &str) -> bool {
    value.strip_prefix("sha256-").is_some_and(|hex| {
        hex.len() == 64
            && hex
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    })
}

fn clean_file_path(value: &str) -> Option<PathBuf> {
    if value.is_empty()
        || value.contains('\\')
        || value.chars().any(char::is_control)
        || value.starts_with('/')
        || value.as_bytes().get(1) == Some(&b':')
    {
        return None;
    }
    let mut clean = PathBuf::new();
    for part in value.split('/') {
        if part.is_empty() || matches!(part, "." | "..") {
            return None;
        }
        clean.push(part);
    }
    (!clean.as_os_str().is_empty()).then_some(clean)
}

fn collect_regular_files(
    root: &Path,
    current: &Path,
    found: &mut BTreeSet<String>,
) -> Result<(), String> {
    let metadata = fs::symlink_metadata(current).map_err(|error| {
        format!(
            "cannot inspect prepared package directory {}: {error}",
            current.display()
        )
    })?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(format!(
            "prepared package directory {} is not a regular directory",
            current.display()
        ));
    }
    let entries = fs::read_dir(current).map_err(|error| {
        format!(
            "cannot read prepared package directory {}: {error}",
            current.display()
        )
    })?;
    for entry in entries {
        let entry =
            entry.map_err(|error| format!("cannot read prepared package entry: {error}"))?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path)
            .map_err(|error| format!("cannot inspect {}: {error}", path.display()))?;
        if metadata.file_type().is_symlink() {
            return Err(format!(
                "prepared package contains symlink {}",
                path.display()
            ));
        }
        if metadata.is_dir() {
            collect_regular_files(root, &path, found)?;
        } else if metadata.is_file() {
            let relative = path
                .strip_prefix(root)
                .map_err(|_| "prepared package path escaped its root".to_owned())?
                .to_string_lossy()
                .replace('\\', "/");
            found.insert(relative);
        } else {
            return Err(format!(
                "prepared package contains non-regular path {}",
                path.display()
            ));
        }
    }
    Ok(())
}

#[derive(Debug)]
pub(super) enum LockWriteError {
    BeforeCommit(String),
    CommittedDurabilityUnconfirmed { lock_path: PathBuf, detail: String },
}

impl LockWriteError {
    pub(super) fn diagnostic(self) -> String {
        match self {
            Self::BeforeCommit(message) => message,
            Self::CommittedDurabilityUnconfirmed { lock_path, detail } => format!(
                "package preparation COMMITTED: installed tool-lock {} and activated the new prepared state, but parent-directory durability is unconfirmed: {detail}",
                lock_path.display()
            ),
        }
    }
}

pub(super) fn write_lock_atomic(root: &Path, lock: &ToolLock) -> Result<(), LockWriteError> {
    write_lock_atomic_inner(root, lock, |_, _| Ok(()), |directory| directory.sync_all())
}

#[cfg(test)]
pub(super) fn write_lock_atomic_with_sync(
    root: &Path,
    lock: &ToolLock,
    sync_directory: impl FnOnce(&fs::File) -> io::Result<()>,
) -> Result<(), LockWriteError> {
    write_lock_atomic_inner(root, lock, |_, _| Ok(()), sync_directory)
}

#[cfg(test)]
pub(super) fn write_lock_atomic_with_hooks(
    root: &Path,
    lock: &ToolLock,
    before_rename: impl FnOnce(&Path, &Path) -> io::Result<()>,
    sync_directory: impl FnOnce(&fs::File) -> io::Result<()>,
) -> Result<(), LockWriteError> {
    write_lock_atomic_inner(root, lock, before_rename, sync_directory)
}

fn write_lock_atomic_inner(
    root: &Path,
    lock: &ToolLock,
    before_rename: impl FnOnce(&Path, &Path) -> io::Result<()>,
    sync_directory: impl FnOnce(&fs::File) -> io::Result<()>,
) -> Result<(), LockWriteError> {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let temporary = root.join(format!(
        ".lykn.plugins.lock.{}-{}.tmp",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    write_lock_atomic_at(root, lock, &temporary, before_rename, sync_directory)
}

fn write_lock_atomic_at(
    root: &Path,
    lock: &ToolLock,
    temporary: &Path,
    before_rename: impl FnOnce(&Path, &Path) -> io::Result<()>,
    sync_directory: impl FnOnce(&fs::File) -> io::Result<()>,
) -> Result<(), LockWriteError> {
    let path = root.join(TOOL_LOCK);
    let bytes = serde_json::to_vec_pretty(lock).map_err(|error| {
        LockWriteError::BeforeCommit(format!("cannot encode tool lock: {error}"))
    })?;
    let parent = path.parent().ok_or_else(|| {
        LockWriteError::BeforeCommit("tool-lock path has no parent directory".to_owned())
    })?;
    let parent_directory = fs::File::open(parent).map_err(|error| {
        LockWriteError::BeforeCommit(format!(
            "cannot open {} before committing tool lock: {error}",
            parent.display()
        ))
    })?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temporary)
        .map_err(|error| {
            LockWriteError::BeforeCommit(format!("cannot create {}: {error}", temporary.display()))
        })?;
    let mut cleanup = TemporaryFile(Some(temporary.to_path_buf()));
    file.write_all(&bytes)
        .and_then(|_| file.write_all(b"\n"))
        .and_then(|_| file.sync_all())
        .map_err(|error| {
            LockWriteError::BeforeCommit(format!("cannot write {}: {error}", temporary.display()))
        })?;
    before_rename(temporary, &path).map_err(|error| {
        LockWriteError::BeforeCommit(format!(
            "cannot atomically replace {}: {error}",
            path.display()
        ))
    })?;
    fs::rename(temporary, &path).map_err(|error| {
        LockWriteError::BeforeCommit(format!(
            "cannot atomically replace {}: {error}",
            path.display()
        ))
    })?;
    cleanup.0 = None;
    sync_directory(&parent_directory).map_err(|error| {
        LockWriteError::CommittedDurabilityUnconfirmed {
            lock_path: path.clone(),
            detail: format!("cannot sync {}: {error}", parent.display()),
        }
    })?;
    Ok(())
}

struct TemporaryFile(Option<PathBuf>);

impl Drop for TemporaryFile {
    fn drop(&mut self) {
        if let Some(path) = &self.0 {
            let _ = fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD_CHECKSUM: &str =
        "sha256-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn empty_tool_lock() -> ToolLock {
        ToolLock {
            version: 1,
            packages: BTreeMap::new(),
        }
    }

    fn assert_precommit(result: Result<(), LockWriteError>) {
        assert!(matches!(result, Err(LockWriteError::BeforeCommit(_))));
    }

    #[test]
    fn lock_temp_collision_preserves_existing_file_and_lock_bytes() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let lock_path = root.join(TOOL_LOCK);
        let prior_lock = br#"{"version":1,"packages":{}}"#;
        fs::write(&lock_path, prior_lock).unwrap();
        let collision = root.join(".owned-collision.tmp");
        let collision_bytes = b"pre-existing temporary file";
        fs::write(&collision, collision_bytes).unwrap();

        assert_precommit(write_lock_atomic_at(
            root,
            &empty_tool_lock(),
            &collision,
            |_, _| Ok(()),
            |_| Ok(()),
        ));

        assert_eq!(fs::read(&collision).unwrap(), collision_bytes);
        assert_eq!(fs::read(&lock_path).unwrap(), prior_lock);
        assert!(load_lock(root).unwrap().0.packages.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn lock_temp_symlink_collision_preserves_link_target_and_lock_bytes() {
        use std::os::unix::fs::symlink;

        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("root");
        fs::create_dir(&root).unwrap();
        let lock_path = root.join(TOOL_LOCK);
        let prior_lock = br#"{"version":1,"packages":{}}"#;
        fs::write(&lock_path, prior_lock).unwrap();
        let target = temp.path().join("target");
        let target_bytes = b"symlink target bytes";
        fs::write(&target, target_bytes).unwrap();
        let collision = root.join(".owned-collision.tmp");
        symlink(&target, &collision).unwrap();

        assert_precommit(write_lock_atomic_at(
            &root,
            &empty_tool_lock(),
            &collision,
            |_, _| Ok(()),
            |_| Ok(()),
        ));

        let collision_metadata = fs::symlink_metadata(&collision).unwrap();
        assert!(collision_metadata.file_type().is_symlink());
        assert_eq!(fs::read(&target).unwrap(), target_bytes);
        assert_eq!(fs::read(&lock_path).unwrap(), prior_lock);
        assert!(load_lock(&root).unwrap().0.packages.is_empty());
    }

    #[test]
    fn lock_temp_owned_by_writer_is_removed_on_later_precommit_rename_error() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let lock_path = root.join(TOOL_LOCK);
        fs::create_dir(&lock_path).unwrap();
        let collision = root.join(".owned-temp.tmp");

        assert_precommit(write_lock_atomic_at(
            root,
            &empty_tool_lock(),
            &collision,
            |_, _| Ok(()),
            |_| Ok(()),
        ));

        assert!(!collision.exists());
        assert!(lock_path.is_dir());
    }

    #[test]
    fn published_imports_rebase_only_verified_local_targets_and_allow_no_map() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("lib")).unwrap();
        fs::write(
            root.join("deno.json"),
            br#"{"imports":{"helper":"./lib/helper.js","local/":"./lib/"}}"#,
        )
        .unwrap();
        let files = BTreeMap::from([
            (
                "deno.json".to_owned(),
                MetadataFile {
                    relative: PathBuf::from("deno.json"),
                    size: 0,
                    checksum: GOOD_CHECKSUM.to_owned(),
                },
            ),
            (
                "lib/helper.js".to_owned(),
                MetadataFile {
                    relative: PathBuf::from("lib/helper.js"),
                    size: 0,
                    checksum: GOOD_CHECKSUM.to_owned(),
                },
            ),
            (
                "lib/other.js".to_owned(),
                MetadataFile {
                    relative: PathBuf::from("lib/other.js"),
                    size: 0,
                    checksum: GOOD_CHECKSUM.to_owned(),
                },
            ),
        ]);
        let metadata = RegistryMetadata {
            exports: BTreeMap::new(),
            files: files.clone(),
        };
        let imports = published_imports(root, &metadata).unwrap();
        assert!(imports["helper"].starts_with("file://"));
        assert!(imports["helper"].ends_with("/lib/helper.js"));
        assert!(imports["local/"].ends_with("/lib/"));

        fs::write(
            root.join("deno.json"),
            br#"{"imports":{"escape":"../outside.js"}}"#,
        )
        .unwrap();
        assert!(
            published_imports(root, &metadata)
                .unwrap_err()
                .contains("not a URL or package-relative path")
        );
        fs::remove_file(root.join("deno.json")).unwrap();
        let mapless = RegistryMetadata {
            exports: BTreeMap::new(),
            files: BTreeMap::new(),
        };
        assert!(published_imports(root, &mapless).unwrap().is_empty());
    }

    #[test]
    fn empty_and_unsafe_registry_metadata_fail_closed() {
        assert!(
            parse_metadata(b"")
                .unwrap_err()
                .contains("invalid registry version metadata")
        );
        let unsafe_path = format!(
            r#"{{"exports":{{".":"./cli.js"}},"manifest":{{"/../cli.js":{{"size":1,"checksum":"{GOOD_CHECKSUM}"}},"/lykn-plugin.json":{{"size":1,"checksum":"{GOOD_CHECKSUM}"}}}}}}"#
        );
        assert!(
            parse_metadata(unsafe_path.as_bytes())
                .unwrap_err()
                .contains("unsafe")
        );
        let no_slash = format!(
            r#"{{"exports":{{".":"./cli.js"}},"manifest":{{"cli.js":{{"size":1,"checksum":"{GOOD_CHECKSUM}"}},"/lykn-plugin.json":{{"size":1,"checksum":"{GOOD_CHECKSUM}"}}}}}}"#
        );
        assert!(
            parse_metadata(no_slash.as_bytes())
                .unwrap_err()
                .contains("one leading slash")
        );

        let repeated_prefix = format!(
            r#"{{"exports":{{"././cli":"./cli.js"}},"manifest":{{"/cli.js":{{"size":1,"checksum":"{GOOD_CHECKSUM}"}},"/lykn-plugin.json":{{"size":1,"checksum":"{GOOD_CHECKSUM}"}}}}}}"#
        );
        assert!(
            parse_metadata(repeated_prefix.as_bytes())
                .unwrap_err()
                .contains("unsafe key")
        );
    }

    #[test]
    fn tool_lock_requires_exact_integrity_sorted_keys_and_object_or_null_graph() {
        let valid = PackageRecord {
            specifier: "jsr:@scope/tool@1.2.3".into(),
            integrity: GOOD_CHECKSUM.into(),
            entrypoints: vec![".".into(), "./cli".into()],
            deno_lock: Some(serde_json::json!({"version":"5"})),
        };
        assert!(validate_lock_record("tool", &valid).is_ok());
        let mut invalid = valid.clone();
        invalid.entrypoints.reverse();
        assert!(validate_lock_record("tool", &invalid).is_err());
        let mut invalid = valid.clone();
        invalid.entrypoints = vec!["././cli".into()];
        assert!(
            validate_lock_record("tool", &invalid)
                .unwrap_err()
                .contains("public keys")
        );
        let mut invalid = valid;
        invalid.deno_lock = Some(serde_json::json!([]));
        assert!(validate_lock_record("tool", &invalid).is_err());
    }

    #[test]
    fn descriptor_rejects_repeated_dot_slash_export_keys() {
        let temp = tempfile::tempdir().unwrap();
        fs::write(
            temp.path().join(DESCRIPTOR_FILE),
            br#"{"version":1,"package":"@scope/tool","packageVersion":"1.2.3","entrypoints":{"././cli":"./cli.js"},"assets":[]}"#,
        ).unwrap();
        let exports = BTreeMap::from([("././cli".to_owned(), "./cli.js".to_owned())]);
        assert!(
            validate_descriptor(temp.path(), "@scope/tool", "1.2.3", "././cli", &exports)
                .unwrap_err()
                .contains("invalid entrypoint")
        );
        assert!(lykn_cli::dist::clean_export_key("./cli"));
        assert!(!lykn_cli::dist::clean_export_key("././cli"));
    }

    #[test]
    fn verified_inventory_rejects_extra_tampered_and_symlink_files() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("generation");
        let files_root = root.join("files");
        fs::create_dir_all(&files_root).unwrap();
        let content = b"checked bytes";
        let metadata = RegistryMetadata {
            exports: BTreeMap::new(),
            files: BTreeMap::from([(
                "entry.js".to_owned(),
                MetadataFile {
                    relative: PathBuf::from("entry.js"),
                    size: content.len() as u64,
                    checksum: sha_integrity(content),
                },
            )]),
        };
        fs::write(files_root.join("entry.js"), content).unwrap();
        assert!(verify_inventory(&root, &metadata).is_ok());

        fs::write(files_root.join("extra.js"), b"unlisted").unwrap();
        assert!(
            verify_inventory(&root, &metadata)
                .unwrap_err()
                .contains("inventory")
        );
        fs::remove_file(files_root.join("extra.js")).unwrap();
        fs::write(files_root.join("entry.js"), b"tampered").unwrap();
        assert!(
            verify_inventory(&root, &metadata)
                .unwrap_err()
                .contains("native verification")
        );
        fs::remove_file(files_root.join("entry.js")).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            symlink(temp.path().join("outside"), files_root.join("entry.js")).unwrap();
            assert!(
                verify_inventory(&root, &metadata)
                    .unwrap_err()
                    .contains("symlink")
            );
            fs::remove_file(files_root.join("entry.js")).unwrap();
            fs::write(files_root.join("entry.js"), content).unwrap();
            let moved_files_root = root.join("files-moved");
            fs::rename(&files_root, &moved_files_root).unwrap();
            symlink(&moved_files_root, &files_root).unwrap();
            assert!(
                verify_inventory(&root, &metadata)
                    .unwrap_err()
                    .contains("not a regular directory")
            );
            fs::remove_file(&files_root).unwrap();
            fs::rename(moved_files_root, &files_root).unwrap();
            assert!(verify_inventory(&root, &metadata).is_ok());
        }
    }
}
