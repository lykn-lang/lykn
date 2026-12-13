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
            .prefix("plugin-create ")
            .tempdir()
            .expect("create isolated plugin-create fixture");
        let root = temp.path().canonicalize().expect("canonical fixture root");
        assert!(
            !root.starts_with(Path::new(env!("CARGO_MANIFEST_DIR"))),
            "cold fixture must live outside the checkout"
        );
        let work = root.join("empty-cwd");
        fs::create_dir(&work).expect("create empty invocation directory");
        let bin_dir = root.join("bin");
        fs::create_dir(&bin_dir).expect("create copied CLI directory");
        let lykn = bin_dir.join("lykn");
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
            assert_success(&copy);
        }
        #[cfg(not(unix))]
        fs::copy(env!("CARGO_BIN_EXE_lykn"), &lykn).expect("copy built Lykn executable");
        let cache = root.join("deno-cache");
        fs::create_dir(&cache).expect("create isolated Deno cache");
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
            .expect("run lykn CLI")
    }

    fn compile(&self, source: &Path, output: &Path) {
        let result = Command::new(env!("CARGO_BIN_EXE_lykn"))
            .args(["compile"])
            .arg(source)
            .arg("--output")
            .arg(output)
            .current_dir(&self.root)
            .stdin(Stdio::null())
            .output()
            .expect("compile bundled Lykn fixture");
        assert_success(&result);
    }

    fn build_generator(&self) -> PathBuf {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("bundled/plugin-create");
        let project = self.root.join("bundled-provider");
        copy_tree(&source, &project);
        let build = self.run(&project, &["build"]);
        assert_success(&build);
        let bundle = project.join("target/lykn/build/plugin-create");
        for relative in [
            "mod.js",
            "cli.js",
            "templates/package-mod.lykn.tmpl",
            "templates/package-cli.lykn.tmpl",
            "templates/mod_test.lykn.tmpl",
        ] {
            assert!(bundle.join(relative).is_file(), "missing built {relative}");
        }
        self.compile(
            &project.join("tests/name-check.lykn"),
            &bundle.join("name-check.js"),
        );
        bundle
    }

    fn cache_inventory(&self) -> Vec<String> {
        fn visit(root: &Path, current: &Path, items: &mut Vec<String>) {
            for entry in fs::read_dir(current).expect("read Deno cache inventory") {
                let entry = entry.expect("read Deno cache entry");
                let path = entry.path();
                let relative = path.strip_prefix(root).expect("relative cache entry");
                items.push(relative.to_string_lossy().into_owned());
                if entry
                    .file_type()
                    .expect("inspect Deno cache entry")
                    .is_dir()
                {
                    visit(root, &path, items);
                }
            }
        }

        let mut items = Vec::new();
        visit(&self.cache, &self.cache, &mut items);
        items.sort();
        items
    }

    fn assert_failed(output: &Output, code: i32, message: &str) {
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(
            output.status.code(),
            Some(code),
            "stdout={}\nstderr={stderr}",
            String::from_utf8_lossy(&output.stdout)
        );
        assert!(stderr.contains(message), "stderr was: {stderr}");
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if std::thread::panicking()
            && let Some(temp) = self.temp.take()
        {
            let path = temp.keep();
            eprintln!("preserved plugin-create evidence: {}", path.display());
        }
    }
}

fn assert_success(output: &Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "status={:?}\nstdout={stdout}\nstderr={stderr}",
        output.status.code()
    );
    stdout.into_owned()
}

fn report_process(label: &str, output: &Output) {
    eprintln!(
        "{label}: status={:?}\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn paths_under(root: &Path) -> Vec<String> {
    fn visit(root: &Path, current: &Path, paths: &mut Vec<String>) {
        for entry in fs::read_dir(current).expect("read generated tree") {
            let entry = entry.expect("read generated entry");
            let path = entry.path();
            let relative = path.strip_prefix(root).expect("relative generated path");
            paths.push(relative.to_string_lossy().replace('\\', "/"));
            if entry.file_type().expect("inspect generated entry").is_dir() {
                visit(root, &path, paths);
            }
        }
    }
    let mut paths = Vec::new();
    visit(root, root, &mut paths);
    paths.sort();
    paths
}

fn copy_tree(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).expect("create copied bundled project directory");
    for entry in fs::read_dir(source).expect("read bundled project directory") {
        let entry = entry.expect("read bundled project entry");
        let name = entry.file_name();
        if matches!(name.to_str(), Some("target" | ".git" | "node_modules")) {
            continue;
        }
        let from = entry.path();
        let to = destination.join(name);
        let kind = fs::symlink_metadata(&from)
            .expect("inspect bundled project entry")
            .file_type();
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            copy_tree(&from, &to);
        } else if kind.is_file() {
            fs::copy(from, to).expect("copy bundled project file");
        }
    }
}

