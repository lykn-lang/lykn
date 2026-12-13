//! Process-level controls for the local package-provider publishing contract.

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use tempfile::{Builder, TempDir};

const EXAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/plugins/package-provider"
);
const FIXTURE_NAME: &str = "@lykn/plugin-fixture";
const TARGET_DIR: &str = "target/lykn/package-plugin-tests";

struct Harness {
    temp: Option<TempDir>,
    root: PathBuf,
}

impl Harness {
    fn new() -> Self {
        let target = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../")
            .join(TARGET_DIR);
        fs::create_dir_all(&target).unwrap();
        let temp = Builder::new()
            .prefix("package plugin ")
            .tempdir_in(target)
            .unwrap();
        let root = temp.path().canonicalize().unwrap();
        copy_tree(Path::new(EXAMPLE), &root);
        Self {
            temp: Some(temp),
            root,
        }
    }

    fn package(&self) -> PathBuf {
        self.root.join("packages/plugin-fixture")
    }

    fn config(&self) -> PathBuf {
        self.package().join("deno.json")
    }

    fn workspace_config(&self) -> PathBuf {
        self.root.join("project.json")
    }

    fn read_config(&self) -> Value {
        serde_json::from_slice(&fs::read(self.config()).unwrap()).unwrap()
    }

    fn write_config(&self, config: &Value) {
        fs::write(
            self.config(),
            format!("{}\n", serde_json::to_string_pretty(config).unwrap()),
        )
        .unwrap();
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .args(args)
            .current_dir(&self.root)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    fn lykn_run(&self, program: &str) -> Output {
        self.run(&[
            "run",
            "--no-prompt",
            "--allow-read=target/lykn/build/plugin-fixture/templates",
            program,
            "/users/Ada",
        ])
    }

    fn build(&self) -> Output {
        self.run(&["build"])
    }

    fn dist(&self) -> Output {
        self.run(&["dist"])
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        if std::thread::panicking()
            && let Some(temp) = self.temp.take()
        {
            let path = temp.keep();
            eprintln!("preserved package plugin test evidence: {}", path.display());
        }
    }
}

fn copy_tree(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let from = entry.path();
        let to = destination.join(entry.file_name());
        if entry.file_type().unwrap().is_dir()
            && !matches!(
                entry.file_name().to_str(),
                Some("target" | ".git" | "node_modules")
            )
        {
            copy_tree(&from, &to);
        } else if !entry.file_type().unwrap().is_dir() {
            fs::copy(from, to).unwrap();
        }
    }
}

fn initialize_clean_git_repo(root: &Path, extra_paths: &[&str]) {
    let init = Command::new("git")
        .args(["init", "-q"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(init.success(), "fixture git init failed: {init:?}");
    let message = root.join(".git/fixture-commit-message");
    fs::write(
        &message,
        "Isolated package fixture\n\nCo-authored-by: Codex <noreply@openai.com>\nCo-authored-by: Billo AI <ai-engineering@billo.systems>\n",
    )
    .unwrap();
    let mut paths = vec![
        ".gitignore",
        "LICENSE",
        "README.md",
        "deno.lock",
        "project.json",
        "packages/plugin-fixture/deno.json",
        "packages/plugin-fixture/mod.lykn",
        "packages/plugin-fixture/cli.lykn",
        "packages/plugin-fixture/helper.lykn",
        "packages/plugin-fixture/templates/greeting.txt",
    ];
    paths.extend_from_slice(extra_paths);
    let add = Command::new("git")
        .arg("add")
        .arg("--")
        .args(&paths)
        .current_dir(root)
        .status()
        .unwrap();
    assert!(add.success(), "fixture git add failed: {add:?}");
    let output = Command::new("git")
        .args([
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--only",
            "-F",
        ])
        .arg(&message)
        .arg("--")
        .args(&paths)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "fixture git commit failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn git_status(root: &Path) -> String {
    let output = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(root)
        .output()
        .unwrap();
    success(&output);
    stdout(&output)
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

fn failure_with(output: &Output, diagnostic: &str) {
    assert!(
        !output.status.success(),
        "unexpected success: {}",
        stdout(output)
    );
    assert!(
        stderr(output).contains(diagnostic),
        "missing {diagnostic:?} in stderr:\n{}",
        stderr(output)
    );
}

fn staged(root: &Path, relative: &str) -> PathBuf {
    root.join("target/lykn/dist/plugin-fixture").join(relative)
}

fn all_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(all_files(&path));
        } else {
            files.push(path);
        }
    }
    files
}

