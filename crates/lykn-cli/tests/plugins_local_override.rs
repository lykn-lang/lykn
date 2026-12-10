//! Actual-binary coverage for consumer-owned local package overrides.

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn copy_tree(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        if matches!(name.to_str(), Some("target" | ".git" | "node_modules")) {
            continue;
        }
        let from = entry.path();
        let to = destination.join(name);
        let metadata = fs::symlink_metadata(&from).unwrap();
        if metadata.file_type().is_symlink() {
            continue;
        }
        if metadata.is_dir() {
            copy_tree(&from, &to);
        } else if metadata.is_file() {
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::copy(from, to).unwrap();
        }
    }
}

fn binary() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_lykn"))
        .canonicalize()
        .expect("Cargo supplies the lykn binary")
}

fn run(binary: &Path, cwd: &Path, args: &[&str]) -> Output {
    Command::new(binary)
        .args(args)
        .current_dir(cwd)
        .output()
        .unwrap_or_else(|error| panic!("cannot run lykn: {error}"))
}

fn write_json(path: &Path, value: &Value) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}

fn consumer_project() -> Value {
    json!({
        "workspace": ["./packages/consumer"],
        "imports": {"local-tool": "jsr:@example/local-tool@0.1.0"},
        "lykn": {"plugins": {"version": 1, "commands": [{
            "name": "local-tool",
            "summary": "Run a local source override",
            "provider": {
                "kind": "package",
                "dependency": "local-tool",
                "entrypoint": ".",
                "runtimeArgs": ["--allow-env=LYKN,LYKN_PLUGIN_CONTEXT"]
            }
        }]}}
    })
}

fn package_consumer_project(runtime_args: &[&str]) -> Value {
    json!({
        "workspace": ["./packages/consumer"],
        "imports": {"plugin-fixture": "jsr:@lykn/plugin-fixture@0.1.0"},
        "lykn": {"plugins": {"version": 1, "commands": [{
            "name": "fixture-tool",
            "summary": "Run a local source override",
            "provider": {
                "kind": "package",
                "dependency": "plugin-fixture",
                "entrypoint": "./cli",
                "runtimeArgs": runtime_args
            }
        }]}}
    })
}

fn make_provider(root: &Path, source: &str) {
    write_json(
        &root.join("project.json"),
        &json!({"workspace": ["./packages/local-tool"]}),
    );
    write_json(
        &root.join("packages/local-tool/deno.json"),
        &json!({
            "name": "@example/local-tool",
            "version": "0.2.0",
            "exports": {".": "./main.lykn"},
            "lykn": {"kind": "tooling", "plugin": {
                "version": 1,
                "entrypoints": ["."],
                "assets": []
            }}
        }),
    );
    fs::write(root.join("packages/local-tool/main.lykn"), source).unwrap();
}

fn make_asset_provider(root: &Path) {
    make_provider(
        root,
        "(bind asset-url (new URL \"./message.txt\" import:meta:url))\n\
         (async (func main :args () :returns :void :body\n\
           (bind message (await (Deno:readTextFile asset-url)))\n\
           (console:log message)))\n\
         (await (main))\n",
    );
    let config_path = root.join("packages/local-tool/deno.json");
    let mut config: Value = serde_json::from_slice(&fs::read(&config_path).unwrap()).unwrap();
    config["lykn"]["plugin"]["assets"] = json!(["message.txt"]);
    fs::write(&config_path, serde_json::to_vec_pretty(&config).unwrap()).unwrap();
    fs::write(
        root.join("packages/local-tool/message.txt"),
        b"LOCAL_ASSET\n",
    )
    .unwrap();
}

