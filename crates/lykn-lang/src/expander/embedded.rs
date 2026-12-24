//! Embedded packages/lang/ source for the Deno subprocess.
//!
//! DD-54: the subprocess uses filesystem imports (./packages/lang/reader.js etc.)
//! relative to its CWD. To make the lykn binary self-contained, packages/lang/
//! is embedded into the binary at compile time and materialized to a known
//! XDG-cache location at runtime.

use include_dir::{Dir, include_dir};
use std::io;
use std::path::{Path, PathBuf};

// Keep this payload inside the crate so `cargo publish --dry-run` verifies the
// same self-contained package that crates.io receives.
static PACKAGES_LANG: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/embedded/packages/lang");

pub const EMBEDDED_VERSION: &str = env!("CARGO_PKG_VERSION");
const EMBEDDED_DIGEST: &str = env!("LYKN_EMBEDDED_DIGEST");

fn embedded_cache_dir() -> PathBuf {
    let cache_root = if let Ok(xdg) = std::env::var("XDG_CACHE_HOME") {
        PathBuf::from(xdg)
    } else if let Ok(home) = std::env::var("HOME") {
        PathBuf::from(home).join(".cache")
    } else {
        std::env::temp_dir()
    };
    cache_root
        .join("lykn")
        .join("embedded")
        .join(format!("{EMBEDDED_VERSION}-{EMBEDDED_DIGEST}"))
}

fn cache_is_ready(root: &Path) -> bool {
    let sentinel = root.join("_embedded").join(".lykn-version");
    let Ok(existing) = std::fs::read_to_string(sentinel) else {
        return false;
    };
    if existing.trim() != EMBEDDED_VERSION {
        return false;
    }

    payload_files().iter().all(|file| {
        let path = root.join("packages/lang").join(file.path());
        std::fs::read(path).is_ok_and(|actual| actual == file.contents())
    })
}

fn payload_files() -> Vec<&'static include_dir::File<'static>> {
    fn collect(dir: &'static Dir<'static>, files: &mut Vec<&'static include_dir::File<'static>>) {
        files.extend(dir.files());
        for child in dir.dirs() {
            collect(child, files);
        }
    }
    let mut files = Vec::new();
    collect(&PACKAGES_LANG, &mut files);
    files
}

fn checked_path(root: &Path, relative: &Path) -> io::Result<PathBuf> {
    let mut path = root.to_owned();
    for component in std::iter::once(None).chain(relative.components().map(Some)) {
        if let Some(component) = component {
            path.push(component);
        }
        match std::fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(io::Error::other(format!(
                    "cache symlink: {}",
                    path.display()
                )));
            }
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    }
    Ok(path)
}

pub fn materialize_packages() -> std::io::Result<PathBuf> {
    let root = embedded_cache_dir();
    materialize_packages_at(&root)?;
    Ok(root)
}

