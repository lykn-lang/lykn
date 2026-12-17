use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

struct Fixture {
    temp: TempDir,
    root: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        Self { temp, root }
    }

    fn write(&self, path: &str, contents: &str) {
        let path = self.root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    fn project(&self, value: Value) {
        self.write("project.json", &value.to_string());
    }

    fn member(&self, path: &str, name: &str, kind: &str, imports: Value) {
        self.write(
            &format!("{path}/deno.json"),
            &json!({"name":name,"version":"1.0.0","exports":"./mod.js",
                "lykn":{"kind":kind},"imports":imports})
            .to_string(),
        );
    }

    // Import-only members in these fixtures have no mod source to export.
    fn member_without_exports(&self, path: &str, name: &str, kind: &str, imports: Value) {
        self.write(
            &format!("{path}/deno.json"),
            &json!({"name":name,"version":"1.0.0","exports":null,
                "lykn":{"kind":kind},"imports":imports})
            .to_string(),
        );
    }

    fn dist(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .arg("dist")
            .current_dir(&self.root)
            .output()
            .unwrap()
    }

    fn relocate(&self) -> TempDir {
        fn copy(source: &Path, target: &Path) {
            fs::create_dir_all(target).unwrap();
            for entry in fs::read_dir(source).unwrap() {
                let entry = entry.unwrap();
                let destination = target.join(entry.file_name());
                if entry.file_type().unwrap().is_dir() {
                    copy(&entry.path(), &destination);
                } else {
                    fs::copy(entry.path(), destination).unwrap();
                }
            }
        }
        let relocated = tempfile::tempdir().unwrap();
        copy(&self.root.join("target/lykn/dist"), relocated.path());
        relocated
    }

    fn staged(&self, path: &str) -> Value {
        serde_json::from_slice(&fs::read(self.root.join("target/lykn/dist").join(path)).unwrap())
            .unwrap()
    }
}

fn success(output: Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        output.status.success(),
        "{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    stdout
}

fn run(root: &Path, program: &str) -> String {
    success(
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .args(["run", "--no-prompt", "--cached-only", program])
            .current_dir(root)
            .env("DENO_NO_UPDATE_CHECK", "1")
            .output()
            .unwrap(),
    )
}

#[test]
fn member_local_maps_own_exact_prefix_and_output_spellings() {
    let f = Fixture::new();
    f.project(
        json!({"workspace":["./packages/demo","./packages/tool","./lib/root"],
        "imports":{"helper":"./lib/root/mod.lykn","legacy/":"./packages/demo/"}}),
    );
    f.member("lib/root", "@test/root", "runtime", json!({}));
    f.write("lib/root/mod.lykn", "(bind VALUE 7)\n(exports VALUE)\n");
    f.member(
        "packages/demo",
        "@test/demo",
        "runtime",
        json!({
            "helper":"./helper.lykn",
            "local/":"./parts/",
            "output":"./parts/second.js",
            "legacy/exact.js":"./helper.lykn",
            "legacy/nested/":"./parts/"
        }),
    );
    f.write(
        "packages/demo/helper.lykn",
        "(bind VALUE 42)\n(exports VALUE)\n",
    );
    f.write(
        "packages/demo/parts/first.lyk",
        "(bind VALUE 42)\n(exports VALUE)\n",
    );
    f.write(
        "packages/demo/parts/second.lykn",
        "(bind VALUE 42)\n(exports VALUE)\n",
    );
    f.write(
        "packages/demo/relative.lykn",
        "(bind VALUE 42)\n(exports VALUE)\n",
    );
    f.write(
        "packages/demo/mod.lykn",
        r#"(import "helper" (VALUE))
(import "local/first.js" ((alias VALUE first)))
(import "output" ((alias VALUE second)))
(import "legacy/exact.js" ((alias VALUE exact)))
(import "legacy/nested/second.js" ((alias VALUE nested)))
(import "./relative.lykn" ((alias VALUE relative)))
(if (not (and (= VALUE 42) (= first 42) (= second 42) (= exact 42) (= nested 42) (= relative 42)))
  (throw (new Error "member ownership failed")))
(console.log "PASS member ownership" VALUE)
"#,
    );
    f.member(
        "packages/tool",
        "@test/tool",
        "tooling",
        json!({"helper":"./helper.lyk"}),
    );
    f.write(
        "packages/tool/helper.lyk",
        "(bind VALUE 21)\n(exports VALUE)\n",
    );
    f.write(
        "packages/tool/mod.lykn",
        r#"(import "helper" (VALUE))
(if (not (= VALUE 21)) (throw (new Error "tool ownership failed")))
(console.log "PASS tool ownership" VALUE)
"#,
    );
    let before = fs::read(f.root.join("packages/demo/deno.json")).unwrap();
    success(f.dist());
    assert_eq!(
        before,
        fs::read(f.root.join("packages/demo/deno.json")).unwrap()
    );
    let root = f.staged("project.json");
    let demo = f.staged("demo/deno.json");
    let tool = f.staged("tool/deno.json");
    assert_eq!(root["imports"]["helper"], "./root/mod.js");
    assert_eq!(demo["imports"]["helper"], "./helper.js");
    assert_eq!(demo["imports"]["local/"], "./parts/");
    assert_eq!(demo["imports"]["output"], "./parts/second.js");
    assert_eq!(demo["imports"]["@lykn/legacy/exact.js"], "./helper.js");
    assert_eq!(demo["imports"]["@lykn/legacy/nested/"], "./parts/");
    assert!(tool["imports"].get("local/").is_none());
    assert_eq!(tool["imports"]["helper"], "./helper.js");
    let relocated = f.relocate();
    assert!(run(relocated.path(), "demo/mod.js").contains("PASS member ownership 42"));
    assert!(run(relocated.path(), "tool/mod.js").contains("PASS tool ownership 21"));
    assert!(f.temp.path().exists());
}

