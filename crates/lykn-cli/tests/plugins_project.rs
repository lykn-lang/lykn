use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use tempfile::{Builder, TempDir};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/plugins");

struct Harness {
    temp: Option<TempDir>,
    root: PathBuf,
    provider: PathBuf,
    consumer: PathBuf,
}

impl Harness {
    fn new() -> Self {
        let target =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/lykn/plugin-project-tests");
        fs::create_dir_all(&target).unwrap();
        let temp = Builder::new()
            .prefix("project plugin ")
            .tempdir_in(target)
            .unwrap();
        let root = temp.path().canonicalize().unwrap();
        let provider = root.join("provider");
        let consumer = root.join("consumer");
        fs::create_dir_all(provider.join("packages/tool/nested")).unwrap();
        fs::create_dir_all(provider.join("packages/override/nested")).unwrap();
        fs::create_dir_all(consumer.join("packages/app/nested")).unwrap();
        fs::write(provider.join("project.json"), r#"{"workspace":["packages/tool","packages/override"],"imports":{"tool/":"./target/lykn/build/tool/"},"lock":false}"#).unwrap();
        fs::write(provider.join("packages/tool/deno.json"), r#"{"name":"@fixture/tool","exports":{".":"./exit-17.lykn","./kernel":"./kernel-exit-17.lyk","./cli":"./nested/project-main.lykn","./compiled":"./nested/project-main.js","./read":"./nested/project-read.lykn"}}"#).unwrap();
        fs::write(
            provider.join("packages/override/deno.json"),
            r#"{"name":"@fixture/override","exports":"./nested/project-helper.lykn"}"#,
        )
        .unwrap();
        fs::write(
            provider.join("packages/tool/exit-17.lykn"),
            fs::read(Path::new(FIXTURES).join("exit-17.lykn")).unwrap(),
        )
        .unwrap();
        fs::copy(
            Path::new(FIXTURES).join("exit-17.lykn"),
            provider.join("packages/tool/kernel-exit-17.lyk"),
        )
        .unwrap();
        fs::copy(
            Path::new(FIXTURES).join("project-main.lykn"),
            provider.join("packages/tool/nested/project-main.lykn"),
        )
        .unwrap();
        fs::copy(
            Path::new(FIXTURES).join("project-helper.lykn"),
            provider.join("packages/tool/nested/project-helper.lykn"),
        )
        .unwrap();
        fs::copy(
            Path::new(FIXTURES).join("project-read.lykn"),
            provider.join("packages/tool/nested/project-read.lykn"),
        )
        .unwrap();
        let helper = fs::read_to_string(Path::new(FIXTURES).join("project-helper.lykn")).unwrap();
        fs::write(
            provider.join("packages/override/nested/project-helper.lykn"),
            helper.replace("PROVIDER_HELPER", "OVERLAY_HELPER"),
        )
        .unwrap();
        fs::write(consumer.join("project.json"), r#"{"workspace":["packages/app"],"imports":{"tool/":"./poison/"},"lykn":{"plugins":{"version":1,"commands":[]}}}"#).unwrap();
        fs::write(
            consumer.join("packages/app/deno.json"),
            r#"{"name":"@fixture/app","exports":"./main.lykn"}"#,
        )
        .unwrap();
        fs::write(
            consumer.join("packages/app/main.lykn"),
            "(invalid consumer product",
        )
        .unwrap();
        fs::write(consumer.join("deno.lock"), "consumer-lock-sentinel").unwrap();
        Self {
            temp: Some(temp),
            root,
            provider,
            consumer,
        }
    }

    fn project_provider(&self, entrypoint: &str, runtime_args: &[&str]) -> Value {
        json!({"name":"local-tool","summary":"Run local Lykn tool","provider":{
            "kind":"lykn-project","project":"../provider","package":"@fixture/tool",
            "entrypoint":entrypoint,"runtimeArgs":runtime_args
        }})
    }

    fn registrations(&self, entries: Vec<Value>) {
        let mut config: Value =
            serde_json::from_slice(&fs::read(self.consumer.join("project.json")).unwrap()).unwrap();
        config["lykn"]["plugins"]["commands"] = Value::Array(entries);
        fs::write(
            self.consumer.join("project.json"),
            format!("{}\n", serde_json::to_string_pretty(&config).unwrap()),
        )
        .unwrap();
    }

    fn run(&self, cwd: &Path, argv: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .args(argv)
            .current_dir(cwd)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    fn nested_cwd(&self) -> PathBuf {
        self.consumer.join("packages/app/nested")
    }

    fn invoke(&self, argv: &[&str]) -> Output {
        self.run(&self.nested_cwd(), argv)
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        if std::thread::panicking()
            && let Some(temp) = self.temp.take()
        {
            let path = temp.keep();
            eprintln!(
                "preserved project plugin test evidence after failure: {}",
                path.display()
            );
        }
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}
fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}
fn success(output: &Output) {
    assert!(
        output.status.success(),
        "status={:?}\nstdout={}\nstderr={}",
        output.status.code(),
        stdout(output),
        stderr(output)
    );
}

#[test]
fn separate_provider_builds_its_own_source_and_runs_with_consumer_context() {
    let h = Harness::new();
    h.registrations(vec![h.project_provider(
        "./cli",
        &["--no-prompt", "--allow-env=LYKN,LYKN_PLUGIN_CONTEXT"],
    )]);
    let consumer_build = h.run(&h.consumer, &["build"]);
    assert_eq!(
        consumer_build.status.code(),
        Some(1),
        "{}",
        stderr(&consumer_build)
    );
    assert!(stderr(&consumer_build).contains("packages/app/main.lykn"));
    let before = fs::read(h.consumer.join("deno.lock")).unwrap();
    let provider_config_before = fs::read(h.provider.join("project.json")).unwrap();
    let output = h.invoke(&["local-tool", "two words", "--", "雪"]);
    success(&output);
    let text = stdout(&output);
    assert!(text.contains("PROJECT_PLUGIN"), "{text}");
    assert!(
        text.contains("PROVIDER_HELPER"),
        "consumer poison import won: {text}"
    );
    let args: Vec<String> =
        serde_json::from_str(text.lines().find(|line| line.starts_with('[')).unwrap()).unwrap();
    assert_eq!(args, ["two words", "--", "雪"]);
    assert!(
        text.contains(h.consumer.to_str().unwrap()),
        "consumer cwd absent: {text}"
    );
    assert!(
        text.contains(env!("CARGO_BIN_EXE_lykn")),
        "actual host absent: {text}"
    );
    let context: Value =
        serde_json::from_str(text.lines().find(|line| line.starts_with('{')).unwrap()).unwrap();
    assert_eq!(context["version"], 1);
    assert_eq!(context["command"], "local-tool");
    assert_eq!(context["projectRoot"], h.consumer.display().to_string());
    assert_eq!(
        context["invocationCwd"],
        h.nested_cwd().display().to_string()
    );
    assert_eq!(context["lyknExecutable"], env!("CARGO_BIN_EXE_lykn"));
    assert!(
        h.provider
            .join("target/lykn/build/tool/nested/project-main.js")
            .is_file()
    );
    assert_eq!(fs::read(h.consumer.join("deno.lock")).unwrap(), before);
    assert_eq!(
        fs::read(h.provider.join("project.json")).unwrap(),
        provider_config_before
    );
    h.registrations(vec![h.project_provider(
        "./compiled",
        &["--no-prompt", "--allow-env=LYKN,LYKN_PLUGIN_CONTEXT"],
    )]);
    let js_export = h.invoke(&["local-tool"]);
    success(&js_export);
    assert!(stdout(&js_export).contains("PROJECT_PLUGIN"));
}

#[test]
fn public_exports_runtime_permissions_and_stale_outputs_are_discriminated() {
    let h = Harness::new();
    h.registrations(vec![h.project_provider(
        "./cli",
        &["--no-prompt", "--allow-env=LYKN,LYKN_PLUGIN_CONTEXT"],
    )]);
    let initial = h.invoke(&["local-tool"]);
    success(&initial);
    assert!(stdout(&initial).contains("PROVIDER_HELPER"));

    let helper = h.provider.join("packages/tool/nested/project-helper.lykn");
    fs::write(
        &helper,
        "(export (func project-helper :args () :returns :string :body \"PROVIDER_HELPER_V2\"))\n",
    )
    .unwrap();
    let updated = h.invoke(&["local-tool"]);
    success(&updated);
    assert!(stdout(&updated).contains("PROVIDER_HELPER_V2"));

    fs::write(&helper, "(invalid Lykn").unwrap();
    let failed_build = h.invoke(&["local-tool"]);
    assert_eq!(
        failed_build.status.code(),
        Some(1),
        "{}",
        stderr(&failed_build)
    );
    assert!(!stdout(&failed_build).contains("PROJECT_PLUGIN"));
    assert!(
        stderr(&failed_build).contains("project-helper.lykn"),
        "{}",
        stderr(&failed_build)
    );

    fs::write(
        &helper,
        "(export (func project-helper :args () :returns :string :body \"RESTORED\"))\n",
    )
    .unwrap();
    success(&h.invoke(&["local-tool"]));
    let entry = h.provider.join("packages/tool/nested/project-main.lykn");
    fs::remove_file(&entry).unwrap();
    let deleted_source = h.invoke(&["local-tool"]);
    assert_eq!(deleted_source.status.code(), Some(2));
    assert!(stderr(&deleted_source).contains("no authored source"));
    assert!(!stdout(&deleted_source).contains("PROJECT_PLUGIN"));

    fs::write(
        &entry,
        fs::read(Path::new(FIXTURES).join("project-main.lykn")).unwrap(),
    )
    .unwrap();
    h.registrations(vec![h.project_provider(".", &["--no-prompt"])]);
    let default_export = h.invoke(&["local-tool"]);
    assert_eq!(
        default_export.status.code(),
        Some(17),
        "{}",
        stderr(&default_export)
    );

    fs::write(
        h.provider.join("packages/tool/deno.json"),
        r#"{"name":"@fixture/tool","exports":"./exit-17.lykn"}"#,
    )
    .unwrap();
    let string_export = h.invoke(&["local-tool"]);
    assert_eq!(
        string_export.status.code(),
        Some(17),
        "{}",
        stderr(&string_export)
    );

    fs::write(
        h.provider.join("packages/tool/deno.json"),
        r#"{"name":"@fixture/tool","exports":{"./kernel":"./kernel-exit-17.lyk"}}"#,
    )
    .unwrap();
    h.registrations(vec![h.project_provider("./kernel", &["--no-prompt"])]);
    let kernel_export = h.invoke(&["local-tool"]);
    assert_eq!(
        kernel_export.status.code(),
        Some(17),
        "{}",
        stderr(&kernel_export)
    );

    fs::write(h.provider.join("packages/tool/deno.json"), r#"{"name":"@fixture/tool","exports":{".":"./exit-17.lykn","./cli":"./nested/project-main.lykn","./compiled":"./nested/project-main.js","./read":"./nested/project-read.lykn"}}"#).unwrap();

    let provider_config_path = h.provider.join("project.json");
    let mut provider_config: Value =
        serde_json::from_slice(&fs::read(&provider_config_path).unwrap()).unwrap();
    provider_config["permissions"] = json!({"default":{"read":true}});
    fs::write(
        &provider_config_path,
        serde_json::to_vec(&provider_config).unwrap(),
    )
    .unwrap();

    let read_file = h.consumer.join("allowed.txt");
    fs::write(&read_file, "CONSUMER_READ").unwrap();
    h.registrations(vec![h.project_provider("./read", &["--no-prompt"])]);
    let denied = h.invoke(&["local-tool", "allowed.txt"]);
    assert_eq!(denied.status.code(), Some(1));
    assert!(
        stderr(&denied).contains("NotCapable"),
        "{}",
        stderr(&denied)
    );
    h.registrations(vec![h.project_provider(
        "./read",
        &["--no-prompt", "--allow-read=allowed.txt"],
    )]);
    let allowed = h.invoke(&["local-tool", "allowed.txt"]);
    success(&allowed);
    assert!(stdout(&allowed).contains("CONSUMER_READ"));
    h.registrations(vec![h.project_provider(
        "./read",
        &[
            "--no-prompt",
            "--allow-read=allowed.txt",
            "--deny-read=allowed.txt",
        ],
    )]);
    let explicitly_denied = h.invoke(&["local-tool", "allowed.txt"]);
    assert_eq!(explicitly_denied.status.code(), Some(1));
    assert!(stderr(&explicitly_denied).contains("NotCapable"));
}

#[test]
fn same_root_missing_identity_export_and_traversal_fail_before_preparation() {
    let h = Harness::new();
    h.registrations(vec![h.project_provider(
        "./cli",
        &["--no-prompt", "--allow-env=LYKN,LYKN_PLUGIN_CONTEXT"],
    )]);
    success(&h.invoke(&["local-tool"]));
    let stale = h
        .provider
        .join("target/lykn/build/tool/nested/project-main.js");
    assert!(stale.is_file());

    let same_root = json!({"name":"local-tool","summary":"must be separate","provider":{
        "kind":"lykn-project","project":h.consumer,"package":"@fixture/app","entrypoint":".",
        "runtimeArgs":["--no-prompt","--allow-env=LYKN,LYKN_PLUGIN_CONTEXT"]
    }});
    h.registrations(vec![same_root]);
    let same = h.invoke(&["local-tool"]);
    assert_eq!(same.status.code(), Some(2));
    assert!(stderr(&same).contains("provider project must be separate"));
    assert!(!h.consumer.join("target/lykn/build").exists());

    h.registrations(vec![h.project_provider("./missing", &["--no-prompt"])]);
    let missing_export = h.invoke(&["local-tool"]);
    assert_eq!(missing_export.status.code(), Some(2));
    assert!(stderr(&missing_export).contains("no string public export"));
    assert!(stdout(&missing_export).is_empty());
    assert!(stale.is_file());

    let mut missing_package = h.project_provider(".", &["--no-prompt"]);
    missing_package["provider"]["package"] = json!("@fixture/absent");
    h.registrations(vec![missing_package]);
    let missing_package = h.invoke(&["local-tool"]);
    assert_eq!(missing_package.status.code(), Some(2));
    assert!(stderr(&missing_package).contains("no package"));

    fs::write(
        h.provider.join("packages/tool/deno.json"),
        r#"{"name":"@fixture/tool","exports":{"./cli":"../outside.lykn"}}"#,
    )
    .unwrap();
    h.registrations(vec![h.project_provider("./cli", &["--no-prompt"])]);
    let traversal = h.invoke(&["local-tool"]);
    assert_eq!(traversal.status.code(), Some(2));
    assert!(stderr(&traversal).contains("unsafe export target"));
    assert!(stdout(&traversal).is_empty());
    assert!(stale.is_file());
}

#[test]
fn macro_module_packages_and_duplicate_build_names_are_not_runnable() {
    let h = Harness::new();
    h.registrations(vec![h.project_provider("./cli", &["--no-prompt"])]);
    let package_config = h.provider.join("packages/tool/deno.json");
    fs::write(
        &package_config,
        r#"{"name":"@fixture/tool","exports":{"./cli":"./nested/project-main.lykn"},"lykn":{"kind":"macro-module"}}"#,
    )
    .unwrap();
    let macro_module = h.invoke(&["local-tool"]);
    assert_eq!(macro_module.status.code(), Some(2));
    assert!(stderr(&macro_module).contains("macro-module packages cannot be executable"));
    assert!(!h.provider.join("target/lykn/build").exists());

    fs::write(
        &package_config,
        r#"{"name":"@fixture/tool","exports":{"./cli":"./nested/project-main.lykn"}}"#,
    )
    .unwrap();
    fs::write(
        h.provider.join("packages/override/deno.json"),
        r#"{"name":"@other/tool","exports":"./nested/project-helper.lykn"}"#,
    )
    .unwrap();
    let duplicate_short = h.invoke(&["local-tool"]);
    assert_eq!(duplicate_short.status.code(), Some(2));
    assert!(stderr(&duplicate_short).contains("duplicate workspace build name"));
    assert!(!h.provider.join("target/lykn/build").exists());
}

#[test]
fn documented_scaffold_provider_recipe_runs_through_the_public_command() {
    let h = Harness::new();
    let scaffold = Command::new(env!("CARGO_BIN_EXE_lykn"))
        .args(["new", "example-tool", "--path"])
        .arg(&h.root)
        .current_dir(&h.consumer)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    success(&scaffold);
    let provider = h.root.join("example-tool");
    assert!(provider.join("project.json").is_file());
    let package: Value = serde_json::from_slice(
        &fs::read(provider.join("packages/example-tool/deno.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(package["name"], "@example-tool/example-tool");
    assert_eq!(package["exports"], "./mod.js");
    h.registrations(vec![json!({"name":"example-tool","summary":"Run the scaffolded tool","provider":{
        "kind":"lykn-project","project":"../example-tool","package":"@example-tool/example-tool","entrypoint":".","runtimeArgs":["--no-prompt"]
    }})]);
    let output = h.invoke(&["example-tool"]);
    success(&output);
    assert!(stdout(&output).contains("Hello from example-tool!"));
}

#[test]
fn overlay_lock_and_static_catalogue_preserve_ownership() {
    let h = Harness::new();
    h.registrations(vec![h.project_provider(
        "./cli",
        &["--no-prompt", "--allow-env=LYKN,LYKN_PLUGIN_CONTEXT"],
    )]);
    let overlay = h.provider.join("project.local.json");
    fs::write(
        &overlay,
        r#"{"imports":{"tool/":"./target/lykn/build/override/"}}"#,
    )
    .unwrap();
    let with_overlay = h.invoke(&["local-tool"]);
    success(&with_overlay);
    assert!(
        stdout(&with_overlay).contains("OVERLAY_HELPER"),
        "{}",
        stdout(&with_overlay)
    );
    let import_map = h
        .provider
        .join("target/lykn/plugins/project.import-map.json");
    let map: Value = serde_json::from_slice(&fs::read(import_map).unwrap()).unwrap();
    assert!(
        map["imports"]["tool/"]
            .as_str()
            .unwrap()
            .ends_with("/target/lykn/build/override/")
    );

    fs::write(&overlay, "{invalid").unwrap();
    let malformed = h.invoke(&["local-tool"]);
    assert_eq!(malformed.status.code(), Some(2));
    assert!(stderr(&malformed).contains("cannot parse provider overlay"));
    fs::write(
        &overlay,
        r#"{"imports":{"tool/":"./target/lykn/build/override/"}}"#,
    )
    .unwrap();
    let provider_project = h.provider.join("project.json");
    let mut provider_config: Value =
        serde_json::from_slice(&fs::read(&provider_project).unwrap()).unwrap();
    provider_config["importMap"] = json!("external-import-map.json");
    fs::write(
        &provider_project,
        serde_json::to_vec(&provider_config).unwrap(),
    )
    .unwrap();
    let conflict = h.invoke(&["local-tool"]);
    assert_eq!(conflict.status.code(), Some(2));
    assert!(stderr(&conflict).contains("cannot be combined"));
    provider_config.as_object_mut().unwrap().remove("importMap");
    fs::write(
        &provider_project,
        serde_json::to_vec(&provider_config).unwrap(),
    )
    .unwrap();
    fs::remove_file(&overlay).unwrap();

    fs::write(h.provider.join("deno.lock"), "not-json").unwrap();
    h.registrations(vec![h.project_provider(".", &["--no-prompt"])]);
    let config_path = h.provider.join("project.json");
    let mut config: Value = serde_json::from_slice(&fs::read(&config_path).unwrap()).unwrap();
    config.as_object_mut().unwrap().remove("lock");
    fs::write(&config_path, serde_json::to_vec(&config).unwrap()).unwrap();
    let default_lock = h.invoke(&["local-tool"]);
    assert_ne!(default_lock.status.code(), Some(17));
    assert!(
        stderr(&default_lock).contains("deno.lock") || stderr(&default_lock).contains("lock"),
        "{}",
        stderr(&default_lock)
    );
    let custom_lock = h.provider.join("locks/custom.lock");
    fs::create_dir_all(custom_lock.parent().unwrap()).unwrap();
    fs::write(&custom_lock, "not-json").unwrap();
    config["lock"] = json!("locks/custom.lock");
    fs::write(&config_path, serde_json::to_vec(&config).unwrap()).unwrap();
    let custom = h.invoke(&["local-tool"]);
    assert_ne!(custom.status.code(), Some(17));
    assert!(
        stderr(&custom).contains("custom.lock") || stderr(&custom).contains("lock"),
        "{}",
        stderr(&custom)
    );
    config["lock"] = json!(false);
    fs::write(&config_path, serde_json::to_vec(&config).unwrap()).unwrap();
    let no_lock = h.invoke(&["local-tool"]);
    assert_eq!(no_lock.status.code(), Some(17), "{}", stderr(&no_lock));

    config["lock"] = json!(false);
    fs::write(&config_path, serde_json::to_vec(&config).unwrap()).unwrap();
    h.registrations(vec![h.project_provider("./cli", &["--no-prompt"])]);
    let missing_provider = h.root.join("absent-provider");
    h.registrations(vec![json!({"name":"static-tool","summary":"Static missing provider","provider":{"kind":"lykn-project","project":missing_provider,"package":"@fixture/no","entrypoint":"./cli"}})]);
    let help = h.run(&h.consumer, &["--help"]);
    success(&help);
    assert!(stdout(&help).contains("static-tool"));
    let list = h.run(&h.consumer, &["plugin", "list"]);
    success(&list);
    assert!(!missing_provider.exists());
    assert!(!h.consumer.join("target/lykn/build").exists());
}

#[test]
fn malformed_public_keys_are_rejected_during_static_discovery() {
    let h = Harness::new();
    let malformed = ["", "private", "../parent"];
    let mut entries = Vec::new();
    let mut missing_roots = Vec::new();
    for (index, entrypoint) in malformed.iter().enumerate() {
        let name = format!("bad-key-{index}");
        let missing = h.root.join(format!("absent-provider-{index}"));
        let mut entry = h.project_provider(entrypoint, &[]);
        entry["name"] = json!(name);
        entry["provider"]["project"] = json!(missing);
        entries.push(entry);
        missing_roots.push((name, missing));
    }
    let valid_name = "valid-unrelated";
    let valid_missing = h.root.join("absent-valid-provider");
    let mut valid = h.project_provider("./cli", &[]);
    valid["name"] = json!(valid_name);
    valid["provider"]["project"] = json!(valid_missing);
    entries.push(valid);
    h.registrations(entries);

    let list = h.run(&h.consumer, &["plugin", "list"]);
    assert_eq!(list.status.code(), Some(2), "{}", stderr(&list));
    assert!(stdout(&list).contains(valid_name), "{}", stdout(&list));
    assert!(!stdout(&list).contains("bad-key-"), "{}", stdout(&list));
    for (index, (name, missing)) in missing_roots.iter().enumerate() {
        let indexed = format!("registration {index} ({name})");
        assert!(stderr(&list).contains(&indexed), "{}", stderr(&list));
        assert!(
            stderr(&list).contains("clean `./...` public export key"),
            "{}",
            stderr(&list)
        );
        let selected = h.invoke(&[name]);
        assert_eq!(selected.status.code(), Some(2), "{}", stderr(&selected));
        assert!(
            stderr(&selected).contains(&indexed),
            "{}",
            stderr(&selected)
        );
        assert!(
            stderr(&selected).contains("clean `./...` public export key"),
            "{}",
            stderr(&selected)
        );
        assert!(!missing.exists());
    }
    assert!(!valid_missing.exists());
    assert!(!h.provider.join("target/lykn/build").exists());
}

#[test]
fn invalid_runtime_args_and_cross_kind_duplicates_are_isolated() {
    let h = Harness::new();
    let invalid = h.project_provider("./cli", &["--config=other.json"]);
    let mut duplicate_exec = h.project_provider("./cli", &[]);
    duplicate_exec["provider"] = json!({"kind":"executable","program":"/missing"});
    let valid = h.project_provider(
        "./cli",
        &["--no-prompt", "--allow-env=LYKN,LYKN_PLUGIN_CONTEXT"],
    );
    duplicate_exec["name"] = json!("dup");
    let mut duplicate_project = valid.clone();
    duplicate_project["name"] = json!("dup");
    let mut invalid = invalid;
    invalid["name"] = json!("bad-flags");
    let mut valid = valid;
    valid["name"] = json!("valid-tool");
    let core = json!({"name":"build","summary":"cannot replace core","provider":{"kind":"lykn-project","project":"../provider","package":"@fixture/tool","entrypoint":"./cli"}});
    h.registrations(vec![
        invalid,
        duplicate_exec,
        duplicate_project,
        core,
        valid,
    ]);
    let list = h.run(&h.consumer, &["plugin", "list"]);
    assert_eq!(list.status.code(), Some(2));
    assert!(stdout(&list).contains("valid-tool"));
    assert!(stderr(&list).contains("invalid runtimeArgs"));
    assert!(stderr(&list).contains("duplicate registration"));
    assert!(stderr(&list).contains("reserved"));
    let selected_invalid = h.invoke(&["bad-flags"]);
    assert_eq!(selected_invalid.status.code(), Some(2));
    assert!(stderr(&selected_invalid).contains("invalid runtimeArgs"));
    let selected_duplicate = h.invoke(&["dup"]);
    assert_eq!(selected_duplicate.status.code(), Some(2));
    assert!(stderr(&selected_duplicate).contains("duplicate registration"));
    assert!(!h.provider.join("target/lykn/build").exists());
    let valid_output = h.invoke(&["valid-tool"]);
    success(&valid_output);
    assert!(stdout(&valid_output).contains("PROJECT_PLUGIN"));
}