#[test]
fn create_is_cold_source_only_and_runs_the_generated_project() {
    let fixture = Fixture::new();
    let parent = fixture.root.join("parent space 雪");
    fs::create_dir(&parent).unwrap();
    fs::write(parent.join("sibling.txt"), "preserve sibling\n").unwrap();

    let cache_before = fixture.cache_inventory();
    assert!(
        cache_before.is_empty(),
        "fresh DENO_DIR was not empty: {cache_before:?}"
    );
    eprintln!("DENO_DIR before cold create: {cache_before:?}");

    let output = fixture.run(
        &fixture.work,
        &[
            "plugin",
            "create",
            "weather-tool",
            "--path",
            parent.to_str().unwrap(),
        ],
    );
    let cache_after = fixture.cache_inventory();
    eprintln!("DENO_DIR immediately after cold create: {cache_after:?}");
    let create_transcript = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !create_transcript.contains("Download https://"),
        "cold create attempted a remote dependency fetch: {create_transcript}"
    );
    let stdout = assert_success(&output);
    assert!(
        stdout.contains("Created source plugin project"),
        "stdout was: {stdout}"
    );
    for next_step in [
        "Next steps",
        "lykn build",
        "lykn test",
        "lykn dist",
        "README.md",
    ] {
        assert!(
            stdout.contains(next_step),
            "missing next step {next_step}: {stdout}"
        );
    }
    let project = parent.join("weather-tool");
    let project_json: serde_json::Value =
        serde_json::from_slice(&fs::read(project.join("project.json")).unwrap()).unwrap();
    assert_eq!(
        project_json["imports"]["@your-scope/weather-tool"],
        "./target/lykn/build/weather-tool/mod.js"
    );
    assert_eq!(
        project_json["imports"]["@your-scope/weather-tool/"],
        "./target/lykn/build/weather-tool/"
    );
    assert_eq!(
        fs::read(parent.join("sibling.txt")).unwrap(),
        b"preserve sibling\n"
    );
    assert_eq!(
        paths_under(&project),
        [
            ".gitignore",
            "LICENSE",
            "README.md",
            "packages",
            "packages/weather-tool",
            "packages/weather-tool/cli.lykn",
            "packages/weather-tool/deno.json",
            "packages/weather-tool/mod.lykn",
            "packages/weather-tool/templates",
            "packages/weather-tool/templates/greeting.txt",
            "project.json",
            "test",
            "test/mod_test.lykn",
        ]
    );
    assert!(!project.join(".git").exists());
    assert!(!project.join("bin/lykn").exists());
    assert!(!project.join("deno.lock").exists());
    let ignore = fs::read_to_string(project.join(".gitignore")).unwrap();
    assert_eq!(ignore, "/target/\n/project.local.json\n");
    assert!(!ignore.contains("deno.lock"));
    assert!(!ignore.contains("lykn.plugins.lock.json"));
    let child_readme = fs::read_to_string(project.join("README.md")).unwrap();
    for section in [
        "lykn build",
        "lykn test",
        "test-command",
        "inspect",
        "help",
        "lykn dist",
    ] {
        assert!(
            child_readme.contains(section),
            "child README omits {section}"
        );
    }
    assert!(!child_readme.contains("create another"));
    assert!(
        child_readme.contains("commit the real lock"),
        "child README does not explain lock ownership"
    );
    assert!(
        fs::read_to_string(project.join("LICENSE"))
            .unwrap()
            .starts_with("Apache License\nVersion 2.0")
    );

    let build = fixture.run(&project, &["build"]);
    assert_success(&build);
    let tests = fixture.run(&project, &["test"]);
    assert_success(&tests);
    let test_receipt = format!(
        "{}\n{}",
        String::from_utf8_lossy(&tests.stdout),
        String::from_utf8_lossy(&tests.stderr)
    );
    eprintln!("generated DSL test receipt:\n{test_receipt}");
    for name in [
        "weather-tool: greeting",
        "weather-tool: default-name greeting",
        "weather-tool: Unicode greeting",
        "weather-tool: empty-name greeting",
    ] {
        assert!(
            test_receipt.contains(name),
            "missing test result {name}: {test_receipt}"
        );
    }
    assert!(
        test_receipt.contains("ok | 4 passed | 0 failed"),
        "unexpected DSL denominator: {test_receipt}"
    );
    assert!(
        project.join("deno.lock").is_file(),
        "resolved test graph did not create its lock"
    );

    let lint = fixture.run(&project, &["lint", "packages/weather-tool", "test"]);
    assert_success(&lint);

    let entry = project.join("target/lykn/build/weather-tool/cli.js");
    let source_run = fixture.run(
        &project,
        &[
            "run",
            "--allow-read=target/lykn/build/weather-tool/templates",
            "packages/weather-tool/cli.lykn",
            "test-command",
            "Ada",
        ],
    );
    let stdout = assert_success(&source_run);
    assert!(stdout.contains("weather-tool: Hello, Ada!"), "{stdout}");

    let run = fixture.run(
        &project,
        &[
            "run",
            "--allow-read=target/lykn/build/weather-tool/templates",
            entry.to_str().unwrap(),
            "test-command",
            "Ada",
        ],
    );
    let stdout = assert_success(&run);
    assert!(stdout.contains("weather-tool: Hello, Ada!"), "{stdout}");

    let inspect = fixture.run(
        &project,
        &[
            "run",
            "--allow-env=LYKN,LYKN_PLUGIN_CONTEXT",
            entry.to_str().unwrap(),
            "inspect",
            "",
            "two words",
            "λ",
            "--frozen=false",
        ],
    );
    let stdout = assert_success(&inspect);
    let inspection: serde_json::Value = serde_json::from_str(stdout.trim()).unwrap();
    assert_eq!(
        inspection,
        serde_json::json!({
            "packageName": "@your-scope/weather-tool",
            "args": ["inspect", "", "two words", "λ", "--frozen=false"],
            "context": null,
        })
    );

    let no_read = fixture.run(
        &project,
        &["run", entry.to_str().unwrap(), "test-command", "Ada"],
    );
    let stderr = String::from_utf8_lossy(&no_read.stderr);
    assert_eq!(no_read.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("Requires read access"), "{stderr}");
    assert!(stderr.contains("templates/greeting.txt"), "{stderr}");

    for (extra, expected) in [
        (&["test-command"][..], "weather-tool: Hello, World!"),
        (&["test-command", ""][..], "weather-tool: Hello, !"),
        (&["test-command", "雪"][..], "weather-tool: Hello, 雪!"),
    ] {
        let mut args = vec![
            "run",
            "--allow-read=target/lykn/build/weather-tool/templates",
            entry.to_str().unwrap(),
        ];
        args.extend_from_slice(extra);
        let output = fixture.run(&project, &args);
        let stdout = assert_success(&output);
        assert!(stdout.contains(expected), "{stdout}");
    }
    let unknown = fixture.run(&project, &["run", entry.to_str().unwrap(), "not-a-command"]);
    let stderr = String::from_utf8_lossy(&unknown.stderr);
    assert_eq!(unknown.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("unknown command not-a-command"), "{stderr}");

    let quiet = fixture.run(&project, &["run", "packages/weather-tool/mod.lykn"]);
    assert_success(&quiet);
    assert!(quiet.stdout.is_empty());
    assert!(quiet.stderr.is_empty());

    let dist = fixture.run(&project, &["dist"]);
    assert_success(&dist);
    let staged = project.join("target/lykn/dist/weather-tool");
    assert!(staged.join("mod.js").is_file());
    assert!(staged.join("cli.js").is_file());
    assert_eq!(
        fs::read(staged.join("templates/greeting.txt")).unwrap(),
        b"Hello,\n"
    );
    let descriptor: serde_json::Value =
        serde_json::from_slice(&fs::read(staged.join("lykn-plugin.json")).unwrap()).unwrap();
    assert_eq!(descriptor["entrypoints"]["./cli"], "./cli.js");
    assert_eq!(descriptor["assets"][0], "templates/greeting.txt");

    let staged_run = Command::new("deno")
        .args([
            "run",
            "--no-prompt",
            "--config=target/lykn/dist/weather-tool/deno.json",
            &format!("--allow-read={}", staged.join("templates").display()),
            "target/lykn/dist/weather-tool/cli.js",
            "test-command",
            "Ada",
        ])
        .current_dir(&project)
        .env("DENO_DIR", &fixture.cache)
        .env_remove("LYKN_PLUGIN_CONTEXT")
        .stdin(Stdio::null())
        .output()
        .expect("run the staged JavaScript CLI");
    let stdout = assert_success(&staged_run);
    assert!(stdout.contains("weather-tool: Hello, Ada!"), "{stdout}");
}

