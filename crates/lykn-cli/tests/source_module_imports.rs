use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use tempfile::TempDir;

struct Fixture {
    _temp: TempDir,
    root: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().expect("create source-import fixture");
        let root = temp.path().canonicalize().expect("canonical fixture root");
        let fixture = Self { _temp: temp, root };
        fixture.write(
            "project.json",
            r#"{"workspace":["./packages/demo"],"imports":{}}"#,
        );
        fixture.write(
            "packages/demo/deno.json",
            r#"{"name":"@fixture/demo","version":"0.0.0","exports":"./a.lykn"}"#,
        );
        fixture
    }

    fn write(&self, relative: &str, contents: &str) {
        let path = self.root.join(relative);
        fs::create_dir_all(path.parent().expect("fixture parent")).expect("create parent");
        fs::write(path, contents).expect("write fixture file");
    }

    fn cli(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .args(args)
            .current_dir(&self.root)
            .env("DENO_NO_UPDATE_CHECK", "1")
            .output()
            .expect("run lykn CLI")
    }

    fn package(&self) -> PathBuf {
        self.root.join("packages/demo")
    }
}

fn assert_success(output: Output, context: &str) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "{context} failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    stdout
}

fn assert_failure(output: Output, expected: &str, context: &str) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(!output.status.success(), "{context} unexpectedly succeeded");
    let combined = format!("{stdout}{stderr}");
    assert!(combined.contains(expected), "{context}: {combined}");
    combined
}

fn completed_generation(fixture: &Fixture, output: Output) -> PathBuf {
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "stable-host build failed\nstdout:\n{}\nstderr:\n{stderr}",
        String::from_utf8_lossy(&output.stdout)
    );
    let path = stderr
        .lines()
        .find_map(|line| line.strip_prefix("Completed stable-host-v1 application generation at "))
        .expect("successful build reports its completed generation");
    let generation = PathBuf::from(path);
    assert!(generation.starts_with(fixture.root.join("target/lykn/app-build/stable-host-v1")));
    generation
}

fn source_tree(fixture: &Fixture) {
    fixture.write(
        "packages/demo/nested/helper.lykn",
        r#"(export (func greet
  :args (:string name)
  :returns :string
  :body (template "hi " name)))
"#,
    );
    fixture.write(
        "packages/demo/side-effect.lykn",
        "(console:log \"side effect\")\n",
    );
    fixture.write(
        "packages/demo/dynamic.lykn",
        "(export (const dynamic-value \"dynamic\"))\n",
    );
    fixture.write(
        "packages/demo/re-export.lykn",
        "(export \"./nested/helper.lykn\" (names greet))\n",
    );
    fixture.write(
        "packages/demo/cycle-a.lykn",
        r#"(import "./cycle-b.lykn" (b))
(export (func a :args () :returns :string :body (b)))
"#,
    );
    fixture.write(
        "packages/demo/cycle-b.lykn",
        r#"(import "./cycle-a.lykn" (a))
(export (func b :args () :returns :string :body "cycle"))
"#,
    );
    fixture.write(
        "packages/demo/helper.lyk",
        "(export (const from-kernel \"kernel\"))\n",
    );
    fixture.write("packages/demo/plain.js", "export const plain = 'plain';\n");
    fixture.write(
        "packages/demo/a.lykn",
        r#"(import "./re-export.lykn" (greet))
(import "./side-effect.lykn")
(import "./cycle-a.lykn" (a))
(import "./helper.lyk" (from-kernel))
(import "./plain.js" (plain))
(console:log (await (dynamic-import "./dynamic.lykn")))
(console:log (greet "friend"))
(console:log (a) from-kernel plain)
"#,
    );
}

