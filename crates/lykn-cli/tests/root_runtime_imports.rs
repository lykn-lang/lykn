use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

struct Fixture {
    _temp: TempDir,
    root: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().expect("fixture directory");
        let root = temp.path().canonicalize().expect("canonical fixture");
        let fixture = Self { _temp: temp, root };
        fixture.write("project.json", r#"{"workspace":["./packages/demo","./lib/other","./packages/macros"],"nodeModulesDir":"manual","imports":{"demo/":"./packages/demo/","other/":"./target/lykn/build/other/","exact":"./lib/other/exact.lyk","built-exact":"./target/lykn/build/other/helper.js","macro/":"./packages/macros/","remote":"jsr:@scope/remote@1"},"tasks":{"dev":"not staged"},"permissions":{"all":true}}"#);
        fixture.write(
            "packages/demo/deno.json",
            r#"{"name":"@fixture/demo","version":"1.0.0","exports":"./main.js"}"#,
        );
        fixture.write("lib/other/deno.json", r#"{"name":"@fixture/other","version":"1.0.0","exports":"./helper.js","lykn":{"kind":"tooling"}}"#);
        fixture.write("packages/macros/deno.json", r#"{"name":"@fixture/macros","version":"1.0.0","exports":"./mod.js","lykn":{"kind":"macro-module"}}"#);
        fixture.write("packages/macros/mod.lykn", "(export (const value 0))\n");
        fixture.write(
            "packages/demo/helper.lykn",
            "(export (const demo-value 14))\n",
        );
        fixture.write("lib/other/helper.lyk", "(export (const other-value 14))\n");
        fixture.write("lib/other/exact.lyk", "(export (const exact-value 14))\n");
        fixture.write(
            "packages/demo/main.lykn",
            r#"(import "demo/helper.js" (demo-value))
(import "other/helper.js" (other-value))
(import "exact" (exact-value))
(bind total (+ demo-value other-value exact-value))
(if (not (= total 42)) (throw (new Error "expected 42")))
(console:log "PASS root imports" total)
"#,
        );
        fixture
    }

    fn write(&self, relative: &str, contents: &str) {
        let path = self.root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("create parent");
        fs::write(path, contents).expect("write fixture");
    }

    fn read_json(&self, relative: &str) -> Value {
        serde_json::from_slice(&fs::read(self.root.join(relative)).expect("read JSON"))
            .expect("parse JSON")
    }

    fn cli(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .args(args)
            .current_dir(&self.root)
            .env("DENO_NO_UPDATE_CHECK", "1")
            .output()
            .expect("run lykn")
    }
}

fn success(output: Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "stdout: {stdout}\nstderr: {stderr}"
    );
    stdout
}

fn copy_tree(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).expect("create relocated directory");
    for entry in fs::read_dir(source).expect("read staged directory") {
        let entry = entry.expect("staged entry");
        let target = destination.join(entry.file_name());
        if entry.file_type().expect("entry type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("copy staged file");
        }
    }
}

#[test]
fn whole_workspace_resolves_owned_root_aliases_after_relocation() {
    let fixture = Fixture::new();
    fixture.write(
        "project.local.json",
        r#"{"imports":{"exact":"./missing/poison.lykn","dev":"npm:poison@1"}}"#,
    );
    let before = fs::read(fixture.root.join("project.json")).unwrap();
    success(fixture.cli(&["dist"]));
    let config = fixture.read_json("target/lykn/dist/project.json");
    assert_eq!(config["nodeModulesDir"], "manual");
    assert_eq!(config["imports"]["exact"], "./other/exact.js");
    assert_eq!(config["imports"]["built-exact"], "./other/helper.js");
    assert_eq!(config["imports"]["demo/"], "./demo/");
    assert_eq!(config["imports"]["@lykn/demo/"], "./demo/");
    assert_eq!(config["imports"]["other/"], "./other/");
    assert_eq!(config["imports"]["@lykn/other/"], "./other/");
    assert!(config["imports"].get("macro/").is_none());
    assert!(config.get("tasks").is_none() && config.get("permissions").is_none());
    assert!(config["imports"].get("dev").is_none());
    assert_eq!(fs::read(fixture.root.join("project.json")).unwrap(), before);
    let generated = fs::read_to_string(fixture.root.join("target/lykn/dist/demo/main.js")).unwrap();
    assert!(generated.contains("@lykn/demo/helper.js"), "{generated}");
    assert!(generated.contains("@lykn/other/helper.js"), "{generated}");
    let relocated = tempfile::tempdir().unwrap();
    copy_tree(&fixture.root.join("target/lykn/dist"), relocated.path());
    let output = Command::new(env!("CARGO_BIN_EXE_lykn"))
        .args(["run", "--no-prompt", "--cached-only", "demo/main.js"])
        .current_dir(relocated.path())
        .env("DENO_NO_UPDATE_CHECK", "1")
        .output()
        .unwrap();
    assert!(success(output).contains("PASS root imports 42"));
}