#[test]
fn member_external_alias_runs_without_consumer_rescue() {
    let f = Fixture::new();
    f.project(json!({"workspace":["./packages/demo"]}));
    f.member(
        "packages/demo",
        "@test/demo",
        "runtime",
        json!({
            "generator":"npm:astring@1.9.0", "generator/":"npm:astring@1.9.0/"
        }),
    );
    f.write(
        "packages/demo/mod.lykn",
        r#"(import "generator" (generate))
(bind result (generate (obj :type "Literal" :value 42)))
(if (!= result "42") (throw (new Error "Expected generator 42")))
(console.log "PASS generator" result)
"#,
    );
    success(f.dist());
    assert_eq!(
        f.staged("demo/deno.json")["imports"]["generator"],
        "npm:astring@1.9.0"
    );
    assert_eq!(
        f.staged("demo/package.json")["dependencies"]["astring"],
        "1.9.0"
    );
    let relocated = f.relocate();
    assert!(run(relocated.path(), "demo/mod.js").contains("PASS generator 42"));
}

#[test]
fn local_override_removes_root_npm_dependency() {
    let f = Fixture::new();
    f.project(json!({"workspace":["./packages/demo"],
        "imports":{"helper":"npm:astring@1.9.0"}}));
    f.member(
        "packages/demo",
        "@test/demo",
        "runtime",
        json!({"helper":"./helper.lykn"}),
    );
    f.write(
        "packages/demo/helper.lykn",
        "(bind VALUE 42)\n(exports VALUE)\n",
    );
    f.write(
        "packages/demo/mod.lykn",
        r#"(import "helper" (VALUE))
(if (not (= VALUE 42)) (throw (new Error "local override failed")))
(console.log "PASS local override" VALUE)
"#,
    );
    success(f.dist());
    assert_eq!(f.staged("demo/package.json")["dependencies"], json!({}));
    assert_eq!(
        f.staged("demo/deno.json")["imports"]["helper"],
        "./helper.js"
    );
    let relocated = f.relocate();
    assert!(run(relocated.path(), "demo/mod.js").contains("PASS local override 42"));
}

#[test]
fn raw_and_staged_workspace_agree_on_opposing_prefixes() {
    let f = Fixture::new();
    f.project(json!({"workspace":["./packages/demo","./packages/root"],
        "imports":{"legacy/nested/":"./packages/root/","other/":"./packages/root/",
            "local/specific.js":"./target/lykn/build/root/value.js"}}));
    f.member_without_exports("packages/root", "@test/root", "runtime", json!({}));
    f.write(
        "packages/root/value.lykn",
        "(bind VALUE 7)\n(exports VALUE)\n",
    );
    f.member(
        "packages/demo",
        "@test/demo",
        "runtime",
        json!({
            "legacy/":"./local/","other/value.js":"./helper.js","local/":"./local/"
        }),
    );
    f.write(
        "packages/demo/local/nested/value.lykn",
        "(bind VALUE 42)\n(exports VALUE)\n",
    );
    f.write(
        "packages/demo/helper.lykn",
        "(bind VALUE 42)\n(exports VALUE)\n",
    );
    f.write(
        "packages/demo/local/specific.lykn",
        "(bind VALUE 42)\n(exports VALUE)\n",
    );
    f.write(
        "packages/demo/mod.lykn",
        r#"(import "legacy/nested/value.js" ((alias VALUE broad)))
(import "other/value.js" ((alias VALUE exact)))
(import "local/specific.js" ((alias VALUE specific)))
(if (not (and (= broad 42) (= exact 42) (= specific 42))) (throw (new Error "prefix ownership failed")))
(console.log "PASS opposing prefixes" broad exact specific)
"#,
    );
    success(f.dist());
    let relocated = f.relocate();
    assert!(run(relocated.path(), "demo/mod.js").contains("PASS opposing prefixes 42 42 42"));
    // Compile the same source to raw-owner JS only after staging. This is a
    // source-side control, and no generated staged file is modified.
    for path in [
        "packages/root/value",
        "packages/demo/local/nested/value",
        "packages/demo/local/specific",
        "packages/demo/helper",
        "packages/demo/mod",
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_lykn"))
            .arg("compile")
            .arg(format!("{path}.lykn"))
            .arg("-o")
            .arg(format!("{path}.js"))
            .current_dir(&f.root)
            .output()
            .unwrap();
        success(output);
    }
    assert!(run(&f.root, "packages/demo/mod.js").contains("PASS opposing prefixes 42 42 42"));
}