#[test]
fn workspace_source_imports_build_and_stage_a_runnable_esm_graph() {
    let fixture = Fixture::new();
    source_tree(&fixture);

    let run = fixture.cli(&["run", "packages/demo/a.lykn"]);
    let run_stdout = assert_success(run, "workspace run");
    assert!(run_stdout.contains("side effect"));
    assert!(run_stdout.contains("dynamic"), "run output: {run_stdout}");
    assert!(run_stdout.contains("hi friend"));
    assert!(run_stdout.contains("cycle kernel plain"));

    let build = fixture.cli(&["build"]);
    assert_success(build, "workspace build");
    let built_entry = fixture.root.join("target/lykn/build/demo/a.js");
    let generated = fs::read_to_string(&built_entry).expect("built entrypoint");
    assert!(generated.contains("./re-export.js"));
    assert!(generated.contains("./side-effect.js"));
    assert!(generated.contains("./helper.js"));
    assert!(generated.contains("./plain.js"));
    assert!(generated.contains("./dynamic.js"));

    let dist = fixture.cli(&["dist"]);
    assert_success(dist, "workspace dist");
    let staged = fixture.root.join("target/lykn/dist/demo");
    let deno = Command::new("deno")
        .args(["check", "a.js"])
        .current_dir(&staged)
        .env("DENO_NO_UPDATE_CHECK", "1")
        .output()
        .expect("run real Deno check on staged consumer");
    assert_success(deno, "staged Deno check");
    let run_staged = Command::new("deno")
        .args(["run", "a.js"])
        .current_dir(&staged)
        .env("DENO_NO_UPDATE_CHECK", "1")
        .output()
        .expect("run real Deno against staged consumer");
    let staged_stdout = assert_success(run_staged, "staged Deno run");
    assert!(staged_stdout.contains("hi friend"));
    assert!(staged_stdout.contains("dynamic"));
    assert!(staged_stdout.contains("cycle kernel plain"));

    assert_success(fixture.cli(&["build", "--dist"]), "deprecated build --dist");
}

#[test]
fn source_resolution_rejects_missing_targets_and_clears_warm_outputs() {
    let fixture = Fixture::new();
    fixture.write("packages/demo/b.lykn", "(export (const value 1))\n");
    fixture.write(
        "packages/demo/a.lykn",
        "(import \"./b.lykn\" (value))\n(console:log value)\n",
    );
    assert_success(fixture.cli(&["build"]), "initial warm-build setup");
    assert!(fixture.root.join("target/lykn/build/demo/a.js").is_file());

    fs::remove_file(fixture.package().join("b.lykn")).expect("remove imported source");
    let output = fixture.cli(&["build"]);
    assert_failure(output, "does not exist", "missing local Lykn target");
    assert!(
        !fixture.root.join("target/lykn/build/demo").exists(),
        "failed warm build must clear previously generated module outputs"
    );
}

#[test]
fn source_resolution_rejects_member_escapes_and_output_collisions() {
    let fixture = Fixture::new();
    fixture.write("outside.lykn", "(export (const outside 1))\n");
    fixture.write(
        "packages/demo/a.lykn",
        "(import \"../outside.lykn\" (outside))\n",
    );
    assert_failure(
        fixture.cli(&["build"]),
        "escapes its workspace member",
        "member-escaping source import",
    );

    fixture.write("packages/demo/a.lykn", "(export (const value 1))\n");
    fixture.write("packages/demo/a.lyk", "(export (const value 2))\n");
    assert_failure(
        fixture.cli(&["dist"]),
        "both emit a.js",
        "same-stem source collision",
    );
    assert!(
        !fixture.root.join("target/lykn/build/demo").exists(),
        "collision must clear generated build outputs"
    );

    fs::remove_file(fixture.package().join("a.lyk")).expect("remove source collision");
    fixture.write("packages/demo/a.js", "export const value = 3;\n");
    assert_failure(
        fixture.cli(&["build"]),
        "both emit a.js",
        "handwritten JavaScript output collision",
    );
}