#[test]
fn link_runs_matching_source_without_remote_lock_then_unlink_removes_only_selection() {
    let temp_base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/lykn/arc02-s03/local-fixtures");
    fs::create_dir_all(&temp_base).unwrap();
    let temp = tempfile::tempdir_in(&temp_base).unwrap();
    let root = temp.path();
    let consumer = root.join("consumer");
    let nested = consumer.join("packages/consumer/nested");
    let provider = root.join("provider");
    fs::create_dir_all(&nested).unwrap();
    write_json(&consumer.join("project.json"), &consumer_project());
    fs::write(consumer.join(".gitignore"), b"target\n# keep these bytes").unwrap();
    make_provider(&provider, "(console:log \"LOCAL_OVERRIDE\")\n");

    let binary = binary();
    let link = run(
        &binary,
        &nested,
        &["plugin", "link", "local-tool", "../../../../provider"],
    );
    assert!(
        link.status.success(),
        "link failed: {}",
        String::from_utf8_lossy(&link.stderr)
    );

    let state_path = consumer.join("lykn.plugins.local.json");
    let state: Value = serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
    assert_eq!(state["version"], 1);
    assert_eq!(
        state["commands"]["local-tool"]["project"],
        provider.canonicalize().unwrap().to_str().unwrap()
    );
    assert!(state["commands"]["local-tool"].get("runtimeArgs").is_none());
    assert_eq!(
        fs::read(consumer.join(".gitignore")).unwrap(),
        b"target\n# keep these bytes\n/lykn.plugins.local.json\n"
    );
    assert!(!consumer.join("lykn.plugins.lock.json").exists());
    assert!(!provider.join("target/lykn/build").exists());

    let invocation = run(&binary, &consumer, &["local-tool", "Ada"]);
    assert!(
        invocation.status.success(),
        "local invocation failed: {}",
        String::from_utf8_lossy(&invocation.stderr)
    );
    assert!(String::from_utf8_lossy(&invocation.stdout).contains("LOCAL_OVERRIDE"));

    let source_path = provider.join("packages/local-tool/main.lykn");
    fs::write(&source_path, b"(this is invalid Lykn\n").unwrap();
    let failed_build = run(&binary, &consumer, &["local-tool"]);
    assert_eq!(failed_build.status.code(), Some(1));
    assert!(
        !String::from_utf8_lossy(&failed_build.stdout).contains("LOCAL_OVERRIDE"),
        "a failed source build ran stale output"
    );
    fs::write(&source_path, "(console:log \"LOCAL_OVERRIDE\")\n").unwrap();
    let restored = run(&binary, &consumer, &["local-tool"]);
    assert!(restored.status.success());
    assert!(String::from_utf8_lossy(&restored.stdout).contains("LOCAL_OVERRIDE"));

    let unlink = run(&binary, &consumer, &["plugin", "unlink", "local-tool"]);
    assert!(
        unlink.status.success(),
        "unlink failed: {}",
        String::from_utf8_lossy(&unlink.stderr)
    );
    let state: Value = serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
    assert_eq!(state, json!({"version": 1, "commands": {}}));
    assert!(!consumer.join("lykn.plugins.lock.json").exists());
}

#[test]
fn malformed_local_state_is_not_hidden_by_metadata_only_catalogue() {
    let temp_base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/lykn/arc02-s03/local-fixtures");
    fs::create_dir_all(&temp_base).unwrap();
    let temp = tempfile::tempdir_in(&temp_base).unwrap();
    let consumer = temp.path().join("consumer");
    fs::create_dir_all(&consumer).unwrap();
    write_json(&consumer.join("project.json"), &consumer_project());
    fs::write(consumer.join("lykn.plugins.local.json"), b"not json").unwrap();

    let binary = binary();
    let listing = run(&binary, &consumer, &["plugin", "list"]);
    assert!(listing.status.success());
    assert!(String::from_utf8_lossy(&listing.stdout).contains("local-tool"));
    assert!(listing.stderr.is_empty());
    let help = run(&binary, &consumer, &["--help"]);
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("local-tool"));
    assert!(help.stderr.is_empty());

    let selected = run(&binary, &consumer, &["local-tool"]);
    assert_eq!(selected.status.code(), Some(2));
    let error = String::from_utf8_lossy(&selected.stderr);
    assert!(error.contains("local-tool"), "unexpected error: {error}");
    assert!(error.contains("malformed"), "unexpected error: {error}");
    assert!(!consumer.join("target/lykn/plugins/deno-cache").exists());

    fs::write(
        consumer.join("lykn.plugins.local.json"),
        br#"{"version":1,"commands":{"local-tool":{"project":"/tmp/provider"},"local-tool":{"project":"/tmp/other"}}}"#,
    )
    .unwrap();
    let duplicate = run(&binary, &consumer, &["local-tool"]);
    assert_eq!(duplicate.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&duplicate.stderr).contains("duplicate local command key"));

    fs::write(
        consumer.join("lykn.plugins.local.json"),
        br#"{"version":1,"commands":{},"unexpected":true}"#,
    )
    .unwrap();
    let unknown_field = run(&binary, &consumer, &["local-tool"]);
    assert_eq!(unknown_field.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&unknown_field.stderr).contains("unknown field"));
}