#[test]
fn generated_command_hint_respects_128_byte_renderer_boundary() {
    let fixture = Fixture::new();
    for length in [128, 129] {
        let name = "a".repeat(length);
        let parent = fixture.root.join(format!("parent-{length}"));
        fs::create_dir(&parent).unwrap();
        let output = fixture.run(
            &fixture.work,
            &[
                "plugin",
                "create",
                &name,
                "--path",
                parent.to_str().unwrap(),
            ],
        );
        assert_success(&output);
        let metadata: serde_json::Value = serde_json::from_slice(
            &fs::read(
                parent
                    .join(&name)
                    .join("packages")
                    .join(&name)
                    .join("deno.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(metadata["lykn"]["plugin"]["version"], 2);
        if length == 128 {
            assert_eq!(
                metadata["lykn"]["plugin"]["commands"]
                    .as_array()
                    .unwrap()
                    .len(),
                1
            );
            assert_eq!(metadata["lykn"]["plugin"]["commands"][0]["name"], name);
            assert_eq!(
                metadata["lykn"]["plugin"]["commands"][0]["entrypoint"],
                "./cli"
            );
            assert_eq!(
                metadata["lykn"]["plugin"]["commands"][0]["summary"],
                "Greet a person"
            );
        } else {
            assert_eq!(
                metadata["lykn"]["plugin"]["commands"],
                serde_json::json!([])
            );
        }
    }
}

#[test]
fn bundled_generator_build_and_dist_admit_its_own_v2_metadata() {
    let fixture = Fixture::new();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("bundled/plugin-create");
    let provider = fixture.root.join("bundled-generator-provider");
    copy_tree(&source, &provider);

    let build = fixture.run(&provider, &["build"]);
    assert_success(&build);
    assert!(
        provider
            .join("target/lykn/build/plugin-create/cli.js")
            .is_file()
    );

    let dist = fixture.run(&provider, &["dist"]);
    assert_success(&dist);
    let descriptor_path = provider.join("target/lykn/dist/plugin-create/lykn-plugin.json");
    let descriptor: serde_json::Value =
        serde_json::from_slice(&fs::read(&descriptor_path).unwrap()).unwrap();
    assert_eq!(descriptor["version"], 2);
    assert_eq!(descriptor["entrypoints"]["./cli"], "./cli.js");
    assert!(
        descriptor["assets"]
            .as_array()
            .unwrap()
            .iter()
            .any(|asset| { asset == "templates/package-deno.json" })
    );
    assert!(
        descriptor.get("commands").is_none() || descriptor["commands"] == serde_json::json!([])
    );
}

#[test]
fn public_js_compiler_emission_is_invoked_by_the_same_rust_plugin_host() {
    let fixture = Fixture::new();
    let starter_parent = fixture.root.join("starter");
    fs::create_dir(&starter_parent).unwrap();
    let created = fixture.run(
        &fixture.work,
        &[
            "plugin",
            "create",
            "weather-tool",
            "--path",
            starter_parent.to_str().unwrap(),
        ],
    );
    assert_success(&created);
    let starter = starter_parent.join("weather-tool");
    let native_provider = fixture.root.join("native-provider");
    let js_provider = fixture.root.join("js-provider");
    copy_tree(&starter, &native_provider);
    copy_tree(&starter, &js_provider);

    let runtime_sources = [
        "packages/weather-tool/cli.lykn",
        "packages/weather-tool/mod.lykn",
        "packages/weather-tool/deno.json",
        "packages/weather-tool/templates/greeting.txt",
    ];
    let source_bytes = runtime_sources.map(|relative| fs::read(starter.join(relative)).unwrap());
    for relative in runtime_sources {
        assert_eq!(
            fs::read(native_provider.join(relative)).unwrap(),
            fs::read(js_provider.join(relative)).unwrap(),
            "provider source/metadata diverged at {relative}"
        );
    }

    let native_build = fixture.run(&native_provider, &["build"]);
    assert_success(&native_build);
    let native_output = native_provider.join("target/lykn/build/weather-tool");
    assert!(native_output.join("cli.js").is_file());
    assert!(native_output.join("mod.js").is_file());
    let native_asset = fs::read(native_output.join("templates/greeting.txt")).unwrap();
    assert_eq!(native_asset, b"Hello,\n");

    let compiler_module = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packages/lang/mod.js")
        .canonicalize()
        .unwrap();
    let compiler_url = url::Url::from_file_path(&compiler_module).unwrap();
    let adapter_source = format!(
        r#"(import "{compiler_url}" (lykn))
(Deno:mkdirSync "./target/lykn/build/weather-tool/templates" (obj :recursive true))
(Deno:writeTextFileSync "./target/lykn/build/weather-tool/mod.js" (lykn (Deno:readTextFileSync "./packages/weather-tool/mod.lykn")))
(Deno:writeTextFileSync "./target/lykn/build/weather-tool/cli.js" (lykn (Deno:readTextFileSync "./packages/weather-tool/cli.lykn")))
(Deno:copyFileSync "./packages/weather-tool/deno.json" "./target/lykn/build/weather-tool/deno.json")
(Deno:copyFileSync "./packages/weather-tool/templates/greeting.txt" "./target/lykn/build/weather-tool/templates/greeting.txt")
"#
    );
    let adapter_lykn = js_provider.join("target/emit-runtime.lykn");
    let adapter_js = js_provider.join("target/emit-runtime.js");
    fs::create_dir_all(adapter_lykn.parent().unwrap()).unwrap();
    fs::write(&adapter_lykn, adapter_source).unwrap();
    fixture.compile(&adapter_lykn, &adapter_js);
    let compiler_package = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packages/lang")
        .canonicalize()
        .unwrap();
    let read_scope = format!(
        "--allow-read={},{}",
        compiler_package.display(),
        js_provider.display()
    );
    let write_scope = format!("--allow-write={}", js_provider.join("target").display());
    let js_emit = Command::new("deno")
        .args(["run", "--no-prompt", "--config"])
        .arg(compiler_package.join("deno.json"))
        .arg("--lock")
        .arg(compiler_package.join("deno.lock"))
        .args(["--frozen-lockfile=true"])
        .arg(read_scope)
        .arg(write_scope)
        .arg(&adapter_js)
        .current_dir(&js_provider)
        .env("DENO_DIR", &fixture.cache)
        .stdin(Stdio::null())
        .output()
        .expect("run Lykn adapter using the public JS compiler API");
    assert_success(&js_emit);

    let js_output = js_provider.join("target/lykn/build/weather-tool");
    let js_cli = fs::read(js_output.join("cli.js")).unwrap();
    let js_mod = fs::read(js_output.join("mod.js")).unwrap();
    assert!(String::from_utf8_lossy(&js_cli).contains("templates/greeting.txt"));
    assert!(String::from_utf8_lossy(&js_mod).contains("function greet"));
    assert_eq!(
        fs::read(js_output.join("templates/greeting.txt")).unwrap(),
        native_asset
    );
    assert_eq!(
        fs::read(js_output.join("deno.json")).unwrap(),
        source_bytes[2]
    );

    for (provider, frontend) in [
        (&native_provider, "native"),
        (&js_provider, "public JS API"),
    ] {
        let consumer = fixture.root.join(format!("{frontend}-consumer"));
        let nested = consumer.join("packages/consumer/nested");
        fs::create_dir_all(&nested).unwrap();
        fs::create_dir_all(&consumer).unwrap();
        fs::write(
            consumer.join("project.json"),
            br#"{"imports":{},"lykn":{"plugins":{"version":1,"commands":[]}}}"#,
        )
        .unwrap();
        let runtime_paths = [
            provider.join("target/lykn/build/weather-tool/cli.js"),
            provider.join("target/lykn/build/weather-tool/mod.js"),
        ];
        let runtime_before = runtime_paths.each_ref().map(|path| fs::read(path).unwrap());
        let provider_path = provider.to_str().unwrap();
        let added = fixture.run(
            &nested,
            &["plugin", "add", provider_path, "--as", "weather-tool"],
        );
        assert_success(&added);
        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(consumer.join("project.json")).unwrap()).unwrap();
        assert_eq!(
            manifest["lykn"]["plugins"]["commands"][0]["provider"]["buildPolicy"],
            "existing"
        );
        let runtime_after_add = runtime_paths.each_ref().map(|path| fs::read(path).unwrap());
        assert_eq!(
            runtime_after_add, runtime_before,
            "add rewrote {frontend} JS"
        );

        let invoked = fixture.run(&nested, &["weather-tool", "test-command", "Ada"]);
        let stdout = assert_success(&invoked);
        assert!(stdout.contains("weather-tool: Hello, Ada!"), "{stdout}");
        let runtime_after_greeting = runtime_paths.each_ref().map(|path| fs::read(path).unwrap());
        assert_eq!(
            runtime_after_greeting, runtime_before,
            "host rewrote {frontend} JS"
        );

        let inspect = fixture.run(
            &nested,
            &[
                "weather-tool",
                "inspect",
                "",
                "two words",
                "λ",
                "--frozen=false",
            ],
        );
        let inspect_stdout = assert_success(&inspect);
        let inspection: serde_json::Value = serde_json::from_str(inspect_stdout.trim()).unwrap();
        assert_eq!(inspection["packageName"], "@your-scope/weather-tool");
        assert_eq!(
            inspection["args"],
            serde_json::json!(["inspect", "", "two words", "λ", "--frozen=false"])
        );
        assert_eq!(
            inspection["context"],
            serde_json::json!({
                "version": 1,
                "command": "weather-tool",
                "projectRoot": consumer.canonicalize().unwrap().display().to_string(),
                "invocationCwd": nested.canonicalize().unwrap().display().to_string(),
                "lyknExecutable": fs::canonicalize(&fixture.lykn).unwrap().display().to_string()
            })
        );
        let runtime_after_inspect = runtime_paths.each_ref().map(|path| fs::read(path).unwrap());
        assert_eq!(
            runtime_after_inspect, runtime_before,
            "host rewrote {frontend} JS"
        );

        let unknown = fixture.run(&nested, &["weather-tool", "unknown-action"]);
        assert_eq!(
            unknown.status.code(),
            Some(2),
            "stdout={} stderr={}",
            String::from_utf8_lossy(&unknown.stdout),
            String::from_utf8_lossy(&unknown.stderr)
        );
        assert!(
            String::from_utf8_lossy(&unknown.stderr).contains("unknown command unknown-action"),
            "{}",
            String::from_utf8_lossy(&unknown.stderr)
        );
        let runtime_after_unknown = runtime_paths.each_ref().map(|path| fs::read(path).unwrap());
        assert_eq!(
            runtime_after_unknown, runtime_before,
            "host rewrote {frontend} JS"
        );
    }
}

#[test]
fn create_rejects_invalid_names_and_preserves_unowned_destinations() {
    let fixture = Fixture::new();
    let invalid = fixture.run(&fixture.work, &["plugin", "create", "../escape"]);
    assert_eq!(invalid.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&invalid.stderr).contains("must match [a-z][a-z0-9-]*"),
        "stderr was: {}",
        String::from_utf8_lossy(&invalid.stderr)
    );
    assert!(!fixture.root.join("escape").exists());

    let before_malformed = paths_under(&fixture.work);
    for (label, args) in [
        ("leading digit", &(["plugin", "create", "1tool"][..])),
        ("uppercase", &(["plugin", "create", "Upper"][..])),
        ("empty name", &(["plugin", "create", ""][..])),
        ("missing name", &(["plugin", "create"][..])),
        (
            "missing --path value",
            &(["plugin", "create", "missing-path", "--path"][..]),
        ),
        (
            "extra positional",
            &(["plugin", "create", "extra-tool", "unexpected"][..]),
        ),
    ] {
        let output = fixture.run(&fixture.work, args);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{label}: stdout={} stderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            !output.stderr.is_empty(),
            "{label} should have a named parser diagnostic"
        );
        assert_eq!(
            paths_under(&fixture.work),
            before_malformed,
            "{label} wrote output"
        );
    }

    let default = fixture.run(&fixture.work, &["plugin", "create", "default-tool"]);
    assert_success(&default);
    assert!(fixture.work.join("default-tool/project.json").is_file());
    assert!(!fixture.root.join("default-tool").exists());

    let parent = fixture.root.join("parent");
    fs::create_dir(&parent).unwrap();
    let existing = parent.join("already-there");
    fs::create_dir(&existing).unwrap();
    fs::write(existing.join("marker"), "keep\n").unwrap();
    let before = paths_under(&existing);
    let output = fixture.run(
        &fixture.work,
        &[
            "plugin",
            "create",
            "already-there",
            "--path",
            parent.to_str().unwrap(),
        ],
    );
    Fixture::assert_failed(&output, 1, "could not create destination");
    assert_eq!(paths_under(&existing), before);
    assert_eq!(fs::read(existing.join("marker")).unwrap(), b"keep\n");

    let file_destination = parent.join("occupied-file");
    fs::write(&file_destination, "keep file\n").unwrap();
    let output = fixture.run(
        &fixture.work,
        &[
            "plugin",
            "create",
            "occupied-file",
            "--path",
            parent.to_str().unwrap(),
        ],
    );
    Fixture::assert_failed(&output, 1, "could not create destination");
    assert_eq!(fs::read(file_destination).unwrap(), b"keep file\n");

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;

        let dangling_target = parent.join("dangling-target");
        let dangling = parent.join("dangling-link");
        symlink(&dangling_target, &dangling).unwrap();
        let output = fixture.run(
            &fixture.work,
            &[
                "plugin",
                "create",
                "dangling-link",
                "--path",
                parent.to_str().unwrap(),
            ],
        );
        Fixture::assert_failed(&output, 1, "could not create destination");
        assert!(
            fs::symlink_metadata(&dangling)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read_link(&dangling).unwrap(), dangling_target);
        assert!(!dangling_target.exists());
    }

    let file_parent = fixture.root.join("parent-file");
    fs::write(&file_parent, "unchanged\n").unwrap();
    let output = fixture.run(
        &fixture.work,
        &[
            "plugin",
            "create",
            "not-created",
            "--path",
            file_parent.to_str().unwrap(),
        ],
    );
    Fixture::assert_failed(&output, 2, "plugin parent is not a directory");
    assert_eq!(fs::read(file_parent).unwrap(), b"unchanged\n");

    let missing_parent = fixture.root.join("missing-parent");
    let output = fixture.run(
        &fixture.work,
        &[
            "plugin",
            "create",
            "not-created",
            "--path",
            missing_parent.to_str().unwrap(),
        ],
    );
    Fixture::assert_failed(&output, 2, "cannot resolve plugin destination parent");
    assert!(!missing_parent.exists());
}