#[test]
fn invalid_targets_and_generated_alias_collisions_fail_before_clear() {
    let f = Fixture::new();
    f.project(
        json!({"workspace":["./packages/demo","./packages/demo/nested"],
        "imports":{"legacy/":"./packages/demo/"}}),
    );
    f.member("packages/demo/nested", "@test/nested", "runtime", json!({}));
    f.write(
        "packages/demo/nested/mod.lykn",
        "(bind VALUE 42)\n(exports VALUE)\n",
    );
    f.write(
        "packages/demo/helper.lykn",
        "(bind VALUE 42)\n(exports VALUE)\n",
    );
    f.write(
        "packages/demo/other.lyk",
        "(bind VALUE 7)\n(exports VALUE)\n",
    );
    f.write("target/lykn/dist/sentinel", "unchanged");
    for target in [
        "./missing.lykn",
        "./stale.js",
        "./../outside.lykn",
        "/tmp/outside.js",
        "file:///tmp/outside.js",
        "./nested/mod.lykn",
        "./helper.lykn?query",
    ] {
        f.member_without_exports(
            "packages/demo",
            "@test/demo",
            "runtime",
            json!({"bad":target}),
        );
        let before = fs::read(f.root.join("packages/demo/deno.json")).unwrap();
        let output = f.dist();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success()
                && stderr.contains("deno.json")
                && stderr.contains("bad")
                && stderr.contains(target),
            "{stderr}"
        );
        assert_eq!(
            before,
            fs::read(f.root.join("packages/demo/deno.json")).unwrap()
        );
        assert_eq!(
            fs::read(f.root.join("target/lykn/dist/sentinel")).unwrap(),
            b"unchanged"
        );
    }
    f.member_without_exports(
        "packages/demo",
        "@test/demo",
        "runtime",
        json!({
            "legacy/helper.js":"./helper.lykn", "@lykn/legacy/helper.js":"./other.lyk"
        }),
    );
    let output = f.dist();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success()
            && stderr.contains("incompatible generated alias")
            && stderr.contains("project.json")
            && stderr.contains("deno.json"),
        "{stderr}"
    );
    assert_eq!(
        fs::read(f.root.join("target/lykn/dist/sentinel")).unwrap(),
        b"unchanged"
    );
}

#[cfg(unix)]
#[test]
fn member_symlinks_and_ambiguous_outputs_are_rejected() {
    use std::os::unix::fs::symlink;
    let f = Fixture::new();
    f.project(json!({"workspace":["./packages/demo"]}));
    f.write(
        "packages/demo/helper.lykn",
        "(bind VALUE 42)\n(exports VALUE)\n",
    );
    f.write("outside.lykn", "(bind VALUE 7)\n(exports VALUE)\n");
    symlink(
        f.root.join("outside.lykn"),
        f.root.join("packages/demo/link.lykn"),
    )
    .unwrap();
    f.member_without_exports(
        "packages/demo",
        "@test/demo",
        "runtime",
        json!({"bad":"./link.lykn"}),
    );
    let output = f.dist();
    assert!(!output.status.success(), "symlink accepted");
    fs::remove_file(f.root.join("packages/demo/link.lykn")).unwrap();
    symlink(
        f.root.join("absent.js"),
        f.root.join("packages/demo/helper.js"),
    )
    .unwrap();
    f.member_without_exports(
        "packages/demo",
        "@test/demo",
        "runtime",
        json!({"bad":"./helper.js"}),
    );
    let output = f.dist();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && stderr.contains("symlink"),
        "{stderr}"
    );
    fs::remove_file(f.root.join("packages/demo/helper.js")).unwrap();
    symlink(
        f.root.join("absent-directory"),
        f.root.join("packages/demo/link-dir"),
    )
    .unwrap();
    f.member_without_exports(
        "packages/demo",
        "@test/demo",
        "runtime",
        json!({"bad":"./link-dir/helper.js"}),
    );
    let output = f.dist();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && stderr.contains("symlink"),
        "{stderr}"
    );
    fs::remove_file(f.root.join("packages/demo/link-dir")).unwrap();
    f.write("packages/demo/helper.js", "export const VALUE = 7;\n");
    f.member_without_exports(
        "packages/demo",
        "@test/demo",
        "runtime",
        json!({"bad":"./helper.js"}),
    );
    let output = f.dist();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && stderr.contains("ambiguous"),
        "{stderr}"
    );
}