#[test]
fn delivered_provider_lock_keeps_documented_publish_recipe_clean() {
    let h = Harness::new();
    initialize_clean_git_repo(&h.root, &[]);
    let lock_before = fs::read(h.root.join("deno.lock")).unwrap();
    assert!(git_status(&h.root).is_empty(), "fixture must start clean");

    success(&h.build());
    let source_run = h.run(&[
        "run",
        "--no-prompt",
        "--allow-read=target/lykn/build/plugin-fixture/templates",
        "packages/plugin-fixture/cli.lykn",
        "Ada",
    ]);
    success(&source_run);
    assert_eq!(stdout(&source_run), "Hello, Ada!\n");
    success(&h.dist());

    let dry_run = h.run(&["publish", "--jsr", "--dry-run"]);
    success(&dry_run);
    let publish_output = stderr(&dry_run);
    assert!(publish_output.contains("@lykn/plugin-fixture staged in"));
    assert!(publish_output.contains("Publishing to JSR"));
    assert!(
        publish_output.to_lowercase().contains("slow types"),
        "the existing wrapper's slow-types warning should remain visible:\n{publish_output}"
    );
    eprintln!("provider publish warning: {publish_output}");
    assert_eq!(fs::read(h.root.join("deno.lock")).unwrap(), lock_before);
    assert!(git_status(&h.root).is_empty(), "publish recipe dirtied Git");
}

