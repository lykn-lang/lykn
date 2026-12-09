//! Native validation and durable state for prepared package providers.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write};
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
    pub(super) version: u64,
    pub(super) package: String,
    #[serde(rename = "packageVersion")]
    pub(super) package_version: String,
    pub(super) entrypoints: BTreeMap<String, String>,
    pub(super) assets: Vec<String>,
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

pub(super) fn validate_descriptor(
    files_root: &Path,
    package: &str,
    version: &str,
    entrypoint: &str,
    exports: &BTreeMap<String, String>,
) -> Result<(), String> {
    let path = files_root.join(DESCRIPTOR_FILE);
    let descriptor = read_descriptor(files_root)?;
    if descriptor.version != 1
        || descriptor.package != package
        || descriptor.package_version != version
    {
        return Err(format!(
            "{} identity/version does not match the exact pin",
            path.display()
        ));
    }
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
            path.display()
        ));
    }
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
    for asset in descriptor.assets {
        let relative = clean_file_path(&asset)
            .ok_or_else(|| format!("published asset path {asset:?} is unsafe"))?;
        if !files_root.join(relative).is_file() {
            return Err(format!("published asset {asset:?} is missing"));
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

pub(super) fn published_imports(files_root: &Path) -> Result<BTreeMap<String, String>, String> {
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
            value
                .as_str()
                .map(|value| (key.clone(), value.to_owned()))
                .ok_or_else(|| format!("published import {key:?} is not a string"))
        })
        .collect()
}

pub(super) fn materialize_verified(
    stage: &Path,
    raw_metadata: &[u8],
    metadata: &RegistryMetadata,
    contents: &BTreeMap<String, Vec<u8>>,
) -> Result<(), String> {
    fs::create_dir_all(stage.join("files"))
        .map_err(|error| format!("cannot create package staging directory: {error}"))?;
    fs::write(stage.join(METADATA_FILE), raw_metadata)
        .map_err(|error| format!("cannot write staged registry metadata: {error}"))?;
    for (key, file) in &metadata.files {
        let bytes = contents
            .get(key)
            .ok_or_else(|| format!("missing fetched package file {key:?}"))?;
        if bytes.len() as u64 != file.size {
            return Err(format!("package file {key:?} size mismatch"));
        }
        if sha_integrity(bytes) != file.checksum {
            return Err(format!("package file {key:?} checksum mismatch"));
        }
        let destination = stage.join("files").join(&file.relative);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
        let mut output = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&destination)
            .map_err(|error| format!("cannot create {}: {error}", destination.display()))?;
        output
            .write_all(bytes)
            .map_err(|error| format!("cannot write {}: {error}", destination.display()))?;
        output
            .sync_all()
            .map_err(|error| format!("cannot sync {}: {error}", destination.display()))?;
    }
    verify_inventory(stage, metadata)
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
        let bytes =
            fs::read(&path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        if bytes.len() as u64 != file.size || sha_integrity(&bytes) != file.checksum {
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

pub(super) fn write_lock_atomic(root: &Path, lock: &ToolLock) -> Result<(), String> {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let path = root.join(TOOL_LOCK);
    let bytes = serde_json::to_vec_pretty(lock)
        .map_err(|error| format!("cannot encode tool lock: {error}"))?;
    let temporary = root.join(format!(
        ".lykn.plugins.lock.{}-{}.tmp",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let mut cleanup = TemporaryFile(Some(temporary.clone()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .map_err(|error| format!("cannot create {}: {error}", temporary.display()))?;
    file.write_all(&bytes)
        .and_then(|_| file.write_all(b"\n"))
        .and_then(|_| file.sync_all())
        .map_err(|error| format!("cannot write {}: {error}", temporary.display()))?;
    fs::rename(&temporary, &path)
        .map_err(|error| format!("cannot atomically replace {}: {error}", path.display()))?;
    cleanup.0 = None;
    if let Some(parent) = path.parent() {
        fs::File::open(parent)
            .and_then(|directory| directory.sync_all())
            .map_err(|error| format!("cannot sync {}: {error}", parent.display()))?;
    }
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
        }
    }
}