#[test]
fn invalid_link_and_absent_unlink_do_not_create_local_state() {
    let temp_base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/lykn/arc02-s03/local-fixtures");
    fs::create_dir_all(&temp_base).unwrap();
    let temp = tempfile::tempdir_in(&temp_base).unwrap();
    let consumer = temp.path().join("consumer");
    let provider = temp.path().join("provider");
    fs::create_dir_all(&consumer).unwrap();
    write_json(&consumer.join("project.json"), &consumer_project());
    fs::write(consumer.join(".gitignore"), b"target\nkeep\n").unwrap();
    make_provider(&provider, "(console:log \"LOCAL_OVERRIDE\")\n");

    let binary = binary();
    let link = run(
        &binary,
        &consumer,
        &["plugin", "link", "missing-command", "../provider"],
    );
    assert_eq!(link.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&link.stderr).contains("missing-command"));
    assert!(!consumer.join("lykn.plugins.local.json").exists());

    let weak = run(
        &binary,
        &consumer,
        &[
            "plugin",
            "link",
            "local-tool",
            provider.to_str().unwrap(),
            "--runtime-arg=--frozen=false",
        ],
    );
    assert_eq!(weak.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&weak.stderr).contains("--frozen=false"));
    assert!(!consumer.join("lykn.plugins.local.json").exists());
    assert_eq!(
        fs::read(consumer.join(".gitignore")).unwrap(),
        b"target\nkeep\n"
    );

    let unlink = run(&binary, &consumer, &["plugin", "unlink", "local-tool"]);
    assert!(unlink.status.success());
    assert!(!consumer.join("lykn.plugins.local.json").exists());
}

#[test]
fn unlink_can_remove_a_structurally_valid_orphan_with_unusable_arguments() {
    let temp_base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/lykn/arc02-s03/local-fixtures");
    fs::create_dir_all(&temp_base).unwrap();
    let temp = tempfile::tempdir_in(&temp_base).unwrap();
    let consumer = temp.path().join("consumer");
    fs::create_dir_all(&consumer).unwrap();
    write_json(&consumer.join("project.json"), &consumer_project());
    let state_path = consumer.join("lykn.plugins.local.json");
    write_json(
        &state_path,
        &json!({
            "version": 1,
            "commands": {"removed-command": {
                "project": "/missing/provider",
                "runtimeArgs": ["--frozen=false"]
            }}
        }),
    );

    let binary = binary();
    let unlink = run(&binary, &consumer, &["plugin", "unlink", "removed-command"]);
    assert!(
        unlink.status.success(),
        "orphan unlink failed: {}",
        String::from_utf8_lossy(&unlink.stderr)
    );
    let state: Value = serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
    assert_eq!(state, json!({"version": 1, "commands": {}}));
}