#[test]
fn relative_path_uses_original_nested_invocation_directory() {
    let fixture = Fixture::new();
    let consumer = fixture.root.join("consumer");
    let nested = consumer.join("packages/app/nested");
    let relative_parent = consumer.join("packages/app/relative-parent");
    fs::create_dir_all(&nested).unwrap();
    fs::create_dir(&relative_parent).unwrap();
    fs::write(
        consumer.join("project.json"),
        r#"{"workspace":["./packages/app"],"imports":{}}"#,
    )
    .unwrap();
    fs::write(
        consumer.join("packages/app/deno.json"),
        r#"{"name":"@fixture/app","version":"0.0.0","exports":"./main.lykn"}"#,
    )
    .unwrap();

    let output = fixture.run(
        &nested,
        &[
            "plugin",
            "create",
            "relative-tool",
            "--path",
            "../relative-parent",
        ],
    );
    assert_success(&output);
    assert!(relative_parent.join("relative-tool/project.json").is_file());
    assert!(!consumer.join("relative-parent/relative-tool").exists());
}

#[test]
fn generator_and_public_name_predicate_reject_invalid_names() {
    let fixture = Fixture::new();
    let bundle = fixture.build_generator();
    let parent = fixture.root.join("direct-parent");
    fs::create_dir(&parent).unwrap();

    for (name, expected_status) in [
        ("valid-name", 1),
        ("bad%0A", 0),
        ("bad%0D", 0),
        ("bad%0D%0A", 0),
    ] {
        let predicate = Command::new("deno")
            .args([
                "run",
                "--no-config",
                "--no-lock",
                "--no-prompt",
                &format!("--allow-read={}", bundle.display()),
            ])
            .arg(bundle.join("name-check.js"))
            .arg(name)
            .current_dir(&fixture.root)
            .env("DENO_DIR", &fixture.cache)
            .stdin(Stdio::null())
            .output()
            .expect("run the public Lykn name predicate");
        assert_eq!(
            predicate.status.code(),
            Some(expected_status),
            "public name predicate for {name}: stdout={} stderr={}",
            String::from_utf8_lossy(&predicate.stdout),
            String::from_utf8_lossy(&predicate.stderr)
        );
    }

    let invalid_name = "bad!";
    let output = Command::new("deno")
        .args([
            "run",
            "--no-config",
            "--no-lock",
            "--no-prompt",
            &format!("--allow-read={}", bundle.display()),
            &format!("--allow-write={}", parent.display()),
            "--allow-env=LYKN,LYKN_PLUGIN_CONTEXT",
        ])
        .arg(bundle.join("cli.js"))
        .arg("create")
        .arg(invalid_name)
        .arg("--path")
        .arg(&parent)
        .current_dir(&fixture.root)
        .env("DENO_DIR", &fixture.cache)
        .stdin(Stdio::null())
        .output()
        .expect("run bundled Lykn generator directly");
    Fixture::assert_failed(&output, 2, "name must match [a-z][a-z0-9-]*");
    assert!(fs::read_dir(&parent).unwrap().next().is_none());

    let provider_project = fixture.root.join("bundled-provider");
    let ordinary_parent = provider_project.join("examples");
    fs::create_dir(&ordinary_parent).unwrap();
    let ordinary = fixture.run(
        &provider_project,
        &[
            "run",
            "--allow-read=target/lykn/build/plugin-create/templates",
            "--allow-write=./examples/ordinary-tool",
            "target/lykn/build/plugin-create/cli.js",
            "create",
            "ordinary-tool",
            "--path",
            "./examples",
        ],
    );
    assert_success(&ordinary);
    assert!(ordinary_parent.join("ordinary-tool/project.json").is_file());
    assert!(ordinary_parent.join("ordinary-tool/LICENSE").is_file());
}

