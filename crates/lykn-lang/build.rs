mod build_support;

use sha2::{Digest, Sha256};
use std::path::Path;

fn difference(source: &build_support::Tree, embedded: &build_support::Tree) -> Option<String> {
    for (path, bytes) in source {
        match embedded.get(path) {
            None => return Some(format!("missing {}", path.display())),
            Some(other) if other != bytes => return Some(format!("different {}", path.display())),
            _ => {}
        }
    }
    embedded
        .keys()
        .find(|path| !source.contains_key(*path))
        .map(|path| format!("extra {}", path.display()))
}

fn main() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let embedded = manifest.join("embedded/packages/lang");
    println!("cargo:rerun-if-changed={}", embedded.display());
    println!("cargo:rerun-if-changed=build_support.rs");
    let payload = build_support::tree(&embedded).expect("read embedded compiler tree");

    // A packaged crate has no workspace source tree. Its normalized manifest
    // is outside crates/lykn-lang, so it needs only the bundled payload.
    let workspace = manifest.parent().and_then(Path::parent);
    if manifest.file_name().is_some_and(|name| name == "lykn-lang")
        && manifest
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|name| name == "crates")
        && let Some(workspace) = workspace
    {
        let source = workspace.join("packages/lang");
        println!("cargo:rerun-if-changed={}", source.display());
        let canonical = build_support::tree(&source)
            .expect("read packages/lang; restore the workspace compiler tree");
        if let Some(diff) = difference(&canonical, &payload) {
            panic!("embedded compiler {diff}; run make refresh-embedded-compiler");
        }
    }

    let mut digest = Sha256::new();
    for (path, bytes) in payload {
        let name = path
            .to_str()
            .expect("compiler paths must be UTF-8")
            .replace('\\', "/");
        digest.update((name.len() as u64).to_be_bytes());
        digest.update(name.as_bytes());
        digest.update((bytes.len() as u64).to_be_bytes());
        digest.update(&bytes);
    }
    println!(
        "cargo:rustc-env=LYKN_EMBEDDED_DIGEST={:x}",
        digest.finalize()
    );
}
