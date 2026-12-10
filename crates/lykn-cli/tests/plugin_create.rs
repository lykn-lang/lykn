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