#[test]
fn generator_reports_partial_output_after_destination_acquisition() {
    let fixture = Fixture::new();
    let bundle = fixture.build_generator();
    let parent = fixture.root.join("partial-parent");
    fs::create_dir(&parent).unwrap();
    let destination = parent.join("partial-tool");
    let deny_test = destination.join("test");

    let output = Command::new("deno")
        .args([
            "run",
            "--no-config",
            "--no-lock",
            "--no-prompt",
            &format!("--allow-read={}", bundle.display()),
            &format!("--allow-write={}", parent.display()),
            &format!("--deny-write={}", deny_test.display()),
        ])
        .arg(bundle.join("cli.js"))
        .args(["create", "partial-tool", "--path"])
        .arg(&parent)
        .current_dir(&fixture.root)
        .env("DENO_DIR", &fixture.cache)
        .stdin(Stdio::null())
        .output()
        .expect("run generator with a later exact-path denial");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout={}\nstderr={stderr}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(
        stderr.contains("scaffolding failed after destination acquisition"),
        "{stderr}"
    );
    assert!(destination.join("packages/partial-tool/templates").is_dir());
    assert!(!destination.join("project.json").exists());
    assert!(!destination.join("test").exists());
}

#[test]
fn canonical_generator_runs_through_a_public_local_project_registration() {
    let fixture = Fixture::new();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("bundled/plugin-create");
    let provider = fixture.root.join("canonical-provider");
    let consumer = fixture.root.join("ordinary-consumer");
    let parent = consumer.join("children");
    let destination = parent.join("ordinary-child");
    fs::create_dir_all(&parent).unwrap();
    copy_tree(&source, &provider);

    let provider_read = format!(
        "--allow-read={}",
        provider
            .join("target/lykn/build/plugin-create/templates")
            .display()
    );
    let child_write = format!("--allow-write={}", destination.display());
    let registration = serde_json::json!({
        "version": 1,
        "commands": [{
            "name": "scaffold-tool",
            "summary": "Create one ordinary source project",
            "provider": {
                "kind": "lykn-project",
                "project": "../canonical-provider",
                "package": "@lykn/plugin-create",
                "entrypoint": "./cli",
                "runtimeArgs": ["--no-prompt", provider_read, child_write]
            }
        }]
    });
    fs::create_dir_all(&consumer).unwrap();
    fs::write(
        consumer.join("project.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "imports": {},
            "lykn": {"plugins": registration}
        }))
        .unwrap(),
    )
    .unwrap();

    assert!(!provider.join("target/lykn/build").exists());
    for args in [&["--help"][..], &["plugin", "list"][..]] {
        let output = fixture.run(&consumer, args);
        assert_success(&output);
        assert!(!provider.join("target/lykn/build").exists());
        assert!(!destination.exists());
    }

    let output = fixture.run(
        &consumer,
        &[
            "scaffold-tool",
            "create",
            "ordinary-child",
            "--path",
            parent.to_str().unwrap(),
        ],
    );
    report_process("ordinary public generator", &output);
    let stdout = assert_success(&output);
    assert!(stdout.contains("Created source plugin project"), "{stdout}");
    assert!(stdout.contains("lykn build"), "{stdout}");
    assert!(
        provider
            .join("target/lykn/build/plugin-create/cli.js")
            .is_file()
    );
    assert!(
        destination
            .join("packages/ordinary-child/mod.lykn")
            .is_file()
    );
    assert!(
        destination
            .join("packages/ordinary-child/templates/greeting.txt")
            .is_file()
    );
    assert!(destination.join("LICENSE").is_file());
    assert!(!destination.join("target").exists());
    assert!(!destination.join(".git").exists());
    let config: serde_json::Value =
        serde_json::from_slice(&fs::read(destination.join("project.json")).unwrap()).unwrap();
    assert_eq!(
        config["imports"]["@your-scope/ordinary-child"],
        "./target/lykn/build/ordinary-child/mod.js"
    );
}

