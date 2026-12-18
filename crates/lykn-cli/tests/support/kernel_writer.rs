use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

pub fn prepare_public_kernel_writer(root: &Path, directory: &Path, driver: &Path) -> PathBuf {
    let manifest: Value = serde_json::from_slice(
        &std::fs::read(root.join("packages/lang/deno.json")).expect("read compiler manifest"),
    )
    .expect("parse compiler manifest");
    let specifier = manifest["imports"]["astring"]
        .as_str()
        .expect("compiler declares astring");
    let root_lock: Value = serde_json::from_slice(
        &std::fs::read(root.join("deno.lock")).expect("read repository lock"),
    )
    .expect("parse repository lock");
    let version = root_lock["specifiers"][specifier]
        .as_str()
        .expect("astring resolution in repository lock");
    let package = format!("astring@{version}");
    let entry = &root_lock["npm"][&package];
    assert!(
        entry["integrity"].is_string(),
        "astring integrity in repository lock"
    );

    // The standalone writer imports astring, without workspace development tools.
    let config = directory.join("deno.json");
    let lock = json!({
        "version": root_lock["version"],
        "specifiers": { (specifier): version },
        "npm": { (package): entry },
        "workspace": { "dependencies": [specifier] },
    });
    std::fs::write(
        &config,
        serde_json::to_vec(&json!({ "imports": { "astring": specifier } }))
            .expect("serialize writer import map"),
    )
    .expect("write standalone writer config");
    std::fs::write(
        directory.join("deno.lock"),
        serde_json::to_vec(&lock).expect("serialize standalone writer lock"),
    )
    .expect("write standalone writer lock");
    let prepared = Command::new("deno")
        .current_dir(directory)
        .args(["cache", "--frozen", "--config"])
        .arg(&config)
        .arg(driver)
        .output()
        .expect("prepare public writer dependencies");
    assert!(
        prepared.status.success(),
        "prepare public writer dependencies: {}",
        String::from_utf8_lossy(&prepared.stderr)
    );
    config
}
