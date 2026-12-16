use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::time::{Duration, UNIX_EPOCH};

use tempfile::TempDir;

struct Fixture {
    _temp: TempDir,
    root: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().expect("create live-dist fixture");
        let root = temp.path().canonicalize().expect("canonical fixture root");
        let fixture = Self { _temp: temp, root };
        fixture.write(
            "project.json",
            r#"{"workspace":["./packages/demo"],"imports":{}}"#,
        );
        fixture.package_config(
            r#"{"name":"@fixture/demo","version":"0.0.0","exports":"./main.lykn"}"#,
        );
        fixture
    }

    fn write(&self, relative: &str, contents: &str) {
        let path = self.root.join(relative);
        fs::create_dir_all(path.parent().expect("fixture parent")).expect("create fixture parent");
        fs::write(path, contents).expect("write fixture file");
    }

    fn package_config(&self, contents: &str) {
        self.write("packages/demo/deno.json", contents);
    }

    fn cli(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .args(args)
            .current_dir(&self.root)
            .env("DENO_NO_UPDATE_CHECK", "1")
            .output()
            .expect("run real lykn CLI")
    }

    fn staged_consumer(&self) -> String {
        let staged = self.root.join("target/lykn/dist/demo");
        let check = Command::new("deno")
            .args(["check", "main.js"])
            .current_dir(&staged)
            .env("DENO_NO_UPDATE_CHECK", "1")
            .output()
            .expect("run real Deno check on staged package");
        assert_success(check, "staged Deno check");

        let run = Command::new("deno")
            .args(["run", "main.js"])
            .current_dir(staged)
            .env("DENO_NO_UPDATE_CHECK", "1")
            .output()
            .expect("run real Deno against staged package");
        assert_success(run, "staged Deno run")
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

fn package_with_removed_module(kind: &str) -> Fixture {
    let fixture = Fixture::new();
    fixture.package_config(&format!(
        r#"{{"name":"@fixture/demo","version":"0.0.0","exports":"./main.lykn","lykn":{{"kind":"{kind}"}}}}"#
    ));
    fixture.write(
        "packages/demo/main.lykn",
        "(import \"./nested/stays.js\" (stay))\n(console:log stay)\n",
    );
    fixture.write(
        "packages/demo/nested/removed.lykn",
        "(export (func removed-value :args () :returns :string :body \"removed source\"))\n",
    );
    fixture.write(
        "packages/demo/nested/stays.js",
        "export const stay = \"current authored JS\";\n",
    );
    fixture
}

fn assert_removed_module_is_not_staged(kind: &str) {
    let fixture = package_with_removed_module(kind);
    assert_success(fixture.cli(&["build"]), "initial warm build");
    let build = fixture.root.join("target/lykn/build/demo/nested");
    assert!(build.join("removed.js").is_file());
    assert!(build.join("removed.d.ts").is_file());

    fs::remove_file(fixture.root.join("packages/demo/nested/removed.lykn"))
        .expect("remove unreferenced Lykn source");
    assert_success(fixture.cli(&["dist"]), "dist after source removal");

    assert!(
        build.join("removed.js").is_file(),
        "dist must not prune explicit build-cache output"
    );
    let dist = fixture.root.join("target/lykn/dist/demo/nested");
    assert!(!dist.join("removed.js").exists());
    assert!(!dist.join("removed.d.ts").exists());
    assert!(dist.join("stays.js").is_file());
    assert!(
        !dist.join("stays.d.ts").exists(),
        "raw JS has no declaration input"
    );
    assert!(fixture.root.join("target/lykn/dist/demo/main.js").is_file());
    assert!(fixture.staged_consumer().contains("current authored JS"));
}

#[test]
fn runtime_dist_selects_current_sources_after_removal() {
    assert_removed_module_is_not_staged("runtime");
}

#[test]
fn tooling_dist_selects_current_sources_after_removal() {
    assert_removed_module_is_not_staged("tooling");
}

#[test]
fn macro_dist_omits_removed_build_output_and_keeps_parent_macro_body() {
    let fixture = Fixture::new();
    fixture.write(
        "packages/demo/deno.json",
        r#"{"name":"@fixture/demo","version":"0.0.0","exports":"./mod.lykn","lykn":{"kind":"macro-module","macroEntry":"mod.lykn"}}"#,
    );
    let macro_source = "(export (macro fixture-identity (value) `,value))\n";
    fixture.write("packages/demo/mod.lykn", macro_source);
    fixture.write(
        "packages/demo/nested/removed.lykn",
        "(export (func removed-value :args () :returns :string :body \"removed source\"))\n",
    );

    assert_success(fixture.cli(&["build"]), "initial warm macro build");
    let build = fixture.root.join("target/lykn/build/demo/nested");
    assert!(build.join("removed.js").is_file());
    assert!(build.join("removed.d.ts").is_file());

    fs::remove_file(fixture.root.join("packages/demo/nested/removed.lykn"))
        .expect("remove unreferenced macro-package source");
    assert_success(fixture.cli(&["dist"]), "macro dist after source removal");

    let dist = fixture.root.join("target/lykn/dist/demo");
    assert_eq!(
        fs::read_to_string(dist.join("mod.lykn")).unwrap(),
        macro_source
    );
    assert!(!dist.join("nested/removed.js").exists());
    assert!(!dist.join("nested/removed.d.ts").exists());
    assert!(dist.join("mod.js").is_file());
}

#[test]
fn authored_javascript_replaces_a_newer_cached_lykn_output() {
    let fixture = Fixture::new();
    fixture.write(
        "packages/demo/main.lykn",
        "(import \"./nested/reused.js\" (value))\n(console:log (value))\n",
    );
    fixture.write(
        "packages/demo/nested/reused.lykn",
        "(export (func value :args () :returns :string :body \"old compiled value\"))\n",
    );
    assert_success(fixture.cli(&["build"]), "initial Lykn build");

    let build_output = fixture.root.join("target/lykn/build/demo/nested/reused.js");
    assert!(
        fs::read_to_string(&build_output)
            .unwrap()
            .contains("old compiled value")
    );
    fs::remove_file(fixture.root.join("packages/demo/nested/reused.lykn"))
        .expect("remove previous Lykn source");

    let authored_source = fixture.root.join("packages/demo/nested/reused.js");
    fixture.write(
        "packages/demo/nested/reused.js",
        "export function value() { return \"authored now\"; }\n",
    );
    let old_time = UNIX_EPOCH + Duration::from_secs(946_684_800);
    fs::File::open(&authored_source)
        .expect("open authored JS source")
        .set_times(fs::FileTimes::new().set_modified(old_time))
        .expect("set old authored-source mtime");
    assert!(
        fs::metadata(&build_output).unwrap().modified().unwrap() > old_time,
        "cached output should have a newer mtime than authored source"
    );

    assert_success(fixture.cli(&["dist"]), "dist with reused authored JS path");
    let expected = "export function value() { return \"authored now\"; }\n";
    assert_eq!(fs::read_to_string(&build_output).unwrap(), expected);
    let staged = fixture.root.join("target/lykn/dist/demo/nested/reused.js");
    assert_eq!(fs::read_to_string(staged).unwrap(), expected);
    assert!(fixture.staged_consumer().contains("authored now"));
}

#[test]
fn byte_identical_newer_authored_source_refreshes_cached_output() {
    let fixture = Fixture::new();
    fixture.package_config(r#"{"name":"@fixture/demo","version":"0.0.0","exports":"./main.js"}"#);
    let expected = "export const value = \"authored\";\n";
    fixture.write("packages/demo/main.js", expected);
    assert_success(fixture.cli(&["build"]), "initial authored JS build");

    let authored_source = fixture.root.join("packages/demo/main.js");
    let build_output = fixture.root.join("target/lykn/build/demo/main.js");
    assert_eq!(
        fs::read(&authored_source).unwrap(),
        fs::read(&build_output).unwrap()
    );

    let old_time = UNIX_EPOCH + Duration::from_secs(946_684_800);
    let newer_time = UNIX_EPOCH + Duration::from_secs(946_684_802);
    fs::File::open(&build_output)
        .expect("open cached build output")
        .set_times(fs::FileTimes::new().set_modified(old_time))
        .expect("set old cached-output mtime");
    fs::File::open(&authored_source)
        .expect("open authored JS source")
        .set_times(fs::FileTimes::new().set_modified(newer_time))
        .expect("set newer authored-source mtime");

    let source_modified = fs::metadata(&authored_source).unwrap().modified().unwrap();
    let output_modified = fs::metadata(&build_output).unwrap().modified().unwrap();
    assert!(output_modified < source_modified);
    assert_eq!(
        fs::read(&authored_source).unwrap(),
        fs::read(&build_output).unwrap()
    );

    assert_success(
        fixture.cli(&["build"]),
        "refresh byte-identical authored JS",
    );
    assert_eq!(
        fs::read(&authored_source).unwrap(),
        fs::read(&build_output).unwrap()
    );
    assert!(
        fs::metadata(&build_output).unwrap().modified().unwrap() >= source_modified,
        "byte-identical output should be refreshed when authored source is newer"
    );
}