#[test]
fn missing_built_template_fails_before_acquiring_destination() {
    let fixture = Fixture::new();
    let bundle = fixture.build_generator();
    let missing_template = bundle.join("templates/README.md");
    fs::remove_file(&missing_template).expect("remove one required built template");

    let parent = fixture.root.join("missing-template-parent");
    fs::create_dir(&parent).unwrap();
    let sibling = parent.join("sibling.txt");
    fs::write(&sibling, "keep this sibling\n").unwrap();
    let destination = parent.join("missing-template-tool");

    let output = Command::new("deno")
        .args([
            "run",
            "--no-config",
            "--no-lock",
            "--no-prompt",
            &format!("--allow-read={}", bundle.display()),
            &format!("--allow-write={}", destination.display()),
        ])
        .arg(bundle.join("cli.js"))
        .args(["create", "missing-template-tool", "--path"])
        .arg(&parent)
        .current_dir(&fixture.root)
        .env("DENO_DIR", &fixture.cache)
        .stdin(Stdio::null())
        .output()
        .expect("run ordinary built provider with a missing required template");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout={stdout}\nstderr={stderr}"
    );
    assert!(
        stderr.contains(&missing_template.display().to_string()),
        "missing-template diagnostic did not name the required file: {stderr}"
    );
    assert!(stdout.is_empty(), "unexpected success output: {stdout}");
    assert!(
        !destination.exists(),
        "destination was acquired before reads completed"
    );
    assert_eq!(fs::read(&sibling).unwrap(), b"keep this sibling\n");
    let entries = fs::read_dir(&parent)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect::<Vec<_>>();
    assert_eq!(entries, [sibling.file_name().unwrap()]);
}

