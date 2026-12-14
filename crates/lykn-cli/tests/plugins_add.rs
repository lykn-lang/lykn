use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use tempfile::TempDir;

struct Fixture {
    temp: Option<TempDir>,
    root: PathBuf,
    work: PathBuf,
    lykn: PathBuf,
    cache: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::Builder::new()
            .prefix("lykn plugin add 雪 ")
            .tempdir()
            .expect("create isolated plugin-add fixture");
        let root = temp.path().canonicalize().expect("canonical fixture root");
        assert!(
            !root.starts_with(Path::new(env!("CARGO_MANIFEST_DIR"))),
            "plugin-add fixture must live outside the checkout"
        );
        let work = root.join("empty cwd");
        fs::create_dir(&work).unwrap();
        let bin = root.join("bin");
        fs::create_dir(&bin).unwrap();
        let lykn = bin.join("lykn");
        // A parallel fork can inherit a writable executable descriptor and
        // cause ETXTBSY on Linux. Keep those writes in a separate process.
        #[cfg(unix)]
        {
            let copy = Command::new("cp")
                .arg(env!("CARGO_BIN_EXE_lykn"))
                .arg(&lykn)
                .stdin(Stdio::null())
                .output()
                .expect("copy built Lykn executable in a separate process");
            success(&copy);
        }
        #[cfg(not(unix))]
        fs::copy(env!("CARGO_BIN_EXE_lykn"), &lykn).unwrap();
        let cache = root.join("deno cache");
        fs::create_dir(&cache).unwrap();
        Self {
            temp: Some(temp),
            root,
            work,
            lykn,
            cache,
        }
    }

    fn run(&self, cwd: &Path, args: &[&str]) -> Output {
        Command::new(&self.lykn)
            .args(args)
            .current_dir(cwd)
            .env("DENO_DIR", &self.cache)
            .env("NO_COLOR", "1")
            .env_remove("FORCE_COLOR")
            .env_remove("LYKN_PLUGIN_CONTEXT")
            .stdin(Stdio::null())
            .output()
            .expect("run lykn process")
    }

    fn run_with_env(&self, cwd: &Path, args: &[&str], name: &str, value: &str) -> Output {
        Command::new(&self.lykn)
            .args(args)
            .current_dir(cwd)
            .env("DENO_DIR", &self.cache)
            .env("NO_COLOR", "1")
            .env_remove("FORCE_COLOR")
            .env(name, value)
            .env_remove("LYKN_PLUGIN_CONTEXT")
            .stdin(Stdio::null())
            .output()
            .expect("run lykn process with one fixture environment value")
    }

    fn provider(&self, name: &str, parent_name: &str) -> PathBuf {
        let parent = self.root.join(parent_name);
        fs::create_dir(&parent).unwrap();
        let path = parent.to_str().unwrap();
        success(&self.run(&self.work, &["plugin", "create", name, "--path", path]));
        parent.join(name)
    }

    fn consumer(&self, name: &str, parent_name: &str) -> PathBuf {
        let parent = self.root.join(parent_name);
        fs::create_dir(&parent).unwrap();
        let path = parent.to_str().unwrap();
        success(&self.run(&self.work, &["new", name, "--path", path]));
        parent.join(name)
    }

    fn build_provider(&self, provider: &Path, include_test_and_dist: bool) {
        success(&self.run(provider, &["build"]));
        if include_test_and_dist {
            let tests = self.run(provider, &["test"]);
            let receipt = success(&tests);
            assert!(receipt.contains("ok | 4 passed | 0 failed"), "{receipt}");
            success(&self.run(provider, &["dist"]));
        }
    }

    fn cache_inventory(&self) -> Vec<String> {
        fn visit(root: &Path, current: &Path, items: &mut Vec<String>) {
            for entry in fs::read_dir(current).unwrap() {
                let entry = entry.unwrap();
                let path = entry.path();
                items.push(
                    path.strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .into_owned(),
                );
                if entry.file_type().unwrap().is_dir() {
                    visit(root, &path, items);
                }
            }
        }
        let mut items = Vec::new();
        visit(&self.cache, &self.cache, &mut items);
        items.sort();
        items
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if std::thread::panicking()
            && let Some(temp) = self.temp.take()
        {
            eprintln!("preserved plugin-add evidence at {}", temp.keep().display());
        }
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn success(output: &Output) -> String {
    assert!(
        output.status.success(),
        "status={:?}\nstdout={}\nstderr={}",
        output.status.code(),
        stdout(output),
        stderr(output)
    );
    stdout(output)
}

fn assert_failure(output: &Output, code: i32, diagnostic: &str) {
    assert_eq!(
        output.status.code(),
        Some(code),
        "stdout={}\nstderr={}",
        stdout(output),
        stderr(output)
    );
    assert!(stderr(output).contains(diagnostic), "{}", stderr(output));
}

fn write_manifest(root: &Path, bytes: &[u8]) -> PathBuf {
    fs::create_dir_all(root).unwrap();
    let path = root.join("project.json");
    fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn public_create_build_test_dist_add_and_nested_consumer_invocation() {
    let fixture = Fixture::new();
    let provider = fixture.provider("greeter", "provider parent 雪");
    fixture.build_provider(&provider, true);

    let consumer = fixture.consumer("consumer", "consumer parent 雪");
    let nested = consumer.join("packages/consumer/nested");
    fs::create_dir_all(&nested).unwrap();
    let source = provider.to_str().unwrap();
    let original = fs::read(consumer.join("project.json")).unwrap();
    let cache_before = fixture.cache_inventory();
    let preview = fixture.run(&nested, &["plugin", "add", source, "--dry-run"]);
    let preview_text = success(&preview);
    assert!(
        preview_text.contains("provider package: @your-scope/greeter"),
        "{preview_text}"
    );
    assert!(preview_text.contains("entrypoint: ./cli"), "{preview_text}");
    assert!(preview_text.contains("buildPolicy"), "{preview_text}");
    assert!(
        preview_text.contains("safe-editing numeric support"),
        "{preview_text}"
    );
    assert_eq!(fs::read(consumer.join("project.json")).unwrap(), original);
    assert_eq!(
        fixture.cache_inventory(),
        cache_before,
        "dry-run changed the Deno cache"
    );

    let alias_preview = fixture.run(
        &nested,
        &["plugin", "add", source, "--as=greeter-alias", "--dry-run"],
    );
    let alias_preview = success(&alias_preview);
    assert!(
        alias_preview.contains("command: greeter-alias"),
        "{alias_preview}"
    );
    assert!(
        alias_preview.contains("\"name\": \"greeter-alias\""),
        "{alias_preview}"
    );
    assert!(
        alias_preview.contains("\"summary\": \"Greet a person\""),
        "{alias_preview}"
    );
    assert_eq!(fs::read(consumer.join("project.json")).unwrap(), original);

    let alias_consumer = fixture.consumer("alias-consumer", "alias consumer parent");
    let alias_nested = alias_consumer.join("packages/consumer/nested");
    fs::create_dir_all(&alias_nested).unwrap();
    let alias_added = fixture.run(
        &alias_nested,
        &["plugin", "add", source, "--as=greeter-alias"],
    );
    success(&alias_added);
    let alias_manifest_path = alias_consumer.join("project.json");
    let alias_manifest_bytes = fs::read(&alias_manifest_path).unwrap();
    let alias_manifest: Value = serde_json::from_slice(&alias_manifest_bytes).unwrap();
    let alias_registration = &alias_manifest["lykn"]["plugins"]["commands"][0];
    assert_eq!(alias_registration["name"], "greeter-alias");
    assert_eq!(alias_registration["summary"], "Greet a person");
    for args in [&["plugin", "list"][..], &["--help"][..]] {
        let output = success(&fixture.run(&alias_nested, args));
        assert!(output.contains("greeter-alias"), "{output}");
        assert!(output.contains("Greet a person"), "{output}");
    }
    let repeated_alias_add = success(&fixture.run(
        &alias_nested,
        &["plugin", "add", source, "--as=greeter-alias"],
    ));
    assert!(repeated_alias_add.contains("already configured identically"));
    assert_eq!(
        fs::read(&alias_manifest_path).unwrap(),
        alias_manifest_bytes
    );
    let occupied_alias = fixture.run(
        &alias_nested,
        &[
            "plugin",
            "add",
            source,
            "--as=greeter-alias",
            "--runtime-arg=--allow-env=TOOL_MODE",
        ],
    );
    assert_eq!(occupied_alias.status.code(), Some(2));
    assert!(
        stderr(&occupied_alias).contains("already registered with different configuration"),
        "{}",
        stderr(&occupied_alias)
    );
    assert_eq!(
        fs::read(&alias_manifest_path).unwrap(),
        alias_manifest_bytes
    );

    let added = success(&fixture.run(&nested, &["plugin", "add", source]));
    assert!(added.contains("Build the provider"), "{added}");
    let manifest_bytes = fs::read(consumer.join("project.json")).unwrap();
    let manifest: Value = serde_json::from_slice(&manifest_bytes).unwrap();
    let registration = &manifest["lykn"]["plugins"]["commands"][0];
    assert_eq!(registration["name"], "greeter");
    assert_eq!(registration["summary"], "Greet a person");
    assert_eq!(registration["provider"]["kind"], "lykn-project");
    assert_eq!(registration["provider"]["buildPolicy"], "existing");
    assert_eq!(registration["provider"]["package"], "@your-scope/greeter");
    assert_eq!(registration["provider"]["entrypoint"], "./cli");
    let args = registration["provider"]["runtimeArgs"].as_array().unwrap();
    assert_eq!(args[0], "--no-prompt");
    assert_eq!(args[1], "--allow-env=LYKN,LYKN_PLUGIN_CONTEXT");
    let asset_grant = args[2].as_str().unwrap();
    assert!(asset_grant.starts_with("--allow-read="), "{asset_grant}");
    assert!(
        asset_grant.ends_with("target/lykn/build/greeter/templates/greeting.txt"),
        "{asset_grant}"
    );

    let list = success(&fixture.run(&nested, &["plugin", "list"]));
    assert!(list.contains("greeter"), "{list}");
    let output = success(&fixture.run(&nested, &["greeter", "test-command", "Ada"]));
    assert!(output.contains("greeter: Hello, Ada!"), "{output}");
    let inspect = success(&fixture.run(&nested, &["greeter", "inspect", "two words", "雪"]));
    let context: Value = serde_json::from_str(inspect.lines().next().unwrap()).unwrap();
    assert_eq!(
        context["args"],
        serde_json::json!(["inspect", "two words", "雪"])
    );
    assert_eq!(
        context["context"]["projectRoot"],
        consumer.display().to_string()
    );
    assert_eq!(
        context["context"]["invocationCwd"],
        nested.display().to_string()
    );
    assert_eq!(
        context["context"]["lyknExecutable"],
        fixture.lykn.display().to_string()
    );

    let before_repeat = fs::read(consumer.join("project.json")).unwrap();
    let repeat = success(&fixture.run(&nested, &["plugin", "add", source]));
    assert!(
        repeat.contains("already configured identically"),
        "{repeat}"
    );
    assert_eq!(
        fs::read(consumer.join("project.json")).unwrap(),
        before_repeat
    );
}

#[test]
fn custom_generated_name_selects_declared_command_without_an_override() {
    let fixture = Fixture::new();
    let provider = fixture.provider("personal-greeter", "custom provider");
    fixture.build_provider(&provider, false);
    let generated: Value = serde_json::from_slice(
        &fs::read(provider.join("packages/personal-greeter/deno.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(generated["lykn"]["plugin"]["version"], 2);
    assert_eq!(
        generated["lykn"]["plugin"]["commands"][0]["name"],
        "personal-greeter"
    );
    assert_eq!(
        generated["lykn"]["plugin"]["commands"][0]["summary"],
        "Greet a person"
    );

    let consumer = fixture.consumer("consumer", "custom consumer");
    let source = provider.to_str().unwrap();
    let added = success(&fixture.run(&consumer, &["plugin", "add", source]));
    assert!(
        added.contains("selected provider declaration: \"personal-greeter\""),
        "{added}"
    );
    assert!(added.contains("summary: \"Greet a person\""), "{added}");
    let manifest: Value =
        serde_json::from_slice(&fs::read(consumer.join("project.json")).unwrap()).unwrap();
    let registration = &manifest["lykn"]["plugins"]["commands"][0];
    assert_eq!(registration["name"], "personal-greeter");
    assert_eq!(registration["summary"], "Greet a person");
    let output = success(&fixture.run(&consumer, &["personal-greeter", "test-command", "Ada"]));
    assert!(output.contains("personal-greeter: Hello, Ada!"), "{output}");
    let help = success(&fixture.run(&consumer, &["personal-greeter", "help"]));
    assert!(
        help.contains("Usage: lykn run packages/personal-greeter/cli.lykn"),
        "{help}"
    );
    let unknown = fixture.run(&consumer, &["personal-greeter", "unknown-action"]);
    assert_failure(&unknown, 2, "error: unknown command unknown-action");
}

#[test]
fn declared_capability_requires_exact_grant_before_any_registration() {
    use std::net::TcpListener;

    let fixture = Fixture::new();
    let provider = fixture.provider("secret-reader", "capability provider");
    let package = provider.join("packages/secret-reader");
    let metadata_path = package.join("deno.json");
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let read_path = r#"config/literal $() 'quote`λ.txt"#;
    let write_path = "output/literal $HOME result.txt";
    let mut metadata: Value = serde_json::from_slice(&fs::read(&metadata_path).unwrap()).unwrap();
    metadata["lykn"]["plugin"]["commands"][0]["capabilities"] = json!([
        {"kind":"read", "base":"consumer", "path":read_path},
        {"kind":"write", "base":"consumer", "path":write_path},
        {"kind":"env", "name":"ARC06_SECRET"},
        {"kind":"net", "host":format!("127.0.0.1:{port}")}
    ]);
    metadata["lykn"]["plugin"]["commands"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name":"ungranted","entrypoint":"./cli"}));
    fs::write(
        &metadata_path,
        serde_json::to_vec_pretty(&metadata).unwrap(),
    )
    .unwrap();
    let cli_path = package.join("cli.lykn");
    let cli = format!(
        r#"(bind action (get Deno:args 0))
(if (= action "read")
  (console:log (Deno:readTextFileSync "{read_path}"))
  (if (= action "write")
    (Deno:writeTextFileSync "{write_path}" "declared-write")
    (if (= action "env")
      (console:log (Deno:env:get "ARC06_SECRET"))
      (if (= action "net")
        (block
          (bind listener (Deno:listen (obj :hostname "127.0.0.1" :port {port})))
          (listener:close))
        (Deno:exit 2)))))
"#
    );
    fs::write(&cli_path, cli).unwrap();
    fixture.build_provider(&provider, false);

    let consumer = fixture.consumer("consumer", "capability consumer");
    fs::create_dir(consumer.join("config")).unwrap();
    fs::write(consumer.join(read_path), "declared-read").unwrap();
    fs::create_dir(consumer.join("output")).unwrap();
    let project_path = consumer.join("project.json");
    let original = fs::read(&project_path).unwrap();
    let cache_before = fixture.cache_inventory();
    for extra in [
        vec![
            "--command=secret-reader",
            "--entrypoint=./cli",
            "--as=secret-alias",
        ],
        vec![
            "--command=secret-reader",
            "--entrypoint=./cli",
            "--as=secret-alias",
            "--dry-run",
        ],
        vec![
            "--command=secret-reader",
            "--entrypoint=./cli",
            "--as=secret-alias",
            "--runtime-arg=--allow-env=ARC06_SECRET",
            "--dry-run",
        ],
    ] {
        let mut args = vec!["plugin", "add", provider.to_str().unwrap()];
        args.extend(extra);
        let refused = fixture.run(&consumer, &args);
        assert_failure(&refused, 2, "missing explicit declaration consent");
        let receipt = stdout(&refused);
        assert!(receipt.contains("requested extra capabilities"));
        assert!(
            receipt.contains(r#"'--grant=read=config/literal $() '"'"'quote`λ.txt'"#),
            "{receipt}"
        );
        assert!(
            receipt.contains("'--grant=write=output/literal $HOME result.txt'"),
            "{receipt}"
        );
        assert!(receipt.contains("'--grant=env=ARC06_SECRET'"), "{receipt}");
        assert!(
            receipt.contains(&format!("'--grant=net=127.0.0.1:{port}'")),
            "{receipt}"
        );
        assert_eq!(fs::read(&project_path).unwrap(), original);
        assert_eq!(fixture.cache_inventory(), cache_before);
        assert!(!consumer.join("target").exists());
        assert!(!consumer.join(write_path).exists());
    }
    let marker = fixture.root.join("permission text must not execute");
    let malicious = format!("--grant=read=$(touch {})", marker.display());
    let rejected = fixture.run(
        &consumer,
        &[
            "plugin",
            "add",
            provider.to_str().unwrap(),
            "--command=secret-reader",
            &malicious,
        ],
    );
    assert_failure(&rejected, 2, "is not requested");
    assert!(!marker.exists(), "permission text was executed");
    assert_eq!(fs::read(&project_path).unwrap(), original);
    assert_eq!(fixture.cache_inventory(), cache_before);
    let granted = success(&fixture.run(
        &consumer,
        &[
            "plugin",
            "add",
            provider.to_str().unwrap(),
            "--command=secret-reader",
            &format!("--grant=read=./{read_path}"),
            &format!("--grant=write={write_path}"),
            "--grant=env=ARC06_SECRET",
            &format!("--grant=net=127.0.0.1:{port}"),
        ],
    ));
    assert!(
        granted.contains("explicitly acknowledged capabilities"),
        "{granted}"
    );
    assert!(
        granted.contains(r#"'--allow-read=config/literal $() '"'"'quote`λ.txt'"#),
        "{granted}"
    );
    assert!(
        granted.contains(&format!("'--allow-write={write_path}'")),
        "{granted}"
    );
    let manifest: Value = serde_json::from_slice(&fs::read(&project_path).unwrap()).unwrap();
    let runtime_args = manifest["lykn"]["plugins"]["commands"][0]["provider"]["runtimeArgs"]
        .as_array()
        .unwrap();
    for expected in [
        &format!("--allow-read={read_path}"),
        &format!("--allow-write={write_path}"),
        "--allow-env=ARC06_SECRET",
        &format!("--allow-net=127.0.0.1:{port}"),
    ] {
        assert!(
            runtime_args.iter().any(|argument| argument == expected),
            "{runtime_args:?}"
        );
    }
    let env = success(&fixture.run_with_env(
        &consumer,
        &["secret-reader", "env"],
        "ARC06_SECRET",
        "declared-value",
    ));
    assert_eq!(env.trim(), "declared-value");
    let read = success(&fixture.run(&consumer, &["secret-reader", "read"]));
    assert_eq!(read.trim(), "declared-read");
    success(&fixture.run(&consumer, &["secret-reader", "write"]));
    assert_eq!(
        fs::read(consumer.join(write_path)).unwrap(),
        b"declared-write"
    );
    success(&fixture.run(&consumer, &["secret-reader", "net"]));

    let ungranted = fixture.consumer("ungranted", "no declaration grants");
    success(&fixture.run(
        &ungranted,
        &[
            "plugin",
            "add",
            provider.to_str().unwrap(),
            "--command=ungranted",
        ],
    ));
    for (action, diagnostic) in [
        ("read", "Requires read access"),
        ("write", "Requires write access"),
        ("env", "Requires env access"),
        ("net", "Requires net access"),
    ] {
        let denied = fixture.run(&ungranted, &["ungranted", action]);
        assert_failure(&denied, 1, diagnostic);
        assert!(stdout(&denied).is_empty(), "{action} emitted output");
    }
    assert!(!ungranted.join(write_path).exists());
}

#[test]
fn add_does_not_run_or_build_unbuilt_provider_and_legacy_policy_stays_opt_in() {
    let fixture = Fixture::new();
    let provider = fixture.provider("quiet-tool", "unbuilt provider");
    let cli = provider.join("packages/quiet-tool/cli.lykn");
    let mut source = String::from("(Deno:exit 17)\n");
    source.push_str(&fs::read_to_string(&cli).unwrap());
    fs::write(&cli, source).unwrap();
    let consumer = fixture.consumer("consumer", "unbuilt consumer");
    let project = provider.to_str().unwrap();
    let cache_before = fixture.cache_inventory();
    let added = success(&fixture.run(&consumer, &["plugin", "add", project]));
    assert!(added.contains("Build the provider"), "{added}");
    assert!(!provider.join("target/lykn/build").exists());
    assert_eq!(
        fixture.cache_inventory(),
        cache_before,
        "plugin add changed Deno cache"
    );
    let not_built = fixture.run(&consumer, &["quiet-tool", "test-command", "Ada"]);
    assert_failure(&not_built, 2, "run `lykn build`");
    assert_eq!(
        not_built.status.code(),
        Some(2),
        "provider top-level exit marker ran"
    );
    assert!(
        !provider.join("target/lykn/build").exists(),
        "invocation implicitly built provider"
    );

    fixture.build_provider(&provider, false);
    let built = fixture.run(&consumer, &["quiet-tool"]);
    assert_eq!(
        built.status.code(),
        Some(17),
        "top-level provider exit control did not run after author build"
    );
}

#[test]
fn add_and_invocation_do_not_run_a_broken_consumer_build() {
    let fixture = Fixture::new();
    let provider = fixture.provider("greeter", "broken-consumer provider");
    fixture.build_provider(&provider, false);
    let consumer = fixture.consumer("consumer", "broken-build consumer");
    fs::create_dir_all(consumer.join("packages/broken")).unwrap();
    fs::write(
        consumer.join("packages/broken/deno.json"),
        br#"{"name":"@fixture/broken","version":"0.1.0","exports":"./mod.lykn"}"#,
    )
    .unwrap();
    fs::write(consumer.join("packages/broken/mod.lykn"), b"(").unwrap();
    let project = serde_json::json!({
        "workspace": ["./packages/broken"],
        "imports": {},
        "lykn": {"plugins": {"version": 1, "commands": []}}
    });
    fs::write(
        consumer.join("project.json"),
        serde_json::to_vec_pretty(&project).unwrap(),
    )
    .unwrap();

    let consumer_build = fixture.run(&consumer, &["build"]);
    assert!(
        !consumer_build.status.success(),
        "broken consumer build control unexpectedly passed"
    );
    assert!(
        !consumer.join("target/lykn/build/broken/mod.js").exists(),
        "failed control build unexpectedly emitted the broken package"
    );
    let added = fixture.run(&consumer, &["plugin", "add", provider.to_str().unwrap()]);
    success(&added);
    let invoked = fixture.run(&consumer, &["greeter", "test-command", "Ada"]);
    let output = success(&invoked);
    assert!(output.contains("greeter: Hello, Ada!"), "{output}");
    assert!(
        !consumer.join("target/lykn/build/broken/mod.js").exists(),
        "add or invoke built the broken consumer package"
    );
}

#[test]
fn editor_preserves_supported_state_and_refuses_lossy_values_without_mutation() {
    let fixture = Fixture::new();
    let provider = fixture.provider("precise-tool", "editor provider");
    fixture.build_provider(&provider, false);
    let source = provider.to_str().unwrap();

    let accepted_root = fixture.root.join("integer consumer");
    let original = br#"{
    "workspace": [],
    "imports": {"decoy": {"plugins": "not the plugin section"}},
    "unrelated": {
        "minimum": -9223372036854775808,
        "maximum": 9223372036854775807,
        "unsigned": 18446744073709551615,
        "$serde_json::private::Number": {"n": "1.25"},
        "$serde_json::private::RawValue": "ordinary",
        "text": "nested plugins: { decimal 1.25, exponent 1e1000, negative zero -0 }"
    },
    "lykn": {"nested": {"plugins": "still unrelated"}}
}
"#;
    let manifest_path = write_manifest(&accepted_root, original);
    let preview = fixture.run(&accepted_root, &["plugin", "add", source, "--dry-run"]);
    success(&preview);
    assert_eq!(fs::read(&manifest_path).unwrap(), original);
    success(&fixture.run(&accepted_root, &["plugin", "add", source]));
    let installed = fs::read(&manifest_path).unwrap();
    let value: Value = serde_json::from_slice(&installed).unwrap();
    assert_eq!(value["unrelated"]["minimum"].as_i64(), Some(i64::MIN));
    assert_eq!(value["unrelated"]["maximum"].as_i64(), Some(i64::MAX));
    assert_eq!(value["unrelated"]["unsigned"].as_u64(), Some(u64::MAX));
    assert_eq!(
        value["unrelated"]["$serde_json::private::Number"]["n"],
        "1.25"
    );
    assert_eq!(
        value["unrelated"]["$serde_json::private::RawValue"],
        "ordinary"
    );
    let ordered = String::from_utf8(installed.clone()).unwrap();
    assert!(ordered.find("\"workspace\"").unwrap() < ordered.find("\"imports\"").unwrap());
    assert!(ordered.find("\"imports\"").unwrap() < ordered.find("\"unrelated\"").unwrap());

    for number in [
        "18446744073709551617",
        "-9223372036854775809",
        "0.12345678901234567890123456789",
        "1.234567890123456789e-100",
        "1e1000",
        "-0",
    ] {
        let root = fixture.root.join(format!("numeric-{number}"));
        let bytes = format!("{{\"unrelated\":{{\"number\":{number}}}}}\n");
        let path = write_manifest(&root, bytes.as_bytes());
        let before = fs::read(&path).unwrap();
        let output = fixture.run(&root, &["plugin", "add", source, "--dry-run"]);
        assert_eq!(
            output.status.code(),
            Some(2),
            "accepted numeric input {number}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains("unsupported numeric value")
                || stderr(&output).contains("number out of range"),
            "{}",
            stderr(&output)
        );
        assert_eq!(
            fs::read(&path).unwrap(),
            before,
            "changed manifest for {number}"
        );
        assert!(!fs::read_dir(&root).unwrap().any(|entry| {
            entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".tmp")
        }));
    }

    let duplicate_root = fixture.root.join("duplicate consumer");
    let duplicate = br#"{"other":{"nested":{"same":1,"same":2}}}"#;
    let duplicate_path = write_manifest(&duplicate_root, duplicate);
    assert_failure(
        &fixture.run(&duplicate_root, &["plugin", "add", source]),
        2,
        "duplicate JSON object key",
    );
    assert_eq!(fs::read(&duplicate_path).unwrap(), duplicate);
}

#[test]
fn explicit_selectors_names_and_grants_reject_conflicts_without_editing() {
    let fixture = Fixture::new();
    let provider = fixture.provider("selected-tool", "selector provider");
    fixture.build_provider(&provider, false);
    let source = provider.to_str().unwrap();
    let consumer = fixture.consumer("consumer", "selector consumer");
    let path = consumer.join("project.json");

    for options in [
        vec!["--as=build"],
        vec!["--runtime-arg=--allow-all"],
        vec!["--runtime-arg=--allow-read=*"],
        vec!["--runtime-arg=--allow-env=*"],
        vec!["--package=@missing/plugin"],
        vec!["--entrypoint=./missing"],
    ] {
        let before = fs::read(&path).unwrap();
        let mut argv = vec!["plugin", "add", source];
        argv.extend(options.iter().copied());
        let output = fixture.run(&consumer, &argv);
        assert!(
            !output.status.success(),
            "accepted invalid selector/grant {options:?}"
        );
        assert_eq!(
            fs::read(&path).unwrap(),
            before,
            "modified config for {options:?}"
        );
    }

    let valid = success(&fixture.run(
        &consumer,
        &[
            "plugin",
            "add",
            source,
            "--as=selected-tool",
            "--runtime-arg=--allow-env=TOOL_MODE",
            "--runtime-arg=--allow-read=../explicit file.txt",
        ],
    ));
    assert!(valid.contains("--allow-env=TOOL_MODE"), "{valid}");
    let value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let args = value["lykn"]["plugins"]["commands"][0]["provider"]["runtimeArgs"]
        .as_array()
        .unwrap();
    assert!(args.iter().any(|arg| arg == "--allow-env=TOOL_MODE"));
    assert!(
        args.iter()
            .any(|arg| arg == "--allow-read=../explicit file.txt")
    );
}

#[test]
fn explicit_path_grants_are_checked_from_consumer_root() {
    let fixture = Fixture::new();
    let provider = fixture.provider("root-scope-tool", "root-scope provider");
    let consumer = fixture.consumer("consumer", "root-scope consumer");
    let manifest = consumer.join("project.json");
    let before = fs::read(&manifest).unwrap();
    let source = provider.to_str().unwrap();

    for option in [
        "--runtime-arg=--allow-read=/tmp/..",
        "--runtime-arg=--allow-write=/usr/..",
        "--runtime-arg=--allow-read=/private/tmp/../..",
    ] {
        let rejected = fixture.run(&consumer, &["plugin", "add", source, option, "--dry-run"]);
        assert_failure(&rejected, 2, "resolves to the filesystem root");
        assert_eq!(fs::read(&manifest).unwrap(), before, "accepted {option}");
    }

    let preview = fixture.run(
        &consumer,
        &[
            "plugin",
            "add",
            source,
            "--runtime-arg=--allow-read=.",
            "--dry-run",
        ],
    );
    let preview = success(&preview);
    assert!(preview.contains("runtime grants: "), "{preview}");
    assert!(
        preview.contains(&format!(
            "consumer-root interpretation: . => {}",
            consumer.display()
        )),
        "{preview}"
    );
    assert_eq!(fs::read(&manifest).unwrap(), before);

    success(&fixture.run(
        &consumer,
        &["plugin", "add", source, "--runtime-arg=--allow-read=."],
    ));
    let configured: Value = serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
    assert!(
        configured["lykn"]["plugins"]["commands"][0]["provider"]["runtimeArgs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|argument| argument == "--allow-read=.")
    );
}

#[test]
fn admitted_provider_runtime_denies_ungranted_resources_and_accepts_scoped_grants() {
    let fixture = Fixture::new();
    let provider = fixture.provider("probe-tool", "permission provider");
    let consumer_default = fixture.consumer("default-consumer", "default permission consumer");
    let consumer_scoped = fixture.consumer("scoped-consumer", "scoped permission consumer");
    let package = provider.join("packages/probe-tool");
    let private_read = package.join("private.txt");
    let scoped_write_path = consumer_scoped.join("probe-output.txt");
    let script = format!(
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
        (Deno:exit 2)))))
"#,
        private_read.display(),
        scoped_write_path.display()
    );
    fs::write(package.join("cli.lykn"), script).unwrap();
    fs::write(&private_read, "private-provider-value").unwrap();
    fixture.build_provider(&provider, false);

    let provider_source = provider.to_str().unwrap();
    success(&fixture.run(&consumer_default, &["plugin", "add", provider_source]));

    for (action, diagnostic) in [
        ("env", "Requires env access"),
        ("read", "Requires read access"),
        ("write", "Requires write access"),
        ("net", "Requires net access"),
    ] {
        let denied = fixture.run(&consumer_default, &["probe-tool", action]);
        assert_failure(&denied, 1, diagnostic);
        assert!(
            stdout(&denied).is_empty(),
            "denied {action} probe produced output: {}",
            stdout(&denied)
        );
    }
    assert!(
        !scoped_write_path.exists(),
        "denied write created its target"
    );

    let scoped_read = format!("--runtime-arg=--allow-read={}", private_read.display());
    let write_grant = format!(
        "--runtime-arg=--allow-write={}",
        scoped_write_path.display()
    );
    let env_grant = "--runtime-arg=--allow-env=ARC06_SECRET";
    success(&fixture.run(
        &consumer_scoped,
        &[
            "plugin",
            "add",
            provider_source,
            &scoped_read,
            &write_grant,
            env_grant,
        ],
    ));
    let env = fixture.run_with_env(
        &consumer_scoped,
        &["probe-tool", "env"],
        "ARC06_SECRET",
        "fixture-secret",
    );
    success(&env);
    assert_eq!(stdout(&env).trim(), "fixture-secret");
    let read = fixture.run(&consumer_scoped, &["probe-tool", "read"]);
    success(&read);
    assert_eq!(stdout(&read).trim(), "private-provider-value");
    let write = fixture.run(&consumer_scoped, &["probe-tool", "write"]);
    success(&write);
    assert_eq!(fs::read(&scoped_write_path).unwrap(), b"bounded-write");
}

#[test]
fn malformed_unselected_and_selected_network_metadata_refuse_without_mutation() {
    let fixture = Fixture::new();
    let provider = fixture.provider("port-probe", "malformed metadata provider");
    let metadata_path = provider.join("packages/port-probe/deno.json");
    let mut metadata: Value = serde_json::from_slice(&fs::read(&metadata_path).unwrap()).unwrap();
    metadata["lykn"]["plugin"]["commands"] = json!([
        {"name":"selected","entrypoint":"./cli"},
        {
            "name":"malformed",
            "entrypoint":"./cli",
            "capabilities":[{"kind":"net","host":"example.org:+80"}]
        }
    ]);
    fs::write(
        &metadata_path,
        serde_json::to_vec_pretty(&metadata).unwrap(),
    )
    .unwrap();

    let consumer = fixture.consumer("consumer", "malformed metadata consumer");
    let project = consumer.join("project.json");
    let original = fs::read(&project).unwrap();
    let cache_before = fixture.cache_inventory();
    let lock = consumer.join("lykn.plugins.lock.json");
    assert!(!lock.exists());
    for command in ["selected", "malformed"] {
        let refused = fixture.run(
            &consumer,
            &[
                "plugin",
                "add",
                provider.to_str().unwrap(),
                &format!("--command={command}"),
                "--dry-run",
            ],
        );
        assert_failure(&refused, 2, "capability network host");
        assert_eq!(fs::read(&project).unwrap(), original);
        assert_eq!(fixture.cache_inventory(), cache_before);
        assert!(!lock.exists());
        assert!(!consumer.join("target").exists());
    }
}

#[test]
fn malformed_selected_and_unselected_capability_metadata_stops_public_add() {
    let fixture = Fixture::new();
    let provider = fixture.provider("port-probe", "malformed capability provider");
    let metadata_path = provider.join("packages/port-probe/deno.json");
    let mut metadata: Value = serde_json::from_slice(&fs::read(&metadata_path).unwrap()).unwrap();
    metadata["lykn"]["plugin"]["commands"] = json!([
        {"name":"good","entrypoint":"./cli"},
        {
            "name":"bad-port",
            "entrypoint":"./cli",
            "capabilities":[{"kind":"net","host":"example.org:+80"}]
        }
    ]);
    fs::write(
        &metadata_path,
        serde_json::to_vec_pretty(&metadata).unwrap(),
    )
    .unwrap();
    let consumer = fixture.consumer("consumer", "malformed capability consumer");
    let project = consumer.join("project.json");
    let original = fs::read(&project).unwrap();
    let cache_before = fixture.cache_inventory();
    let lock = consumer.join("lykn.plugins.lock.json");
    assert!(!lock.exists());

    for selector in ["--command=good", "--command=bad-port"] {
        let refused = fixture.run(
            &consumer,
            &["plugin", "add", provider.to_str().unwrap(), selector],
        );
        assert_failure(&refused, 2, "capability network host");
        assert_eq!(fs::read(&project).unwrap(), original);
        assert_eq!(fixture.cache_inventory(), cache_before);
        assert!(!lock.exists());
        assert!(!consumer.join("target").exists());
    }
}

#[test]
fn package_ambiguity_requires_exact_selectors_and_profiles_leave_bare_exports_available() {
    let fixture = Fixture::new();
    let provider = fixture.provider("first-tool", "multi provider");
    let package_dir = provider.join("packages/first-tool");
    let package_path = package_dir.join("deno.json");
    let package_text = fs::read_to_string(&package_path).unwrap();
    let exports = package_text.replace(
        "\"./cli\": \"./cli.lykn\"",
        "\"./cli\": \"./cli.lykn\",\n    \"./extra\": \"./extra.lykn\"",
    );
    let entrypoints = exports.replace(
        "\"entrypoints\": [\"./cli\"]",
        "\"entrypoints\": [\"./extra\", \"./cli\"]",
    );
    fs::write(&package_path, entrypoints).unwrap();
    fs::copy(package_dir.join("cli.lykn"), package_dir.join("extra.lykn")).unwrap();

    let second_dir = provider.join("packages/second-tool");
    fs::create_dir_all(second_dir.join("templates")).unwrap();
    fs::copy(package_dir.join("mod.lykn"), second_dir.join("mod.lykn")).unwrap();
    fs::copy(package_dir.join("cli.lykn"), second_dir.join("cli.lykn")).unwrap();
    fs::copy(
        package_dir.join("templates/greeting.txt"),
        second_dir.join("templates/greeting.txt"),
    )
    .unwrap();
    fs::write(
        second_dir.join("deno.json"),
        r#"{"name":"@your-scope/second-tool","version":"0.1.0","exports":{".":"./mod.lykn","./cli":"./cli.lykn"},"lykn":{"kind":"tooling","plugin":{"version":1,"entrypoints":["./cli"],"assets":["templates/greeting.txt"]}}}"#,
    )
    .unwrap();
    let root_manifest = provider.join("project.json");
    let mut workspace: Value = serde_json::from_slice(&fs::read(&root_manifest).unwrap()).unwrap();
    workspace["workspace"]
        .as_array_mut()
        .unwrap()
        .push(json!("./packages/second-tool"));
    workspace["workspace"].as_array_mut().unwrap().reverse();
    fs::write(
        &root_manifest,
        serde_json::to_vec_pretty(&workspace).unwrap(),
    )
    .unwrap();

    let consumer = fixture.consumer("consumer", "multi consumer");
    let source = provider.to_str().unwrap();
    let original = fs::read(consumer.join("project.json")).unwrap();
    let ambiguous_packages = fixture.run(&consumer, &["plugin", "add", source]);
    assert_failure(&ambiguous_packages, 2, "multiple eligible packages");
    assert!(
        stderr(&ambiguous_packages).contains("@your-scope/first-tool, @your-scope/second-tool"),
        "{}",
        stderr(&ambiguous_packages)
    );
    assert_eq!(fs::read(consumer.join("project.json")).unwrap(), original);
    success(&fixture.run(
        &consumer,
        &["plugin", "add", source, "--package=@your-scope/first-tool"],
    ));
    let defaulted: Value =
        serde_json::from_slice(&fs::read(consumer.join("project.json")).unwrap()).unwrap();
    assert_eq!(
        defaulted["lykn"]["plugins"]["commands"][0]["provider"]["entrypoint"],
        "./cli"
    );
    assert_eq!(
        defaulted["lykn"]["plugins"]["commands"][0]["summary"],
        "Greet a person"
    );

    let extra_consumer = fixture.consumer("extra", "extra consumer");
    success(&fixture.run(
        &extra_consumer,
        &[
            "plugin",
            "add",
            source,
            "--package=@your-scope/first-tool",
            "--entrypoint=./extra",
            "--as=extra-tool",
        ],
    ));
    let installed: Value =
        serde_json::from_slice(&fs::read(extra_consumer.join("project.json")).unwrap()).unwrap();
    assert_eq!(
        installed["lykn"]["plugins"]["commands"][0]["name"],
        "extra-tool"
    );
    assert_eq!(
        installed["lykn"]["plugins"]["commands"][0]["provider"]["entrypoint"],
        "./extra"
    );

    let selected_consumer = fixture.consumer("selected", "selected consumer");
    success(&fixture.run(
        &selected_consumer,
        &["plugin", "add", source, "--package=@your-scope/second-tool"],
    ));
    let selected: Value =
        serde_json::from_slice(&fs::read(selected_consumer.join("project.json")).unwrap()).unwrap();
    assert_eq!(
        selected["lykn"]["plugins"]["commands"][0]["provider"]["package"],
        "@your-scope/second-tool"
    );
}

#[test]
#[cfg(unix)]
fn existing_build_rejects_missing_escaped_and_changed_assets_before_spawn() {
    use std::os::unix::fs::symlink;

    let fixture = Fixture::new();
    let provider = fixture.provider("asset-tool", "asset provider");
    fixture.build_provider(&provider, false);
    let consumer = fixture.consumer("consumer", "asset consumer");
    let source = provider.to_str().unwrap();
    success(&fixture.run(&consumer, &["plugin", "add", source]));
    let built_asset = provider.join("target/lykn/build/asset-tool/templates/greeting.txt");
    let source_asset = provider.join("packages/asset-tool/templates/greeting.txt");
    let output = provider.join("target/lykn/build/asset-tool/cli.js");

    let original_asset = fs::read(&built_asset).unwrap();
    fs::remove_file(&built_asset).unwrap();
    assert_failure(
        &fixture.run(&consumer, &["asset-tool"]),
        2,
        "built plugin asset is missing",
    );
    assert!(!built_asset.exists());
    fixture.build_provider(&provider, false);

    fs::write(&source_asset, b"Changed after build\n").unwrap();
    assert_failure(
        &fixture.run(&consumer, &["asset-tool"]),
        2,
        "differs from the admitted source asset",
    );
    fs::write(&source_asset, &original_asset).unwrap();
    fixture.build_provider(&provider, false);

    let outside = fixture.root.join("outside asset.txt");
    fs::write(&outside, b"outside\n").unwrap();
    fs::remove_file(&built_asset).unwrap();
    symlink(&outside, &built_asset).unwrap();
    assert_failure(
        &fixture.run(&consumer, &["asset-tool"]),
        2,
        "resolves outside provider build output",
    );
    assert!(output.is_file(), "build output was changed by invocation");
}

#[test]
fn comma_asset_paths_refuse_narrow_grant_without_manifest_or_cache_changes() {
    let fixture = Fixture::new();
    let created_provider = fixture.provider("comma-tool", "provider parent");
    let comma_parent = fixture.root.join("provider,comma");
    fs::rename(created_provider.parent().unwrap(), &comma_parent).unwrap();
    let provider = comma_parent.join("comma-tool");
    let consumer = fixture.consumer("consumer", "comma consumer");
    let original = fs::read(consumer.join("project.json")).unwrap();
    let cache_before = fixture.cache_inventory();
    let output = fixture.run(&consumer, &["plugin", "add", provider.to_str().unwrap()]);
    assert_failure(
        &output,
        2,
        "contains a comma and cannot be represented as a narrow Deno read grant",
    );
    assert_eq!(fs::read(consumer.join("project.json")).unwrap(), original);
    assert_eq!(fixture.cache_inventory(), cache_before);
    assert!(!fs::read_dir(&consumer).unwrap().any(|entry| {
        entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .ends_with(".tmp")
    }));
}

#[test]
fn registry_only_add_flags_and_offline_preconditions_fail_before_mutation() {
    let fixture = Fixture::new();
    let consumer = fixture.consumer("consumer", "registry consumer");
    let project = consumer.join("project.json");
    let original = fs::read(&project).unwrap();

    let no_lock = fixture.run(
        &consumer,
        &["plugin", "add", "jsr:@scope/tool@1.2.3", "--offline"],
    );
    assert_failure(&no_lock, 2, "offline add requires a matching prepared lock");
    assert_eq!(fs::read(&project).unwrap(), original);
    assert!(!consumer.join("target").exists());
    assert!(!consumer.join("lykn.plugins.lock.json").exists());

    let package_flag = fixture.run(
        &consumer,
        &[
            "plugin",
            "add",
            "jsr:@scope/tool@1.2.3",
            "--package=@scope/tool",
        ],
    );
    assert_failure(&package_flag, 2, "--package is local-source-only");
    assert_eq!(fs::read(&project).unwrap(), original);

    let non_jsr = fixture.run(&consumer, &["plugin", "add", "jsr:@scope/tool@^1.2.3"]);
    assert_failure(&non_jsr, 2, "one exact `jsr:@scope/package@X.Y.Z` pin");
    assert_eq!(fs::read(&project).unwrap(), original);

    let provider = fixture.provider("local-tool", "local provider");
    let dependency = fixture.run(
        &consumer,
        &[
            "plugin",
            "add",
            provider.to_str().unwrap(),
            "--dependency=alias",
        ],
    );
    assert_failure(
        &dependency,
        2,
        "--dependency and --offline are available only",
    );
    assert_eq!(fs::read(&project).unwrap(), original);
    assert!(!consumer.join("target").exists());
    assert!(!consumer.join("lykn.plugins.lock.json").exists());
}
