//! Process coverage for a locally seeded, integrity-bound package generation.

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn copy_tree(source: &Path, destination: &Path) -> std::io::Result<()> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let name = entry.file_name();
        if matches!(name.to_str(), Some("target" | ".git" | "node_modules")) {
            continue;
        }
        let source_path = entry.path();
        let destination_path = destination.join(name);
        let kind = fs::symlink_metadata(&source_path)?.file_type();
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            copy_tree(&source_path, &destination_path)?;
        } else if kind.is_file() {
            if let Some(parent) = destination_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(source_path, destination_path)?;
        }
    }
    Ok(())
}

fn collect_files(
    root: &Path,
    current: &Path,
    files: &mut Vec<(String, Vec<u8>)>,
) -> std::io::Result<()> {
    for entry in fs::read_dir(current)? {
        let entry = entry?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path)?;
        if metadata.file_type().is_symlink() {
            panic!("staged package contains a symlink: {}", path.display());
        }
        if metadata.is_dir() {
            collect_files(root, &path, files)?;
        } else if metadata.is_file() {
            let relative = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            files.push((relative, fs::read(path)?));
        }
    }
    Ok(())
}

fn sha(bytes: &[u8]) -> String {
    format!("sha256-{:x}", Sha256::digest(bytes))
}

fn run_lykn(binary: &Path, root: &Path, args: &[&str]) -> std::process::Output {
    Command::new(binary)
        .args(args)
        .current_dir(root)
        .output()
        .unwrap_or_else(|error| panic!("cannot run lykn: {error}"))
}