#[test]
fn git_tracking_blocks_selected_use_and_unlink_without_changing_state() {
    let temp_base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/lykn/arc02-s03/local-fixtures");
    fs::create_dir_all(&temp_base).unwrap();
    let temp = tempfile::tempdir_in(&temp_base).unwrap();
    let root = temp.path();
    let consumer = root.join("consumer");
    let provider = root.join("provider");
    fs::create_dir_all(&consumer).unwrap();
    write_json(&consumer.join("project.json"), &consumer_project());
    fs::write(consumer.join(".gitignore"), b"target\n").unwrap();
    make_provider(&provider, "(console:log \"LOCAL_OVERRIDE\")\n");
    let init = Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(&consumer)
        .output()
        .unwrap();
    assert!(init.status.success());

    let state_path = consumer.join("lykn.plugins.local.json");
    write_json(
        &state_path,
        &json!({
            "version": 1,
            "commands": {"local-tool": {
                "project": provider.canonicalize().unwrap().to_str().unwrap()
            }}
        }),
    );
    let add = Command::new("git")
        .args(["add", "--", "lykn.plugins.local.json"])
        .current_dir(&consumer)
        .output()
        .unwrap();
    assert!(add.status.success());
    let original_state = fs::read(&state_path).unwrap();
    let original_ignore = fs::read(consumer.join(".gitignore")).unwrap();

    let binary = binary();
    let link = run(
        &binary,
        &consumer,
        &["plugin", "link", "local-tool", provider.to_str().unwrap()],
    );
    assert_eq!(link.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&link.stderr).contains("tracked by Git"));

    let selected = run(&binary, &consumer, &["local-tool"]);
    assert_eq!(selected.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&selected.stderr).contains("tracked by Git"));
    let unlink = run(&binary, &consumer, &["plugin", "unlink", "local-tool"]);
    assert_eq!(unlink.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&unlink.stderr).contains("tracked by Git"));
    assert_eq!(fs::read(&state_path).unwrap(), original_state);
    assert_eq!(
        fs::read(consumer.join(".gitignore")).unwrap(),
        original_ignore
    );
}

#[test]
fn runtime_arguments_replace_inherited_permissions_and_omission_resets_them() {
    let temp_base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/lykn/arc02-s03/local-fixtures");
    fs::create_dir_all(&temp_base).unwrap();
    let temp = tempfile::tempdir_in(&temp_base).unwrap();
    let consumer = temp.path().join("consumer");
    let provider = temp.path().join("provider");
    fs::create_dir_all(&consumer).unwrap();
    write_json(&consumer.join("project.json"), &consumer_project());
    make_asset_provider(&provider);
    let binary = binary();

    let link = run(
        &binary,
        &consumer,
        &["plugin", "link", "local-tool", provider.to_str().unwrap()],
    );
    assert!(link.status.success());
    let denied = run(&binary, &consumer, &["local-tool"]);
    assert_eq!(denied.status.code(), Some(1));
    let diagnostic = String::from_utf8_lossy(&denied.stderr);
    assert!(
        diagnostic.contains("NotCapable"),
        "unexpected error: {diagnostic}"
    );

    let asset_path = provider.join("target/lykn/build/local-tool/message.txt");
    let allow = format!("--runtime-arg=--allow-read={}", asset_path.display());
    let relink = run(
        &binary,
        &consumer,
        &[
            "plugin",
            "link",
            "local-tool",
            provider.to_str().unwrap(),
            &allow,
        ],
    );
    assert!(
        relink.status.success(),
        "relink failed: {}",
        String::from_utf8_lossy(&relink.stderr)
    );
    let allowed = run(&binary, &consumer, &["local-tool"]);
    assert!(
        allowed.status.success(),
        "explicit asset grant failed: {}",
        String::from_utf8_lossy(&allowed.stderr)
    );
    assert!(String::from_utf8_lossy(&allowed.stdout).contains("LOCAL_ASSET"));

    let reset = run(
        &binary,
        &consumer,
        &["plugin", "link", "local-tool", provider.to_str().unwrap()],
    );
    assert!(reset.status.success());
    let denied_again = run(&binary, &consumer, &["local-tool"]);
    assert_eq!(denied_again.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&denied_again.stderr).contains("NotCapable"));
}