#[test]
fn stable_host_generations_are_isolated_runnable_and_conservative() {
    let fixture = Fixture::new();
    source_tree(&fixture);
    fixture.write(
        "packages/demo/retired.lykn",
        "(export (const retired-value \"old\"))\n",
    );

    assert_success(fixture.cli(&["build"]), "ordinary build before opt-in");
    let ordinary = fixture.root.join("target/lykn/build/demo");
    let ordinary_entry = fs::read_to_string(ordinary.join("a.js")).expect("ordinary JS");
    let first = completed_generation(
        &fixture,
        fixture.cli(&["build", "--with-stable-intrinsics"]),
    );
    let first_package = first.join("packages/demo");
    assert_eq!(
        fs::read_to_string(first_package.join("a.js")).expect("opt-in JS"),
        ordinary_entry,
        "stable-host output with no eligible ADTs remains byte-identical"
    );
    assert!(!ordinary_entry.contains("/* @__PURE__ */"));
    let ordinary_declarations =
        fs::read_to_string(ordinary.join("nested/helper.d.ts")).expect("ordinary declarations");
    assert_eq!(
        fs::read_to_string(first_package.join("nested/helper.d.ts")).expect("opt-in declarations"),
        ordinary_declarations,
        "application mode preserves conservative declarations"
    );
    assert!(first_package.join("retired.js").is_file());
    let receipt: serde_json::Value = serde_json::from_slice(
        &fs::read(first.join("build.json")).expect("completed build receipt"),
    )
    .expect("valid receipt JSON");
    assert_eq!(receipt["mode"], "stable-host-v1");
    assert_eq!(receipt["compilerVersion"], env!("CARGO_PKG_VERSION"));
    assert_eq!(receipt["emission"], "native-adt-initializer-pure-v1");

    let deno = Command::new("deno")
        .args(["run", "a.js"])
        .current_dir(&first_package)
        .env("DENO_NO_UPDATE_CHECK", "1")
        .output()
        .expect("run real Deno against stable-host ESM");
    let deno_stdout = assert_success(deno, "stable-host Deno execution");
    assert!(deno_stdout.contains("hi friend"));
    assert!(deno_stdout.contains("dynamic"));
    assert!(deno_stdout.contains("cycle kernel plain"));

    fs::remove_file(fixture.package().join("retired.lykn")).expect("remove retired source");
    let second = completed_generation(
        &fixture,
        fixture.cli(&["build", "--with-stable-intrinsics"]),
    );
    assert_ne!(first, second, "each invocation gets a fresh generation");
    assert!(
        first_package.join("retired.js").is_file(),
        "old generation remains readable"
    );
    assert!(
        !second.join("packages/demo/retired.js").exists(),
        "fresh generation cannot inherit stale output"
    );
    assert!(
        ordinary.join("a.js").is_file(),
        "ordinary build remains intact"
    );

    assert_success(fixture.cli(&["dist"]), "ordinary dist after opt-in");
    assert_eq!(
        fs::read_to_string(fixture.root.join("target/lykn/dist/demo/a.js"))
            .expect("ordinary dist entrypoint"),
        ordinary_entry,
        "dist keeps the ordinary conservative output route"
    );
    assert!(ordinary.join("a.js").is_file());
}

#[test]
fn stable_host_late_failure_keeps_completed_generation_and_allows_retry() {
    let fixture = Fixture::new();
    fixture.write(
        "project.json",
        r#"{"workspace":["./packages/demo","./packages/broken"],"imports":{}}"#,
    );
    fixture.write(
        "packages/demo/deno.json",
        r#"{"name":"@fixture/demo","version":"0.0.0","exports":"./a.lykn"}"#,
    );
    fixture.write("packages/demo/a.lykn", "(export (const value \"ready\"))\n");
    fixture.write(
        "packages/broken/deno.json",
        r#"{"name":"@fixture/broken","version":"0.0.0","exports":"./bad.lykn"}"#,
    );
    fixture.write(
        "packages/broken/bad.lykn",
        "(export (const recovered \"ok\"))\n",
    );
    let completed = completed_generation(
        &fixture,
        fixture.cli(&["build", "--with-stable-intrinsics"]),
    );
    assert!(completed.join("packages/demo/a.js").is_file());
    let mode_root = fixture.root.join("target/lykn/app-build/stable-host-v1");
    fixture.write("packages/broken/bad.lykn", "(func incomplete\n");
    let failed = fixture.cli(&["build", "--with-stable-intrinsics"]);
    assert_failure(failed, "error", "late member build failure");
    assert!(completed.join("packages/demo/a.js").is_file());
    let visible_generations = fs::read_dir(&mode_root)
        .expect("read application mode root")
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("generation-")
        })
        .count();
    assert_eq!(visible_generations, 1, "failed work is never finalized");

    fixture.write(
        "packages/broken/bad.lykn",
        "(export (const recovered \"ok\"))\n",
    );
    let retried = completed_generation(
        &fixture,
        fixture.cli(&["build", "--with-stable-intrinsics"]),
    );
    assert_ne!(completed, retried);
    assert!(retried.join("packages/demo/a.js").is_file());
    assert!(retried.join("packages/broken/bad.js").is_file());
}