#[test]
fn offline_package_command_uses_verified_cache_context_argv_and_numeric_status() {
    let temp_base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/lykn/arc02-s02/process-fixtures");
    fs::create_dir_all(&temp_base).unwrap();
    let temp = tempfile::tempdir_in(&temp_base).unwrap().keep();
    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let workspace = workspace.canonicalize().unwrap();
    let provider_source = workspace.join("examples/plugins/package-provider");
    let provider = temp.join("provider");
    copy_tree(&provider_source, &provider).unwrap();
    let binary = PathBuf::from(env!("CARGO_BIN_EXE_lykn"))
        .canonicalize()
        .unwrap();
    let dist = run_lykn(&binary, &provider, &["dist"]);
    assert!(
        dist.status.success(),
        "lykn dist failed: {}",
        String::from_utf8_lossy(&dist.stderr)
    );

    let staged = provider.join("target/lykn/dist/plugin-fixture");
    let staged_config_path = staged.join("deno.json");
    let mut package_config: Value =
        serde_json::from_slice(&fs::read(&staged_config_path).unwrap()).unwrap();
    package_config["permissions"] = json!({"default":"inherit","allow":["env","net","read"]});
    package_config["tasks"] = json!({"start":"must-not-run"});
    fs::write(
        &staged_config_path,
        serde_json::to_vec_pretty(&package_config).unwrap(),
    )
    .unwrap();
    let exports = package_config.get("exports").unwrap().clone();
    let entry_target = exports.get("./cli").unwrap().as_str().unwrap();
    assert!(entry_target.ends_with(".js"));
    let mut files = Vec::new();
    collect_files(&staged, &staged, &mut files).unwrap();
    let manifest = files
        .iter()
        .map(|(path, bytes)| {
            (
                format!("/{path}"),
                json!({"size": bytes.len(), "checksum": sha(bytes)}),
            )
        })
        .collect::<serde_json::Map<_, _>>();
    let raw_metadata =
        serde_json::to_vec(&json!({"exports": exports, "manifest": manifest})).unwrap();
    let integrity = sha(&raw_metadata);

    let consumer = temp.join("consumer");
    let package_root = consumer
        .join("target/lykn/plugins/packages/lykn/plugin-fixture/0.1.0")
        .join(integrity.trim_start_matches("sha256-"));
    let files_root = package_root.join("files");
    fs::create_dir_all(&files_root).unwrap();
    fs::write(package_root.join("version_meta.json"), &raw_metadata).unwrap();
    for (path, bytes) in &files {
        let destination = files_root.join(path);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::write(destination, bytes).unwrap();
    }

    let imports: Value = package_config
        .get("imports")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let runtime_dir = consumer.join("target/lykn/plugins/runtime-inputs");
    fs::create_dir_all(&runtime_dir).unwrap();
    let import_map = runtime_dir.join("imports.json");
    fs::write(
        &import_map,
        serde_json::to_vec(&json!({"imports": imports})).unwrap(),
    )
    .unwrap();
    let deno_dir = consumer.join("target/lykn/plugins/deno-cache");
    let deno_lock = runtime_dir.join("test-deno.lock");
    let entrypoint = files_root.join(entry_target.strip_prefix("./").unwrap());
    let graph = Command::new("deno")
        .args([
            "install",
            "--entrypoint",
            "--no-config",
            "--no-prompt",
            "--node-modules-dir=none",
        ])
        .arg(format!("--lock={}", deno_lock.display()))
        .arg(format!("--import-map={}", import_map.display()))
        .arg(&entrypoint)
        .env("DENO_DIR", &deno_dir)
        .env("DENO_NO_PACKAGE_JSON", "1")
        .current_dir(&consumer)
        .output()
        .unwrap();
    assert!(
        graph.status.success(),
        "native local graph install failed: {}",
        String::from_utf8_lossy(&graph.stderr)
    );
    let graph_lock: Value = serde_json::from_slice(&fs::read(&deno_lock).unwrap()).unwrap();

    let context_read = format!("--allow-read={}", files_root.display());
    let project = json!({
        "imports": {"plugin-fixture": "jsr:@lykn/plugin-fixture@0.1.0"},
        "lykn": {"plugins": {"version": 1, "commands": [{
            "name": "fixture-tool",
            "summary": "Run the package fixture",
            "provider": {
                "kind": "package",
                "dependency": "plugin-fixture",
                "entrypoint": "./cli",
                "runtimeArgs": [context_read, "--allow-env=LYKN,LYKN_PLUGIN_CONTEXT"]
            }
        }]}}
    });
    fs::create_dir_all(&consumer).unwrap();
    fs::create_dir_all(consumer.join("nested")).unwrap();
    let project_bytes = serde_json::to_vec_pretty(&project).unwrap();
    fs::write(consumer.join("project.json"), &project_bytes).unwrap();
    let consumer_source = consumer.join("packages/consumer/main.lykn");
    fs::create_dir_all(consumer_source.parent().unwrap()).unwrap();
    fs::write(&consumer_source, b"(this is deliberately invalid Lykn").unwrap();

    let catalogue = temp.join("catalogue-only");
    fs::create_dir_all(&catalogue).unwrap();
    fs::write(catalogue.join("project.json"), &project_bytes).unwrap();
    fs::write(catalogue.join("deno.json"), b"not valid json").unwrap();
    let listing = run_lykn(&binary, &catalogue, &["plugin", "list"]);
    assert!(
        listing.status.success(),
        "metadata-only list failed: {}",
        String::from_utf8_lossy(&listing.stderr)
    );
    assert!(String::from_utf8_lossy(&listing.stdout).contains("fixture-tool"));
    assert!(!catalogue.join("target").exists());
    assert!(!catalogue.join("lykn.plugins.lock.json").exists());

    let lock = json!({
        "version": 1,
        "packages": {
            "plugin-fixture": {
                "specifier": "jsr:@lykn/plugin-fixture@0.1.0",
                "integrity": integrity,
                "entrypoints": ["./cli"],
                "denoLock": graph_lock
            }
        }
    });
    let tool_lock_bytes = serde_json::to_vec_pretty(&lock).unwrap();
    fs::write(consumer.join("lykn.plugins.lock.json"), &tool_lock_bytes).unwrap();

    let prepare = run_lykn(
        &binary,
        &consumer,
        &["plugin", "prepare", "--offline", "fixture-tool"],
    );
    assert!(
        prepare.status.success(),
        "offline prepare failed: {}",
        String::from_utf8_lossy(&prepare.stderr)
    );
    assert!(!consumer.join("target/lykn/build/consumer/main.js").exists());
    assert_eq!(
        fs::read(consumer.join("lykn.plugins.lock.json")).unwrap(),
        tool_lock_bytes
    );

    let inspect = run_lykn(
        &binary,
        &consumer.join("nested"),
        &["fixture-tool", "inspect", "--frozen=false"],
    );
    assert!(
        inspect.status.success(),
        "package command failed: {}",
        String::from_utf8_lossy(&inspect.stderr)
    );
    let stdout = String::from_utf8(inspect.stdout).unwrap();
    let expected_cwd = consumer.canonicalize().unwrap();
    let expected_invocation_cwd = consumer.join("nested").canonicalize().unwrap();
    assert!(
        stdout.contains(&format!("cwd={}", expected_cwd.display())),
        "expected={:?}; stdout={stdout:?}; stderr={:?}",
        expected_cwd.display().to_string(),
        String::from_utf8_lossy(&inspect.stderr)
    );
    assert!(stdout.contains(&format!("lykn={}", binary.display())));
    assert!(stdout.contains("args=[\"inspect\",\"--frozen=false\"]"));
    let context_line = stdout
        .lines()
        .find(|line| line.starts_with("context="))
        .unwrap();
    let context: Value =
        serde_json::from_str(context_line.strip_prefix("context=").unwrap()).unwrap();
    assert_eq!(
        context,
        json!({
            "version": 1,
            "command": "fixture-tool",
            "projectRoot": expected_cwd,
            "invocationCwd": expected_invocation_cwd,
            "lyknExecutable": binary
        })
    );

    let mut restricted = project.clone();
    restricted["lykn"]["plugins"]["commands"][0]["provider"]["runtimeArgs"] = json!([context_read]);
    fs::write(
        consumer.join("project.json"),
        serde_json::to_vec_pretty(&restricted).unwrap(),
    )
    .unwrap();
    fs::write(
        consumer.join("deno.json"),
        br#"{"permissions":{"allow":["env"]},"imports":{"path-util":"npm:wrong@9.9.9"}}"#,
    )
    .unwrap();
    fs::write(
        consumer.join("package.json"),
        br#"{"dependencies":{"path-util":"npm:wrong@9.9.9"}}"#,
    )
    .unwrap();
    let denied_env = run_lykn(&binary, &consumer, &["fixture-tool", "inspect"]);
    assert_eq!(denied_env.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&denied_env.stderr).contains("Requires env access"));
    fs::write(consumer.join("project.json"), &project_bytes).unwrap();
    fs::remove_file(consumer.join("deno.json")).unwrap();
    fs::remove_file(consumer.join("package.json")).unwrap();

    let greeting = run_lykn(&binary, &consumer, &["fixture-tool", "Ada"]);
    assert!(
        greeting.status.success(),
        "asset greeting failed: {}",
        String::from_utf8_lossy(&greeting.stderr)
    );
    assert!(String::from_utf8_lossy(&greeting.stdout).contains("Hello, Ada!"));

    let exit = run_lykn(&binary, &consumer, &["fixture-tool", "exit17"]);
    assert_eq!(exit.status.code(), Some(17));

    let mut echo = Command::new(&binary)
        .args(["fixture-tool", "echo"])
        .current_dir(&consumer)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    echo.stdin
        .take()
        .unwrap()
        .write_all(b"stream fixture\n")
        .unwrap();
    drop(echo.stdin.take());
    let echo = echo.wait_with_output().unwrap();
    assert!(
        echo.status.success(),
        "stdin echo failed: {}",
        String::from_utf8_lossy(&echo.stderr)
    );
    assert_eq!(echo.stdout, b"stream fixture\n");

    fs::remove_dir_all(&package_root).unwrap();
    let missing = run_lykn(&binary, &consumer, &["fixture-tool", "Ada"]);
    assert_eq!(missing.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("prepared package is missing"));
    assert!(
        !package_root.exists(),
        "invocation created an empty final generation"
    );
    assert_eq!(
        fs::read(consumer.join("lykn.plugins.lock.json")).unwrap(),
        tool_lock_bytes
    );
    fs::create_dir_all(&files_root).unwrap();
    fs::write(package_root.join("version_meta.json"), &raw_metadata).unwrap();
    for (path, bytes) in &files {
        let destination = files_root.join(path);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::write(destination, bytes).unwrap();
    }

    let original_cli = fs::read(&entrypoint).unwrap();
    fs::write(&entrypoint, b"tampered").unwrap();
    let corrupt = run_lykn(
        &binary,
        &consumer,
        &["plugin", "prepare", "--offline", "fixture-tool"],
    );
    assert_eq!(corrupt.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&corrupt.stderr).contains("failed native verification"));
    assert_eq!(
        fs::read(consumer.join("lykn.plugins.lock.json")).unwrap(),
        tool_lock_bytes
    );
    fs::write(&entrypoint, original_cli).unwrap();
    fs::remove_dir_all(temp).unwrap();
}