#[test]
fn mismatching_provider_identity_fails_before_ignore_or_state_writes() {
    let temp_base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/lykn/arc02-s03/local-fixtures");
    fs::create_dir_all(&temp_base).unwrap();
    let temp = tempfile::tempdir_in(&temp_base).unwrap();
    let consumer = temp.path().join("consumer");
    let provider = temp.path().join("provider");
    fs::create_dir_all(&consumer).unwrap();
    write_json(&consumer.join("project.json"), &consumer_project());
    fs::write(consumer.join(".gitignore"), b"target\nkeep bytes\n").unwrap();
    make_provider(&provider, "(console:log \"LOCAL_OVERRIDE\")\n");
    let config_path = provider.join("packages/local-tool/deno.json");
    let mut config: Value = serde_json::from_slice(&fs::read(&config_path).unwrap()).unwrap();
    config["name"] = json!("@example/different-tool");
    fs::write(&config_path, serde_json::to_vec_pretty(&config).unwrap()).unwrap();

    let binary = binary();
    let link = run(
        &binary,
        &consumer,
        &["plugin", "link", "local-tool", provider.to_str().unwrap()],
    );
    assert_eq!(link.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&link.stderr).contains("@example/local-tool"));
    assert!(!consumer.join("lykn.plugins.local.json").exists());
    assert_eq!(
        fs::read(consumer.join(".gitignore")).unwrap(),
        b"target\nkeep bytes\n"
    );
}