#[test]
fn stable_host_conflicts_fail_before_output_and_symlinked_mode_root_is_rejected() {
    let fixture = Fixture::new();
    fixture.write("packages/demo/a.lykn", "(export (const value \"ok\"))\n");
    for incompatible in ["--browser", "--dist", "--npm"] {
        let failed = fixture.cli(&["build", "--with-stable-intrinsics", incompatible]);
        assert_failure(failed, "cannot be used with", incompatible);
        assert!(
            !fixture.root.join("target").exists(),
            "parse error writes no output"
        );
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;

        let outside = fixture.root.join("outside");
        fs::create_dir(&outside).expect("create symlink target");
        let app_build = fixture.root.join("target/lykn/app-build");
        fs::create_dir_all(app_build.parent().expect("target parent"))
            .expect("create safe ancestors");
        symlink(&outside, &app_build).expect("link opted output ancestor");
        let failed = fixture.cli(&["build", "--with-stable-intrinsics"]);
        assert_failure(failed, "symlink", "symlinked opted output ancestor");
        assert!(
            fs::read_dir(outside)
                .expect("inspect symlink target")
                .next()
                .is_none(),
            "the redirected location remains untouched"
        );
    }
}

#[test]
fn source_like_object_properties_are_plain_data_and_standalone_run_is_explicit() {
    let fixture = Fixture::new();
    let object_source = r#"(console:log (JSON:stringify (obj
  :import "./missing.lykn"
  :export "./missing.lyk"
  :dynamic-import "./also-missing.lykn")))
"#;
    fixture.write("packages/demo/object.lykn", object_source);
    fixture.write(
        "packages/demo/switch-label.lyk",
        r#"(const dynamic-import "case-label")
(switch "case-label"
  (dynamic-import "./missing.lykn" (console:log "matched") (break))
  (default (console:log "wrong case")))
"#,
    );
    assert_success(fixture.cli(&["build"]), "object-property build");
    let object_js = fs::read_to_string(fixture.root.join("target/lykn/build/demo/object.js"))
        .expect("object build output");
    assert!(object_js.contains("./missing.lykn"));
    assert!(object_js.contains("./missing.lyk"));
    assert!(object_js.contains("./also-missing.lykn"));
    assert!(
        fixture
            .root
            .join("target/lykn/build/demo/switch-label.js")
            .is_file()
    );

    fixture.write("standalone.lykn", "(import \"./missing.lykn\" (missing))\n");
    assert_failure(
        fixture.cli(&["run", "standalone.lykn"]),
        "standalone `lykn run` cannot resolve relative `.lykn` or `.lyk` module imports",
        "standalone source import",
    );

    fixture.write(
        "standalone-data/entry.lyk",
        r#"(const dynamic-import "case-label")
(switch "case-label"
  (dynamic-import "./missing.lykn" (console:log "matched") (break))
  (default (console:log "wrong case")))
"#,
    );
    let output = fixture.cli(&["run", "standalone-data/entry.lyk"]);
    let stdout = assert_success(output, "standalone switch data control");
    assert!(stdout.contains("matched"));
}

#[test]
fn compiler_only_emission_keeps_written_module_suffix() {
    let fixture = Fixture::new();
    fixture.write(
        "source.lykn",
        "(import \"./b.lykn\" (b))\n(import \"./helper.ts\" (helper))\n(import \"jsr:@std/path@1.1.4\" (join))\n(import \"npm:chalk@5\" (chalk))\n",
    );
    let output = fixture.cli(&["compile", "source.lykn", "-o", "compiled.js"]);
    assert_success(output, "single-file compile");
    let compiled = fs::read_to_string(fixture.root.join("compiled.js")).expect("compiled JS");
    assert!(compiled.contains("./b.lykn"));
    assert!(compiled.contains("./helper.ts"));
    assert!(compiled.contains("jsr:@std/path@1.1.4"));
    assert!(compiled.contains("npm:chalk@5"));
}