#[test]
fn delivered_provider_builds_runs_stages_and_executes_the_selected_export() {
    let h = Harness::new();
    let mut package_config = h.read_config();
    package_config["exports"] = json!({
        ".": "./mod.js",
        "./cli": "./cli.js",
        "./alternate": "./alternate.js"
    });
    package_config["imports"] = json!({"path-util": "npm:wrong-path-helper@1.0.0"});
    h.write_config(&package_config);
    fs::copy(
        h.package().join("helper.lykn"),
        h.package().join("alternate.lyk"),
    )
    .unwrap();
    success(&h.build());
    let compiled_js = h.root.join("target/lykn/build/plugin-fixture/helper.js");
    let authored_js_bytes = fs::read(&compiled_js).unwrap();
    fs::copy(&compiled_js, h.package().join("legacy.js")).unwrap();
    package_config["exports"]["./legacy"] = json!("./legacy.js");
    h.write_config(&package_config);

    success(&h.build());
    let source_run = h.lykn_run("packages/plugin-fixture/cli.lykn");
    success(&source_run);
    assert_eq!(stdout(&source_run), "Hello, Ada!\n");

    fs::write(
        h.root.join("project.local.json"),
        r#"{"imports":{"path-util":"npm:overlay-poison@9.9.9"}}"#,
    )
    .unwrap();
    let overlay_run = h.lykn_run("packages/plugin-fixture/cli.lykn");
    failure_with(&overlay_run, "overlay-poison");

    initialize_clean_git_repo(
        &h.root,
        &[
            "packages/plugin-fixture/alternate.lyk",
            "packages/plugin-fixture/legacy.js",
        ],
    );
    success(&h.dist());
    let descriptor: Value =
        serde_json::from_slice(&fs::read(staged(&h.root, "lykn-plugin.json")).unwrap()).unwrap();
    assert_eq!(
        descriptor,
        json!({
            "version": 1,
            "package": FIXTURE_NAME,
            "packageVersion": "0.1.0",
            "entrypoints": {"./cli": "./cli.js"},
            "assets": ["templates/greeting.txt"]
        })
    );

    let staged_config: Value =
        serde_json::from_slice(&fs::read(staged(&h.root, "deno.json")).unwrap()).unwrap();
    assert_eq!(staged_config["exports"]["."], "./mod.js");
    assert_eq!(staged_config["exports"]["./cli"], "./cli.js");
    assert_eq!(staged_config["exports"]["./alternate"], "./alternate.js");
    assert_eq!(staged_config["exports"]["./legacy"], "./legacy.js");
    assert_eq!(staged_config["lykn"]["plugin"]["entrypoints"][0], "./cli");
    assert_eq!(staged_config["imports"]["path-util"], "jsr:@std/path@1.1.4");
    assert_ne!(
        staged_config["imports"]["path-util"],
        "npm:wrong-path-helper@1.0.0"
    );
    assert_ne!(
        staged_config["imports"]["path-util"],
        "npm:overlay-poison@9.9.9"
    );
    let npm_config: Value =
        serde_json::from_slice(&fs::read(staged(&h.root, "package.json")).unwrap()).unwrap();
    assert_eq!(
        npm_config["dependencies"]["wrong-path-helper"], "1.0.0",
        "legacy package import extraction remains npm-only metadata"
    );
    assert_eq!(
        fs::read(staged(&h.root, "templates/greeting.txt")).unwrap(),
        fs::read(h.package().join("templates/greeting.txt")).unwrap()
    );
    assert_eq!(
        fs::read(staged(&h.root, "legacy.js")).unwrap(),
        authored_js_bytes,
        "an authored JavaScript export remains byte-identical"
    );
    let files = all_files(&h.root.join("target/lykn/dist/plugin-fixture"));
    assert!(files.iter().any(|path| path.ends_with("cli.js")));
    assert!(files.iter().any(|path| path.ends_with("mod.js")));
    assert!(files.iter().all(|path| {
        !matches!(
            path.extension().and_then(|ext| ext.to_str()),
            Some("lykn" | "lyk")
        )
    }));

    let asset_dir = h.root.join("target/lykn/dist/plugin-fixture/templates");
    let staged_run = Command::new("deno")
        .args([
            "run",
            "--no-prompt",
            "--config=target/lykn/dist/plugin-fixture/deno.json",
            &format!("--allow-read={}", asset_dir.display()),
            "target/lykn/dist/plugin-fixture/cli.js",
            "Ada",
        ])
        .current_dir(&h.root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    success(&staged_run);
    assert_eq!(stdout(&staged_run), "Hello, Ada!\n");

    let dry_run = h.run(&["publish", "--jsr", "--dry-run"]);
    success(&dry_run);
    assert!(stderr(&dry_run).contains("Publishing to JSR"));
}

#[test]
fn package_imports_cannot_supply_a_runtime_alias() {
    let h = Harness::new();
    let mut config = h.read_config();
    config["imports"] = json!({"package-only": "jsr:@std/path@1.1.4"});
    h.write_config(&config);
    let cli = h.package().join("cli.lykn");
    let source = fs::read_to_string(&cli).unwrap();
    fs::write(
        &cli,
        format!("(import \"package-only\" (basename))\n{source}"),
    )
    .unwrap();
    success(&h.build());
    let source_run = h.lykn_run("packages/plugin-fixture/cli.lykn");
    failure_with(&source_run, "package-only");

    success(&h.dist());
    let staged_config: Value =
        serde_json::from_slice(&fs::read(staged(&h.root, "deno.json")).unwrap()).unwrap();
    assert!(staged_config["imports"].get("package-only").is_none());
    initialize_clean_git_repo(&h.root, &[]);
    let dry_run = h.run(&["publish", "--jsr", "--dry-run"]);
    assert!(
        !dry_run.status.success(),
        "JSR validation accepted package-only import:\n{}",
        stderr(&dry_run)
    );
    assert!(
        stderr(&dry_run).contains("package-only"),
        "missing unresolved alias diagnostic:\n{}",
        stderr(&dry_run)
    );
}

#[test]
fn workspace_alias_maps_to_actual_package_identity_and_public_key() {
    let h = Harness::new();
    let mut workspace: Value =
        serde_json::from_slice(&fs::read(h.workspace_config()).unwrap()).unwrap();
    workspace["workspace"] = json!(["./packages/plugin-fixture", "./packages/path"]);
    workspace["imports"] = json!({
        "path-util": "jsr:@std/path@1.1.4",
        "assertions": "jsr:@std/assert@1.0.0",
        "helper/": "./target/lykn/build/path/",
        "tool-library": "./target/lykn/build/path/mod.js",
        "path-basename": "./target/lykn/build/path/src/basename.js",
        "sentinel/": "./target/lykn/build/path/"
    });
    fs::write(
        h.workspace_config(),
        format!("{}\n", serde_json::to_string_pretty(&workspace).unwrap()),
    )
    .unwrap();
    let mut provider_config = h.read_config();
    provider_config["imports"] = json!({
        "helper/": "npm:wrong-helper@9.9.9/"
    });
    h.write_config(&provider_config);
    let cli = h.package().join("cli.lykn");
    let source = fs::read_to_string(&cli).unwrap();
    let source = source
        .replace(
            "(import \"path-util\" (basename))",
            "(import \"helper/src/basename.js\" (basename))\n(import \"helper/mod.js\" ((alias join prefix-join)))\n(import \"tool-library\" (join))\n(import \"path-basename\" ((alias basename path-basename)))",
        )
        .replace(
            "(bind name (basename (?? (get Deno:args 0) \"/world\")))",
            "(bind arg (?? (get Deno:args 0) \"/users/world\"))\n(bind prefixed-path (prefix-join \"/users\" (basename arg)))\n(bind name (path-basename (join \"/users\" (basename prefixed-path))))",
        )
        .replace(
            "(console:log (render-greeting prefix name))",
            "(console:log \"marker from 'sentinel/nothing.js'\")\n(console:log (render-greeting prefix name))",
        );
    assert!(source.contains("(import \"helper/src/basename.js\" (basename))"));
    assert!(source.contains("(import \"helper/mod.js\" ((alias join prefix-join)))"));
    assert!(source.contains("(import \"tool-library\" (join))"));
    assert!(source.contains("(import \"path-basename\" ((alias basename path-basename)))"));
    assert!(source.contains("marker from 'sentinel/nothing.js'"));
    fs::write(&cli, source).unwrap();

    let member = h.root.join("packages/path");
    fs::create_dir_all(member.join("src")).unwrap();
    fs::write(
        member.join("deno.json"),
        r#"{"name":"@std/path","version":"1.1.4","exports":{"./z-basename":"./src/basename.js","./basename":"./src/basename.js","./mod.js":"./mod.js",".":"./mod.js"},"lykn":{"kind":"runtime"}}"#,
    )
    .unwrap();
    fs::write(
        member.join("mod.lykn"),
        "(exports join)\n(func join :args (:string base :string child) :returns :string :body (template base \"/\" child))\n",
    )
    .unwrap();
    fs::write(
        member.join("src/basename.lykn"),
        "(import \"assertions\" (assert-equals))\n(assert-equals \"workspace helper\" \"workspace helper\")\n(exports basename)\n(func basename (:args (:string path) :returns :string :body (path:slice (+ (path:lastIndexOf \"/\") 1))))\n",
    )
    .unwrap();

    success(&h.build());
    let source_run = h.lykn_run("packages/plugin-fixture/cli.lykn");
    success(&source_run);
    assert_eq!(
        stdout(&source_run),
        "marker from 'sentinel/nothing.js'\nHello, Ada!\n"
    );
    initialize_clean_git_repo(
        &h.root,
        &[
            "packages/path/deno.json",
            "packages/path/mod.lykn",
            "packages/path/src/basename.lykn",
        ],
    );
    success(&h.dist());
    let staged_config: Value =
        serde_json::from_slice(&fs::read(staged(&h.root, "deno.json")).unwrap()).unwrap();
    assert_eq!(
        staged_config["imports"]["helper/src/basename.js"],
        "jsr:@std/path@1.1.4/basename"
    );
    assert_eq!(
        staged_config["imports"]["helper/mod.js"],
        "jsr:@std/path@1.1.4"
    );
    assert_eq!(
        staged_config["imports"]["tool-library"],
        "jsr:@std/path@1.1.4"
    );
    assert_eq!(
        staged_config["imports"]["helper/mod.js"], "jsr:@std/path@1.1.4",
        "prefix alias should choose the existing root public key for this output"
    );
    assert_eq!(
        staged_config["imports"]["path-basename"], "jsr:@std/path@1.1.4/basename",
        "bare alias should choose the lexical public key when no root key matches"
    );
    assert!(
        staged_config["imports"]
            .get("@lykn/helper/src/basename.js")
            .is_none()
    );
    assert!(
        staged_config["imports"]
            .get("sentinel/nothing.js")
            .is_none()
    );
    assert!(
        staged_config["imports"]
            .as_object()
            .unwrap()
            .keys()
            .all(|key| { !key.contains("wrong-helper") })
    );
    let helper_config: Value =
        serde_json::from_slice(&fs::read(h.root.join("target/lykn/dist/path/deno.json")).unwrap())
            .unwrap();
    assert_eq!(
        helper_config["imports"]["assertions"],
        "jsr:@std/assert@1.0.0"
    );
    assert_eq!(
        helper_config["imports"]["tool-library"],
        "jsr:@std/path@1.1.4"
    );
    assert_eq!(helper_config["exports"]["."], "./mod.js");
    assert_eq!(helper_config["exports"]["./basename"], "./src/basename.js");
    assert_eq!(
        helper_config["exports"]["./z-basename"],
        "./src/basename.js"
    );
    assert_eq!(helper_config["exports"]["./mod.js"], "./mod.js");
    let helper_check = Command::new("deno")
        .args([
            "check",
            "--config=target/lykn/dist/path/deno.json",
            "target/lykn/dist/path/src/basename.js",
        ])
        .current_dir(&h.root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    success(&helper_check);
    let asset_dir = h.root.join("target/lykn/dist/plugin-fixture/templates");
    let staged_run = Command::new("deno")
        .args([
            "run",
            "--no-prompt",
            "--config=target/lykn/dist/plugin-fixture/deno.json",
            &format!("--allow-read={}", asset_dir.display()),
            "target/lykn/dist/plugin-fixture/cli.js",
            "/users/Ada",
        ])
        .current_dir(&h.root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    success(&staged_run);
    assert_eq!(
        stdout(&staged_run),
        "marker from 'sentinel/nothing.js'\nHello, Ada!\n"
    );
    for relative in [
        "plugin-fixture/mod.js",
        "plugin-fixture/cli.js",
        "path/mod.js",
        "path/src/basename.js",
    ] {
        assert_eq!(
            fs::read(h.root.join("target/lykn/build").join(relative)).unwrap(),
            fs::read(h.root.join("target/lykn/dist").join(relative)).unwrap(),
            "plugin-workspace staging must preserve compiled bytes for {relative}"
        );
    }
    let jsr_dry_run = h.run(&["publish", "--jsr", "--dry-run"]);
    success(&jsr_dry_run);
    let publish_output = stderr(&jsr_dry_run);
    assert!(publish_output.contains("@lykn/plugin-fixture staged in"));
    assert!(publish_output.contains("@std/path staged in"));
    assert!(publish_output.contains("Publishing to JSR"));
}

#[test]
fn invalid_plugin_metadata_fails_through_the_dist_path() {
    let cases = [
        ("version", json!(3), "unsupported plugin descriptor version"),
        (
            "entrypoints",
            json!([]),
            "plugin entrypoints must not be empty",
        ),
        (
            "entrypoints",
            json!(["./cli", "./cli"]),
            "duplicate plugin entrypoint",
        ),
        (
            "entrypoints",
            json!(["./private"]),
            "is not a public export key",
        ),
        (
            "assets",
            json!(["../outside.txt"]),
            "unsafe plugin asset path",
        ),
        ("assets", json!(["missing.txt"]), "missing plugin asset"),
    ];
    for (field, value, expected) in cases {
        let h = Harness::new();
        let mut config = h.read_config();
        config["lykn"]["plugin"][field] = value;
        h.write_config(&config);
        failure_with(&h.dist(), expected);
    }

    for (name, version, expected) in [
        ("plugin-fixture", "0.1.0", "valid scoped JSR name"),
        (FIXTURE_NAME, "01.0.0", "exact semantic version"),
    ] {
        let h = Harness::new();
        let mut config = h.read_config();
        config["name"] = json!(name);
        config["version"] = json!(version);
        h.write_config(&config);
        failure_with(&h.dist(), expected);
    }

    let h = Harness::new();
    let mut config = h.read_config();
    config["lykn"]["kind"] = json!("macro-module");
    h.write_config(&config);
    failure_with(
        &h.dist(),
        "plugins are supported only for runtime or tooling packages",
    );
}

#[test]
fn version_two_command_metadata_is_emitted_into_the_descriptor() {
    let h = Harness::new();
    let mut config = h.read_config();
    config["lykn"]["plugin"] = json!({
        "version": 2,
        "entrypoints": ["./cli"],
        "assets": ["templates/greeting.txt"],
        "commands": [{
            "name": "fixture-greeter",
            "entrypoint": "./cli",
            "summary": "Greet a person",
            "capabilities": [
                {"kind":"env", "name":"GREETING_STYLE"}
            ]
        }]
    });
    h.write_config(&config);
    success(&h.build());
    success(&h.dist());
    let descriptor: Value =
        serde_json::from_slice(&fs::read(staged(&h.root, "lykn-plugin.json")).unwrap()).unwrap();
    assert_eq!(descriptor["version"], 2);
    assert_eq!(descriptor["commands"][0]["name"], "fixture-greeter");
    assert_eq!(descriptor["commands"][0]["summary"], "Greet a person");
    assert_eq!(
        descriptor["commands"][0]["capabilities"][0]["name"],
        "GREETING_STYLE"
    );
}

#[test]
fn removed_export_source_or_asset_cannot_be_satisfied_by_old_build_output() {
    let h = Harness::new();
    let mut config = h.read_config();
    config["exports"] = json!({".": "./mod.js", "./cli": "./cli.js"});
    h.write_config(&config);
    success(&h.build());
    fs::remove_file(h.package().join("cli.lykn")).unwrap();
    failure_with(&h.dist(), "missing export target");
    assert!(
        !h.root
            .join("target/lykn/dist/plugin-fixture/lykn-plugin.json")
            .exists()
    );

    let h = Harness::new();
    success(&h.build());
    fs::remove_file(h.package().join("cli.lykn")).unwrap();
    failure_with(&h.dist(), "missing export target");
    assert!(
        !h.root
            .join("target/lykn/dist/plugin-fixture/lykn-plugin.json")
            .exists()
    );

    let h = Harness::new();
    success(&h.build());
    fs::remove_file(h.package().join("templates/greeting.txt")).unwrap();
    failure_with(&h.dist(), "missing plugin asset");
    assert!(
        !h.root
            .join("target/lykn/dist/plugin-fixture/lykn-plugin.json")
            .exists()
    );
}

#[test]
fn js_template_rejects_ambiguous_live_lykn_sources() {
    let h = Harness::new();
    let mut config = h.read_config();
    config["exports"] = json!({".": "./mod.js", "./cli": "./cli.js"});
    h.write_config(&config);
    fs::copy(h.package().join("cli.lykn"), h.package().join("cli.lyk")).unwrap();

    failure_with(&h.build(), "ambiguous Lykn source for .js export template");
}

#[cfg(unix)]
#[test]
fn asset_symlink_outside_package_is_rejected() {
    use std::os::unix::fs::symlink;

    let h = Harness::new();
    let outside = h.root.join("outside.txt");
    fs::write(&outside, "not package-owned").unwrap();
    let link = h.package().join("templates/outside.txt");
    symlink(&outside, &link).unwrap();
    let mut config = h.read_config();
    config["lykn"]["plugin"]["assets"] = json!(["templates/outside.txt"]);
    h.write_config(&config);
    failure_with(&h.dist(), "plugin asset resolves outside package root");
}