#[test]
fn frozen_and_cached_only_registration_flags_reach_local_provider_runtime() {
    let temp_base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/lykn/arc02-s03/local-fixtures");
    fs::create_dir_all(&temp_base).unwrap();
    let temp = tempfile::tempdir_in(&temp_base).unwrap();
    let provider = temp.path().join("provider");
    let consumer = temp.path().join("consumer");
    let provider_source =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/plugins/package-provider");
    copy_tree(&provider_source, &provider);
    fs::create_dir_all(&consumer).unwrap();
    write_json(
        &consumer.join("project.json"),
        &package_consumer_project(&[
            "--allow-read=../provider/target/lykn/build/plugin-fixture/templates",
            "--cached-only",
            "--frozen=true",
        ]),
    );
    fs::write(consumer.join(".gitignore"), b"/target/\n").unwrap();
    let binary = binary();
    let link = run(
        &binary,
        &consumer,
        &["plugin", "link", "fixture-tool", "../provider"],
    );
    assert!(
        link.status.success(),
        "link failed: {}",
        String::from_utf8_lossy(&link.stderr)
    );

    let valid_lock = fs::read(provider.join("deno.lock")).unwrap();
    let first = run(&binary, &consumer, &["fixture-tool", "Ada"]);
    assert!(
        first.status.success(),
        "cached frozen source run failed: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert!(String::from_utf8_lossy(&first.stdout).contains("Hello, Ada!"));

    let contradictory_lock =
        br#"{"version":"5","specifiers":{},"jsr":{},"workspace":{"dependencies":[]}}
"#;
    fs::write(provider.join("deno.lock"), contradictory_lock).unwrap();
    let frozen = run(&binary, &consumer, &["fixture-tool", "Ada"]);
    assert_eq!(frozen.status.code(), Some(1));
    let diagnostic = String::from_utf8_lossy(&frozen.stderr);
    assert!(
        diagnostic.contains("lock") || diagnostic.contains("frozen"),
        "expected the provider's frozen lock to reject the missing graph: {diagnostic}"
    );
    assert!(!String::from_utf8_lossy(&frozen.stdout).contains("Hello, Ada!"));
    assert_eq!(
        fs::read(provider.join("deno.lock")).unwrap(),
        contradictory_lock
    );

    fs::write(provider.join("deno.lock"), valid_lock).unwrap();
    let recovered = run(&binary, &consumer, &["fixture-tool", "Ada"]);
    assert!(
        recovered.status.success(),
        "restored provider lock did not recover: {}",
        String::from_utf8_lossy(&recovered.stderr)
    );
    assert!(String::from_utf8_lossy(&recovered.stdout).contains("Hello, Ada!"));
}

#[test]
fn cached_only_blocks_an_unavailable_provider_module_at_runtime() {
    let temp_base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/lykn/arc02-s03/local-fixtures");
    fs::create_dir_all(&temp_base).unwrap();
    let temp = tempfile::tempdir_in(&temp_base).unwrap();
    let provider = temp.path().join("provider");
    let consumer = temp.path().join("consumer");
    let provider_source =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/plugins/package-provider");
    copy_tree(&provider_source, &provider);
    let provider_project = provider.join("project.json");
    let mut project: Value = serde_json::from_slice(&fs::read(&provider_project).unwrap()).unwrap();
    project["imports"]["path-util"] = json!("jsr:@example/lykn-s03-not-cached@1.0.0");
    write_json(&provider_project, &project);

    fs::create_dir_all(&consumer).unwrap();
    write_json(
        &consumer.join("project.json"),
        &package_consumer_project(&[
            "--allow-read=../provider/target/lykn/build/plugin-fixture/templates",
            "--cached-only",
        ]),
    );
    fs::write(consumer.join(".gitignore"), b"/target/\n").unwrap();
    let binary = binary();
    let link = run(
        &binary,
        &consumer,
        &["plugin", "link", "fixture-tool", "../provider"],
    );
    assert!(
        link.status.success(),
        "link failed: {}",
        String::from_utf8_lossy(&link.stderr)
    );

    let invocation = run(&binary, &consumer, &["fixture-tool", "Ada"]);
    assert_eq!(invocation.status.code(), Some(1));
    let diagnostic = String::from_utf8_lossy(&invocation.stderr);
    assert!(
        diagnostic.contains("cache") || diagnostic.contains("cached"),
        "expected cached-only module rejection, got: {diagnostic}"
    );
    assert!(!String::from_utf8_lossy(&invocation.stdout).contains("Hello, Ada!"));
}

#[cfg(unix)]
#[test]
fn symlinked_local_state_is_rejected_without_remote_fallback() {
    use std::os::unix::fs::symlink;

    let temp_base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/lykn/arc02-s03/local-fixtures");
    fs::create_dir_all(&temp_base).unwrap();
    let temp = tempfile::tempdir_in(&temp_base).unwrap();
    let consumer = temp.path().join("consumer");
    fs::create_dir_all(&consumer).unwrap();
    write_json(&consumer.join("project.json"), &consumer_project());
    let target = temp.path().join("outside-state.json");
    fs::write(&target, b"{}").unwrap();
    symlink(&target, consumer.join("lykn.plugins.local.json")).unwrap();

    let selected = run(&binary(), &consumer, &["local-tool"]);
    assert_eq!(selected.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&selected.stderr).contains("regular non-symlink file"));
    assert_eq!(fs::read(&target).unwrap(), b"{}");
}

#[cfg(unix)]
#[test]
fn symlinked_ignore_file_is_rejected_before_link_mutation() {
    use std::os::unix::fs::symlink;

    let temp_base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/lykn/arc02-s03/local-fixtures");
    fs::create_dir_all(&temp_base).unwrap();
    let temp = tempfile::tempdir_in(&temp_base).unwrap();
    let consumer = temp.path().join("consumer");
    let provider = temp.path().join("provider");
    fs::create_dir_all(&consumer).unwrap();
    write_json(&consumer.join("project.json"), &consumer_project());
    make_provider(&provider, "(console:log \"LOCAL_OVERRIDE\")\n");
    let outside = temp.path().join("outside-gitignore");
    fs::write(&outside, b"keep exact bytes\n").unwrap();
    symlink(&outside, consumer.join(".gitignore")).unwrap();

    let link = run(
        &binary(),
        &consumer,
        &["plugin", "link", "local-tool", provider.to_str().unwrap()],
    );
    assert_eq!(link.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&link.stderr).contains("non-symlink file"));
    assert_eq!(fs::read(&outside).unwrap(), b"keep exact bytes\n");
    assert!(!consumer.join("lykn.plugins.local.json").exists());
}