#[cfg(unix)]
#[test]
fn symlinked_source_import_cannot_escape_the_member() {
    use std::os::unix::fs::symlink;

    let fixture = Fixture::new();
    fixture.write("outside.lykn", "(export (const outside 1))\n");
    symlink(
        fixture.root.join("outside.lykn"),
        fixture.package().join("escape.lykn"),
    )
    .expect("create symlinked source");
    fixture.write(
        "packages/demo/a.lykn",
        "(import \"./escape.lykn\" (outside))\n",
    );
    assert_failure(
        fixture.cli(&["build"]),
        "symlink outside its workspace member",
        "symlink escape source",
    );
}

#[cfg(unix)]
#[test]
fn handwritten_javascript_symlink_outside_member_keeps_existing_behavior() {
    use std::os::unix::fs::symlink;

    let fixture = Fixture::new();
    fixture.write("external.js", "export const message = 'external JS';\n");
    symlink(
        fixture.root.join("external.js"),
        fixture.package().join("linked.js"),
    )
    .expect("create external JavaScript link");
    fixture.write(
        "packages/demo/main.lykn",
        "(import \"./linked.js\" (message))\n(console:log message)\n",
    );

    let output = fixture.cli(&["run", "packages/demo/main.lykn"]);
    let stdout = assert_success(output, "workspace import through JS symlink");
    assert!(stdout.contains("external JS"));
}

#[test]
fn nested_workspace_members_keep_owned_build_dist_and_run_paths() {
    let fixture = Fixture::new();
    fixture.write(
        "project.json",
        r#"{"workspace":["packages/parent","packages/parent/child"],"imports":{}}"#,
    );
    fixture.write(
        "packages/parent/deno.json",
        r#"{"name":"@fixture/parent","version":"0.0.0","exports":"./main.lykn"}"#,
    );
    fixture.write(
        "packages/parent/child/deno.json",
        r#"{"name":"@fixture/child","version":"0.0.0","exports":"./b.lykn"}"#,
    );
    fixture.write(
        "packages/parent/nested/helper.lykn",
        "(export (func message :args () :returns :string :body \"nested parent source\"))\n",
    );
    fixture.write(
        "packages/parent/main.lykn",
        "(import \"./nested/helper.lykn\" (message))\n(console:log (message))\n",
    );
    fixture.write(
        "packages/parent/child/b.lykn",
        "(console:log \"child entry\" import:meta:url)\n",
    );

    assert_success(fixture.cli(&["build"]), "nested member build");
    assert!(
        fixture
            .root
            .join("target/lykn/build/parent/nested/helper.js")
            .is_file()
    );
    assert!(fixture.root.join("target/lykn/build/child/b.js").is_file());
    assert!(
        !fixture
            .root
            .join("target/lykn/build/parent/child/b.js")
            .exists(),
        "child-owned output must not be duplicated under its parent member"
    );

    let parent_run = fixture.cli(&["run", "packages/parent/main.lykn"]);
    assert!(assert_success(parent_run, "parent member run").contains("nested parent source"));
    let child_run = fixture.cli(&["run", "packages/parent/child/b.lykn"]);
    let child_stdout = assert_success(child_run, "nested child member run");
    assert!(child_stdout.contains("file://"));
    assert!(child_stdout.contains("/target/lykn/build/child/b.js"));
    assert!(!child_stdout.contains("/target/lykn/build/parent/child/b.js"));

    assert_success(fixture.cli(&["dist"]), "nested member dist");
    assert!(fixture.root.join("target/lykn/dist/child/b.js").is_file());
    assert!(
        !fixture
            .root
            .join("target/lykn/dist/parent/child/b.js")
            .exists(),
        "child-owned staged output must not be duplicated under parent dist"
    );
}