#[test]
fn root_npm_defaults_respect_exact_member_keys_and_normalize_once() {
    let fixture = Fixture::new();
    fixture.write("project.json", r#"{"workspace":["./packages/demo","./lib/other","./packages/macros"],"imports":{"db":"npm:@tursodatabase/database@0.8.4","db/":"npm:@tursodatabase/database@0.8.4/","choice":"npm:astring@1.0.0","disabled":"npm:unused@1","local/":"./packages/demo/"}}"#);
    fixture.write("packages/demo/deno.json", r#"{"name":"@fixture/demo","version":"1.0.0","exports":"./main.js","imports":{"choice":"npm:astring@2.0.0","disabled":"jsr:@scope/unused@1","legacy/":"./packages/legacy/"}}"#);
    success(fixture.cli(&["dist"]));
    assert_eq!(
        fixture.read_json("target/lykn/dist/demo/package.json")["dependencies"],
        json!({"@tursodatabase/database":"0.8.4","astring":"2.0.0","@lykn/legacy":"^1.0.0"})
    );
    assert_eq!(
        fixture.read_json("target/lykn/dist/macros/package.json")["dependencies"],
        json!({})
    );
    fixture.write("packages/demo/deno.json", r#"{"name":"@fixture/demo","version":"1.0.0","exports":"./main.js","imports":{"different":"npm:astring@2.0.0"}}"#);
    let output = fixture.cli(&["dist"]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(
        stderr.contains("conflicting versions")
            && stderr.contains("choice")
            && stderr.contains("different"),
        "{stderr}"
    );
}

#[test]
fn root_target_errors_identify_alias_and_target() {
    let fixture = Fixture::new();
    for (target, alias) in [
        ("./packages/demo/missing.lykn", "bad"),
        ("./packages/demo/../outside.lykn", "bad"),
        ("/tmp/outside.js", "bad"),
        ("file:///tmp/outside.js", "bad"),
        ("./packages/demo/helper.lykn?query", "bad"),
        ("./packages/demo/", "@lykn/demo/"),
    ] {
        let imports = if alias == "@lykn/demo/" {
            json!({"demo/":"./packages/demo/","@lykn/demo/":"./lib/other/"})
        } else {
            json!({alias: target})
        };
        let project = json!({"workspace":["./packages/demo","./lib/other","./packages/macros"],"imports":imports});
        fixture.write("project.json", &project.to_string());
        let output = fixture.cli(&["dist"]);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{target}");
        assert!(
            stderr.contains("project.json") && stderr.contains(alias),
            "{stderr}"
        );
    }
}

#[cfg(unix)]
#[test]
fn mapped_symlink_cannot_escape_or_hide_nested_owner() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new();
    symlink(
        fixture.root.join("lib/other/helper.lyk"),
        fixture.root.join("packages/demo/link.lykn"),
    )
    .unwrap();
    fixture.write("project.json", r#"{"workspace":["./packages/demo","./lib/other","./packages/macros"],"imports":{"bad":"./packages/demo/link.lykn"}}"#);
    let output = fixture.cli(&["dist"]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && stderr.contains("symlink"),
        "{stderr}"
    );
    fs::remove_file(fixture.root.join("packages/demo/link.lykn")).unwrap();
    fixture.write(
        "packages/demo/nested/deno.json",
        r#"{"name":"@fixture/nested","version":"1.0.0","exports":"./mod.js"}"#,
    );
    fixture.write(
        "packages/demo/nested/mod.lykn",
        "(export (const value 42))\n",
    );
    fixture.write("project.json", r#"{"workspace":["./packages/demo","./packages/demo/nested","./lib/other"],"imports":{"nested":"./packages/demo/nested/mod.lykn"}}"#);
    success(fixture.cli(&["dist"]));
    assert_eq!(
        fixture.read_json("target/lykn/dist/project.json")["imports"]["nested"],
        "./nested/mod.js"
    );
}

#[test]
fn node_modules_policy_is_preserved_without_inventing_a_default() {
    let fixture = Fixture::new();
    fixture.write(
        "packages/demo/policy.lykn",
        "(bind answer 42)\n(if (not (= answer 42)) (throw (new Error \"policy control\")))\n(console:log \"PASS policy\" answer)\n",
    );
    for policy in [
        None,
        Some(Value::Null),
        Some(json!("auto")),
        Some(json!("manual")),
        Some(json!("none")),
        Some(json!(true)),
        Some(json!(false)),
    ] {
        let mut project =
            json!({"workspace":["./packages/demo","./lib/other","./packages/macros"]});
        if let Some(value) = &policy {
            project["nodeModulesDir"] = value.clone();
        }
        fixture.write("project.json", &project.to_string());
        success(fixture.cli(&["dist"]));
        let staged = fixture.read_json("target/lykn/dist/project.json");
        assert_eq!(
            staged.get("nodeModulesDir"),
            policy.as_ref().filter(|value| !value.is_null())
        );
        let output = Command::new("deno")
            .args([
                "run",
                "--no-prompt",
                "--cached-only",
                "--config",
                "project.json",
                "demo/policy.js",
            ])
            .current_dir(fixture.root.join("target/lykn/dist"))
            .env("DENO_NO_UPDATE_CHECK", "1")
            .output()
            .expect("run native policy control");
        assert!(success(output).contains("PASS policy 42"));
    }
}

#[test]
fn exact_shared_external_override_runs_from_member_config() {
    let fixture = Fixture::new();
    fixture.write(
        "project.json",
        r#"{"workspace":["./packages/demo"],"imports":{"generator":"jsr:@std/path@1.0.0"}}"#,
    );
    fixture.write(
        "packages/demo/deno.json",
        r#"{"name":"@fixture/demo","version":"1.0.0","exports":"./main.js","imports":{"generator":"npm:astring@1.9.0"}}"#,
    );
    fixture.write(
        "packages/demo/main.lykn",
        r#"(import "generator" (generate))
(bind result (generate (obj :type "Literal" :value 42)))
(if (!= result "42") (throw (new Error "Expected generator 42")))
(console:log "PASS external override" result)
"#,
    );
    success(fixture.cli(&["dist"]));
    assert_eq!(
        fixture.read_json("target/lykn/dist/demo/deno.json")["imports"]["generator"],
        "npm:astring@1.9.0"
    );
    assert_eq!(
        fixture.read_json("target/lykn/dist/demo/package.json")["dependencies"],
        json!({"astring":"1.9.0"})
    );
    let relocated = tempfile::tempdir().unwrap();
    copy_tree(&fixture.root.join("target/lykn/dist"), relocated.path());
    let output = Command::new(env!("CARGO_BIN_EXE_lykn"))
        .args(["run", "--no-prompt", "--cached-only", "demo/main.js"])
        .current_dir(relocated.path())
        .env("DENO_NO_UPDATE_CHECK", "1")
        .output()
        .unwrap();
    assert!(success(output).contains("PASS external override 42"));
}

#[test]
fn unresolved_root_member_overlaps_reject_before_staging() {
    let fixture = Fixture::new();
    fixture.write(
        "lib/other/root-helper.lykn",
        "(bind VALUE 7)\n(exports VALUE)\n",
    );
    fixture.write(
        "packages/demo/member-helper.lykn",
        "(bind VALUE 42)\n(exports VALUE)\n",
    );
    fixture.write(
        "packages/demo/main.lykn",
        "(import \"helper\" (VALUE))\n(if (!= VALUE 42) (throw (new Error \"Expected member helper 42\")))\n",
    );
    fixture.write("target/lykn/dist/sentinel", "unchanged");
    for (root_alias, root_target, member_alias, member_target) in [
        (
            "helper",
            "./lib/other/root-helper.lykn",
            "helper",
            "./member-helper.lykn",
        ),
        (
            "helper/",
            "./lib/other/",
            "helper/file.js",
            "./member-helper.lykn",
        ),
        (
            "helper/file.js",
            "./lib/other/root-helper.lykn",
            "helper/",
            "./",
        ),
        (
            "helper",
            "npm:astring@1.9.0",
            "helper",
            "./member-helper.lykn",
        ),
        (
            "helper/",
            "npm:astring@1.9.0/",
            "helper/file.js",
            "npm:astring@1.9.0",
        ),
        (
            "demo/",
            "./packages/demo/",
            "@lykn/demo/",
            "./member-helper.lykn",
        ),
    ] {
        let project = json!({"workspace":["./packages/demo","./lib/other"],"imports":{root_alias:root_target}});
        let member = json!({"name":"@fixture/demo","version":"1.0.0","exports":"./main.js","imports":{member_alias:member_target}});
        fixture.write("project.json", &project.to_string());
        fixture.write("packages/demo/deno.json", &member.to_string());
        let project_before = fs::read(fixture.root.join("project.json")).unwrap();
        let member_before = fs::read(fixture.root.join("packages/demo/deno.json")).unwrap();
        let output = fixture.cli(&["dist"]);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success()
                && stderr.contains("deno.json")
                && stderr.contains("project.json")
                && stderr.contains(member_alias)
                && stderr.contains(root_alias),
            "{stderr}"
        );
        assert_eq!(
            fs::read(fixture.root.join("project.json")).unwrap(),
            project_before
        );
        assert_eq!(
            fs::read(fixture.root.join("packages/demo/deno.json")).unwrap(),
            member_before
        );
        assert_eq!(
            fs::read(fixture.root.join("target/lykn/dist/sentinel")).unwrap(),
            b"unchanged"
        );
        assert!(!fixture.root.join("target/lykn/build/demo/main.js").exists());
    }
}

#[cfg(unix)]
#[test]
fn mapped_build_symlinks_reject_without_writing_outside() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new();
    fixture.write("seed.lykn", "(bind value 42)\n(exports value)\n");
    fixture.write(
        "packages/demo/helper.lykn",
        "(bind value 43)\n(exports value)\n",
    );
    fixture.write(
        "packages/demo/nested/helper.lykn",
        "(bind value 43)\n(exports value)\n",
    );
    let outside = fixture.root.join("outside-owned");
    fs::create_dir_all(&outside).unwrap();
    let seed = outside.join("helper.js");
    success(fixture.cli(&["compile", "seed.lykn", "-o", seed.to_str().unwrap()]));
    let before = fs::read(&seed).unwrap();
    let build = fixture.root.join("target/lykn/build/demo");
    fs::create_dir_all(&build).unwrap();
    for (target, link, destination) in [
        (
            "./target/lykn/build/demo/helper.js",
            build.join("helper.js"),
            seed.clone(),
        ),
        (
            "./target/lykn/build/demo/",
            build.join("helper.js"),
            seed.clone(),
        ),
        (
            "./target/lykn/build/demo/nested/helper.js",
            build.join("nested"),
            outside.clone(),
        ),
        (
            "./target/lykn/build/demo/nested/",
            build.join("nested"),
            outside.clone(),
        ),
        (
            "./target/lykn/build/demo/helper.js",
            build.join("helper.js"),
            outside.join("missing.js"),
        ),
    ] {
        symlink(&destination, &link).unwrap();
        let alias = if target.ends_with('/') {
            "entry/"
        } else {
            "entry"
        };
        let project = json!({"workspace":["./packages/demo"],"imports":{alias:target}});
        fixture.write("project.json", &project.to_string());
        let output = fixture.cli(&["dist"]);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success()
                && stderr.contains("symlink")
                && stderr.contains(alias)
                && stderr.contains("project.json"),
            "{stderr}"
        );
        assert_eq!(fs::read(&seed).unwrap(), before);
        assert!(!outside.join("missing.js").exists());
        fs::remove_file(&link).unwrap();
    }
}
