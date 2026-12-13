//! Embedded packages/lang/ source for the Deno subprocess.
//!
//! DD-54: the subprocess uses filesystem imports (./packages/lang/reader.js etc.)
//! relative to its CWD. To make the lykn binary self-contained, packages/lang/
//! is embedded into the binary at compile time and materialized to a known
//! XDG-cache location at runtime.

use include_dir::{Dir, include_dir};
use std::path::{Path, PathBuf};

// Keep this payload inside the crate so `cargo publish --dry-run` verifies the
// same self-contained package that crates.io receives.
static PACKAGES_LANG: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/embedded/packages/lang");

pub const EMBEDDED_VERSION: &str = env!("CARGO_PKG_VERSION");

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
        .join(format!("{EMBEDDED_VERSION}-compiler-split"))
}

fn cache_is_ready(root: &Path) -> bool {
    let sentinel = root.join("_embedded").join(".lykn-version");
    let Ok(existing) = std::fs::read_to_string(sentinel) else {
        return false;
    };
    if existing.trim() != EMBEDDED_VERSION {
        return false;
    }

    let package_dir = root.join("packages").join("lang");
    package_dir.is_dir()
        && embedded_metadata_matches(&package_dir, "deno.json")
        && embedded_metadata_matches(&package_dir, "deno.lock")
}

fn embedded_metadata_matches(package_dir: &Path, filename: &str) -> bool {
    let Some(expected) = PACKAGES_LANG.get_file(filename).map(|file| file.contents()) else {
        return false;
    };
    std::fs::read(package_dir.join(filename)).is_ok_and(|actual| actual == expected)
}

pub fn materialize_packages() -> std::io::Result<PathBuf> {
    let root = embedded_cache_dir();
    materialize_packages_at(&root)?;
    Ok(root)
}

fn materialize_packages_at(root: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(root)?;
    // Serialize cold extraction across threads and CLI processes sharing a cache.
    let lock = std::fs::File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(root.join(".materialize.lock"))?;
    lock.lock()?;
    if cache_is_ready(root) {
        return Ok(());
    }

    let sentinel = root.join("_embedded").join(".lykn-version");
    let pkg_dir = root.join("packages").join("lang");
    let _ = std::fs::remove_dir_all(&pkg_dir);
    std::fs::create_dir_all(&pkg_dir)?;
    PACKAGES_LANG.extract(&pkg_dir)?;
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
    fn cache_readiness_requires_both_owned_dependency_files() {
        for (state, config, lock, expected) in [
            ("neither", false, false, false),
            ("config-only", true, false, false),
            ("lock-only", false, true, false),
            ("both", true, true, true),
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
        let cache = owned_cache(true, true);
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
        let cache = owned_cache(true, true);
        assert!(cache_is_ready(cache.path()));
        let package_dir = cache.path().join("packages/lang");
        assert!(embedded_metadata_matches(&package_dir, "deno.json"));
        assert!(embedded_metadata_matches(&package_dir, "deno.lock"));
    }
}