#[test]
fn core_created_dist_relocates_and_runs_through_public_package_link() {
    let fixture = Fixture::new();
    let parent = fixture.root.join("source-parent");
    fs::create_dir(&parent).unwrap();
    let created = fixture.run(
        &fixture.work,
        &[
            "plugin",
            "create",
            "test-plugin",
            "--path",
            parent.to_str().unwrap(),
        ],
    );
    report_process("core create", &created);
    assert_success(&created);
    let source = parent.join("test-plugin");

    for args in [&(["build"][..]), &(["test"][..]), &(["dist"][..])] {
        let output = fixture.run(&source, args);
        report_process(&format!("generated child {}", args[0]), &output);
        assert_success(&output);
        if args == ["test"] {
            let receipt = format!(
                "{}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            for name in [
                "test-plugin: greeting",
                "test-plugin: default-name greeting",
                "test-plugin: Unicode greeting",
                "test-plugin: empty-name greeting",
            ] {
                assert!(receipt.contains(name), "missing {name}: {receipt}");
            }
            assert!(receipt.contains("ok | 4 passed | 0 failed"), "{receipt}");
        }
    }

    let dist = source.join("target/lykn/dist");
    let staged = fixture.root.join("relocated-dist");
    let stage_manifest = dist.join("project.json");
    assert!(stage_manifest.is_file());
    let package = dist.join("test-plugin");
    let descriptor: serde_json::Value =
        serde_json::from_slice(&fs::read(package.join("lykn-plugin.json")).unwrap()).unwrap();
    assert_eq!(descriptor["entrypoints"]["./cli"], "./cli.js");
    assert_eq!(descriptor["assets"][0], "templates/greeting.txt");
    assert!(package.join("mod.js").is_file());
    assert!(package.join("cli.js").is_file());
    assert_eq!(
        fs::read(package.join("templates/greeting.txt")).unwrap(),
        b"Hello,\n"
    );
    copy_tree(&dist, &staged);
    let staged_paths = paths_under(&staged);
    assert!(
        !staged_paths
            .iter()
            .any(|path| path.ends_with(".lykn") || path.ends_with(".lyk"))
    );
    for relative in staged_paths.iter().filter(|path| path.ends_with(".js")) {
        let content = fs::read_to_string(staged.join(relative)).unwrap();
        assert!(
            !content.contains(source.to_str().unwrap()),
            "staged JavaScript retained original source root: {relative}"
        );
    }
    assert!(staged.join("project.json").is_file());
    fs::remove_dir_all(&parent).unwrap();
    assert!(!source.exists(), "original source project still exists");

    let consumer = fixture.root.join("staged-consumer");
    let nested = consumer.join("packages/app/nested");
    fs::create_dir_all(&nested).unwrap();
    let example =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/plugins/create-consumer");
    copy_tree(&example, &consumer);
    let config_path = consumer.join("project.json");
    let config_before = fs::read(&config_path).unwrap();
    let package_lock = consumer.join("lykn.plugins.lock.json");
    assert!(!package_lock.exists());

    let help = fixture.run(&nested, &["--help"]);
    assert_success(&help);
    let list = fixture.run(&nested, &["plugin", "list"]);
    assert_success(&list);
    assert!(!staged.join("target/lykn/build").exists());
    assert!(!consumer.join("lykn.plugins.local.json").exists());

    let staged_read =
        "--runtime-arg=--allow-read=../relocated-dist/target/lykn/build/test-plugin/templates";
    let env_grant = "--runtime-arg=--allow-env=LYKN,LYKN_PLUGIN_CONTEXT";
    let link = fixture.run(
        &nested,
        &[
            "plugin",
            "link",
            "test-plugin",
            staged.to_str().unwrap(),
            staged_read,
            env_grant,
        ],
    );
    report_process("public staged link", &link);
    assert_success(&link);
    let local_state_path = consumer.join("lykn.plugins.local.json");
    assert!(local_state_path.is_file());
    let local_state: serde_json::Value =
        serde_json::from_slice(&fs::read(&local_state_path).unwrap()).unwrap();
    assert_eq!(local_state["version"], 1);
    let state_commands = local_state["commands"].as_object().unwrap();
    assert_eq!(state_commands.len(), 1, "{local_state}");
    assert_eq!(
        local_state["commands"]["test-plugin"]["project"],
        staged.canonicalize().unwrap().display().to_string()
    );
    assert_eq!(
        local_state["commands"]["test-plugin"]["runtimeArgs"],
        serde_json::json!([
            "--allow-read=../relocated-dist/target/lykn/build/test-plugin/templates",
            "--allow-env=LYKN,LYKN_PLUGIN_CONTEXT"
        ])
    );
    eprintln!(
        "selected staged state: {}",
        serde_json::to_string(&local_state).unwrap()
    );
    assert!(!package_lock.exists(), "link fabricated a package lock");
    assert!(
        !staged.join("target/lykn/build").exists(),
        "link built provider code"
    );
    for args in [&["--help"][..], &["plugin", "list"][..]] {
        assert_success(&fixture.run(&nested, args));
        assert!(!staged.join("target/lykn/build").exists());
    }

    let greet = fixture.run(&nested, &["test-plugin", "test-command", "Ada"]);
    report_process("staged greeting", &greet);
    let stdout = assert_success(&greet);
    assert!(stdout.contains("test-plugin: Hello, Ada!"), "{stdout}");
    let default = fixture.run(&nested, &["test-plugin", "test-command"]);
    report_process("staged default greeting", &default);
    assert!(assert_success(&default).contains("test-plugin: Hello, World!"));
    let empty = fixture.run(&nested, &["test-plugin", "test-command", ""]);
    report_process("staged empty-name greeting", &empty);
    assert!(assert_success(&empty).contains("test-plugin: Hello, !"));
    let unicode = fixture.run(&nested, &["test-plugin", "test-command", "雪"]);
    report_process("staged Unicode greeting", &unicode);
    assert!(assert_success(&unicode).contains("test-plugin: Hello, 雪!"));

    let inspect = fixture.run(
        &nested,
        &[
            "test-plugin",
            "inspect",
            "",
            "two words",
            "λ",
            "--frozen=false",
        ],
    );
    report_process("staged inspect context", &inspect);
    let inspect_stdout = assert_success(&inspect);
    let inspection: serde_json::Value = serde_json::from_str(inspect_stdout.trim()).unwrap();
    assert_eq!(
        inspection["args"],
        serde_json::json!(["inspect", "", "two words", "λ", "--frozen=false"])
    );
    assert_eq!(inspection["packageName"], "@your-scope/test-plugin");
    assert_eq!(
        inspection["context"],
        serde_json::json!({
            "version": 1,
            "command": "test-plugin",
            "projectRoot": consumer.canonicalize().unwrap().display().to_string(),
            "invocationCwd": nested.canonicalize().unwrap().display().to_string(),
            "lyknExecutable": fs::canonicalize(&fixture.lykn).unwrap().display().to_string()
        })
    );
    assert_success(&fixture.run(&nested, &["test-plugin", "--help"]));
    let unknown = fixture.run(&nested, &["test-plugin", "unknown-command"]);
    Fixture::assert_failed(&unknown, 2, "unknown command unknown-command");

    let env_only = fixture.run(
        &nested,
        &[
            "plugin",
            "link",
            "test-plugin",
            staged.to_str().unwrap(),
            env_grant,
        ],
    );
    assert_success(&env_only);
    let denied = fixture.run(&nested, &["test-plugin", "test-command", "Ada"]);
    report_process("staged omitted-read denial", &denied);
    Fixture::assert_failed(&denied, 1, "Requires read access");
    assert!(!String::from_utf8_lossy(&denied.stdout).contains("test-plugin: Hello"));

    let restore = fixture.run(
        &nested,
        &[
            "plugin",
            "link",
            "test-plugin",
            staged.to_str().unwrap(),
            staged_read,
            env_grant,
        ],
    );
    assert_success(&restore);
    let asset = staged.join("test-plugin/templates/greeting.txt");
    let built_asset = staged.join("target/lykn/build/test-plugin/templates/greeting.txt");
    let asset_bytes = fs::read(&asset).unwrap();
    let built_asset_bytes = fs::read(&built_asset).unwrap();
    assert_eq!(built_asset_bytes, asset_bytes);
    fs::remove_file(&asset).unwrap();
    let missing = fixture.run(&nested, &["test-plugin", "test-command", "Ada"]);
    report_process("staged missing-asset denial", &missing);
    let missing_stderr = String::from_utf8_lossy(&missing.stderr);
    assert_eq!(missing.status.code(), Some(2), "{missing_stderr}");
    assert!(
        missing_stderr.contains("missing plugin asset"),
        "{missing_stderr}"
    );
    assert!(
        missing_stderr.contains(&asset.display().to_string()),
        "{missing_stderr}"
    );
    assert!(!String::from_utf8_lossy(&missing.stdout).contains("test-plugin: Hello"));
    assert_eq!(
        fs::read(&built_asset).unwrap(),
        built_asset_bytes,
        "selected local admission did not preserve the prior built asset"
    );
    fs::write(&asset, asset_bytes).unwrap();
    let recovered = fixture.run(&nested, &["test-plugin", "test-command", "Ada"]);
    report_process("staged asset recovery", &recovered);
    assert!(assert_success(&recovered).contains("test-plugin: Hello, Ada!"));

    let config_after = fs::read(&config_path).unwrap();
    let unlink = fixture.run(&nested, &["plugin", "unlink", "test-plugin"]);
    report_process("staged unlink", &unlink);
    assert_success(&unlink);
    let local_state: serde_json::Value =
        serde_json::from_slice(&fs::read(consumer.join("lykn.plugins.local.json")).unwrap())
            .unwrap();
    assert_eq!(
        local_state,
        serde_json::json!({"version": 1, "commands": {}})
    );
    assert_eq!(fs::read(&config_path).unwrap(), config_before);
    assert_eq!(config_after, config_before);
    assert!(!package_lock.exists());
    for args in [&["--help"][..], &["plugin", "list"][..]] {
        assert_success(&fixture.run(&nested, args));
    }
    let unavailable = fixture.run(&nested, &["test-plugin", "test-command", "Ada"]);
    report_process("unprepared public command", &unavailable);
    Fixture::assert_failed(&unavailable, 2, "package command is not prepared");
    assert!(!String::from_utf8_lossy(&unavailable.stdout).contains("test-plugin: Hello"));
}