#[test]
fn warm_macro_build_does_not_stage_nested_member_outputs_in_parent() {
    let fixture = Fixture::new();
    fixture.write(
        "project.json",
        r#"{"workspace":["./packages/parent-macros"],"imports":{}}"#,
    );
    fixture.write(
        "packages/parent-macros/deno.json",
        r#"{"name":"@fixture/parent-macros","version":"0.0.0","exports":"./mod.lykn","lykn":{"kind":"macro-module","macroEntry":"mod.lykn"}}"#,
    );
    fixture.write(
        "packages/parent-macros/mod.lykn",
        "(export (const own-macro-source \"parent\"))\n",
    );
    fixture.write(
        "packages/parent-macros/own.lykn",
        "(export (const own-sibling-source \"parent sibling\"))\n",
    );
    fixture.write(
        "packages/parent-macros/child/deno.json",
        r#"{"name":"@fixture/child","version":"0.0.0","exports":"./b.lykn"}"#,
    );
    fixture.write(
        "packages/parent-macros/child/b.lykn",
        "(export (func child-source :args () :returns :string :body \"child\"))\n",
    );

    assert_success(
        fixture.cli(&["build"]),
        "parent-only macro build before declaring nested member",
    );
    let old_parent_build = fixture.root.join("target/lykn/build/parent-macros");
    assert!(old_parent_build.join("child/b.js").is_file());
    assert!(old_parent_build.join("child/b.d.ts").is_file());

    fixture.write(
        "project.json",
        r#"{"workspace":["./packages/parent-macros","./packages/parent-macros/child"],"imports":{}}"#,
    );
    assert_success(
        fixture.cli(&["dist"]),
        "dist directly from warm parent macro build",
    );

    let parent_dist = fixture.root.join("target/lykn/dist/parent-macros");
    assert!(parent_dist.join("mod.lykn").is_file());
    assert!(parent_dist.join("mod.js").is_file());
    assert!(parent_dist.join("own.lykn").is_file());
    assert!(parent_dist.join("own.js").is_file());
    assert!(!parent_dist.join("child/deno.json").exists());
    assert!(!parent_dist.join("child/b.lykn").exists());
    assert!(!parent_dist.join("child/b.js").exists());
    assert!(!parent_dist.join("child/b.d.ts").exists());
    assert!(fixture.root.join("target/lykn/dist/child/b.js").is_file());
}

#[cfg(unix)]
#[test]
fn nested_member_imports_are_rejected_through_warm_build_run_and_dist() {
    use std::os::unix::fs::symlink;

    let fixture = Fixture::new();
    fixture.write(
        "project.json",
        r#"{"workspace":["packages/parent","packages/parent/child"],"imports":{}}"#,
    );
    fixture.write(
        "packages/parent/deno.json",
        r#"{"name":"@fixture/parent","version":"0.0.0","exports":"./main.lykn"}"#,
    );
    fixture.write(
        "packages/parent/child/deno.json",
        r#"{"name":"@fixture/child","version":"0.0.0","exports":"./b.lykn"}"#,
    );
    fixture.write("packages/parent/main.lykn", "(console:log \"parent\")\n");
    fixture.write(
        "packages/parent/child/b.lykn",
        "(export (const value \"child\"))\n",
    );
    assert_success(fixture.cli(&["build"]), "warm nested build setup");
    assert_success(fixture.cli(&["dist"]), "warm nested dist setup");

    fixture.write(
        "packages/parent/main.lykn",
        "(import \"./child/b.lykn\" (value))\n(console:log value)\n",
    );
    assert_failure(
        fixture.cli(&["build"]),
        "belongs to nested workspace member \"packages/parent/child\"",
        "direct cross-member source import build",
    );
    assert!(
        !fixture
            .root
            .join("target/lykn/build/parent/main.js")
            .exists(),
        "failed warm parent build must not leave its earlier output"
    );
    assert_failure(
        fixture.cli(&["run", "packages/parent/main.lykn"]),
        "belongs to nested workspace member \"packages/parent/child\"",
        "direct cross-member source import run",
    );
    assert_failure(
        fixture.cli(&["dist"]),
        "belongs to nested workspace member \"packages/parent/child\"",
        "direct cross-member source import dist",
    );
    assert!(
        !fixture.root.join("target/lykn/dist/parent").exists(),
        "failed dist must not leave the previous parent package"
    );

    fs::remove_file(fixture.root.join("packages/parent/main.lykn"))
        .expect("remove direct import entry");
    symlink(
        fixture.root.join("packages/parent/child/b.lykn"),
        fixture.root.join("packages/parent/linked-child.lykn"),
    )
    .expect("create cross-member source symlink");
    fixture.write(
        "packages/parent/main.lykn",
        "(import \"./linked-child.lykn\" (value))\n",
    );
    for (command, args) in [
        ("build", vec!["build"]),
        ("run", vec!["run", "packages/parent/main.lykn"]),
        ("dist", vec!["dist"]),
    ] {
        assert_failure(
            fixture.cli(&args),
            "belongs to nested workspace member \"packages/parent/child\"",
            &format!("symlinked cross-member source import {command}"),
        );
    }
}