fn materialize_packages_at(root: &Path) -> std::io::Result<()> {
    // The configured cache home may itself be a system or user symlink.
    // Check the Lykn-owned prefix beneath it before creating anything.
    if let Some(embedded) = root
        .parent()
        .filter(|p| p.file_name().is_some_and(|n| n == "embedded"))
        && let Some(lykn) = embedded
            .parent()
            .filter(|p| p.file_name().is_some_and(|n| n == "lykn"))
    {
        checked_path(lykn, Path::new("embedded"))?;
    }
    checked_path(root, Path::new(""))?;
    std::fs::create_dir_all(root)?;
    // Serialize cold extraction across threads and CLI processes sharing a cache.
    let lock = std::fs::File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(checked_path(root, Path::new(".materialize.lock"))?)?;
    lock.lock()?;
    let sentinel = checked_path(root, Path::new("_embedded/.lykn-version"))?;
    let mut destinations = Vec::new();
    for file in payload_files() {
        let path = checked_path(root, &Path::new("packages/lang").join(file.path()))?;
        destinations.push((path, file.contents()));
    }
    if cache_is_ready(root) {
        return Ok(());
    }

    // Invalidate completion before repairing files. Preserve unrelated files.
    match std::fs::remove_file(&sentinel) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    for (path, expected) in destinations {
        if !std::fs::read(&path).is_ok_and(|actual| actual == expected) {
            std::fs::create_dir_all(path.parent().unwrap())?;
            std::fs::write(path, expected)?;
        }
    }
    std::fs::create_dir_all(sentinel.parent().unwrap())?;
    std::fs::write(&sentinel, EMBEDDED_VERSION)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn owned_cache(config: bool, lock: bool) -> TempDir {
        let cache = TempDir::new().expect("create owned embedded-cache fixture");
        let root = cache.path();
        let sentinel = root.join("_embedded").join(".lykn-version");
        std::fs::create_dir_all(sentinel.parent().expect("sentinel parent"))
            .expect("create owned sentinel directory");
        std::fs::write(&sentinel, EMBEDDED_VERSION).expect("write valid version sentinel");

        let package_dir = root.join("packages").join("lang");
        std::fs::create_dir_all(&package_dir).expect("create owned package directory");
        if config {
            let expected = PACKAGES_LANG
                .get_file("deno.json")
                .expect("embedded config exists");
            std::fs::write(package_dir.join("deno.json"), expected.contents())
                .expect("write current config fixture");
        }
        if lock {
            let expected = PACKAGES_LANG
                .get_file("deno.lock")
                .expect("embedded lock exists");
            std::fs::write(package_dir.join("deno.lock"), expected.contents())
                .expect("write current lock fixture");
        }
        cache
    }

    #[test]
    fn matching_metadata_cannot_hide_missing_or_damaged_compiler() {
        let cache = TempDir::new().unwrap();
        materialize_packages_at(cache.path()).unwrap();
        let compiler = cache.path().join("packages/lang/compiler.js");
        std::fs::remove_file(&compiler).unwrap();
        assert!(
            !cache_is_ready(cache.path()),
            "missing compiler must invalidate cache"
        );
        materialize_packages_at(cache.path()).unwrap();
        let expected = PACKAGES_LANG.get_file("compiler.js").unwrap().contents();
        assert_eq!(std::fs::read(&compiler).unwrap(), expected);
        let mut damaged = expected.to_vec();
        damaged[0] ^= 1;
        std::fs::write(&compiler, damaged).unwrap();
        assert!(
            !cache_is_ready(cache.path()),
            "damaged compiler must invalidate cache"
        );
        materialize_packages_at(cache.path()).unwrap();
        assert_eq!(std::fs::read(compiler).unwrap(), expected);
    }

    #[test]
    fn cache_readiness_requires_both_owned_dependency_files() {
        for (state, config, lock, expected) in [
            ("neither", false, false, false),
            ("config-only", true, false, false),
            ("lock-only", false, true, false),
            ("both", true, true, false),
        ] {
            let cache = owned_cache(config, lock);
            assert_eq!(
                cache_is_ready(cache.path()),
                expected,
                "{state} cache state"
            );
        }
    }

    #[test]
    fn concurrent_cold_cache_materialization_keeps_payload_intact() {
        let cache = TempDir::new().expect("create concurrent embedded-cache fixture");
        let root = cache.path().join("embedded");
        let start = std::sync::Barrier::new(16);
        std::thread::scope(|scope| {
            let workers: Vec<_> = (0..16)
                .map(|_| {
                    scope.spawn(|| {
                        start.wait();
                        materialize_packages_at(&root).expect("materialize shared cold cache");
                        assert!(cache_is_ready(&root));
                        let compiler = std::fs::read(root.join("packages/lang/compiler.js"))
                            .expect("read materialized compiler");
                        assert_eq!(
                            compiler,
                            PACKAGES_LANG.get_file("compiler.js").unwrap().contents()
                        );
                    })
                })
                .collect();
            for worker in workers {
                worker.join().expect("cache materialization worker");
            }
        });
    }

    #[test]
    fn stale_metadata_is_rematerialized_without_removing_siblings() {
        let cache = TempDir::new().unwrap();
        materialize_packages_at(cache.path()).unwrap();
        let package_dir = cache.path().join("packages/lang");
        let sentinel = cache.path().join("_embedded/.lykn-version");
        let sibling = cache.path().join("unrelated.txt");
        std::fs::write(package_dir.join("deno.lock"), b"stale lock").unwrap();
        std::fs::write(&sibling, b"preserve sibling").unwrap();

        assert!(!cache_is_ready(cache.path()));
        materialize_packages_at(cache.path()).unwrap();
        assert!(cache_is_ready(cache.path()));
        assert_eq!(std::fs::read(&sibling).unwrap(), b"preserve sibling");
        assert_eq!(
            std::fs::read_to_string(sentinel).unwrap().trim(),
            EMBEDDED_VERSION
        );
    }

    #[test]
    fn matching_metadata_is_a_current_cache_hit() {
        let cache = TempDir::new().unwrap();
        materialize_packages_at(cache.path()).unwrap();
        assert!(cache_is_ready(cache.path()));
        let compiler = cache.path().join("packages/lang/compiler.js");
        std::fs::File::open(&compiler)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH)
            .unwrap();
        materialize_packages_at(cache.path()).unwrap();
        assert_eq!(
            std::fs::metadata(compiler).unwrap().modified().unwrap(),
            std::time::UNIX_EPOCH
        );
    }
}
