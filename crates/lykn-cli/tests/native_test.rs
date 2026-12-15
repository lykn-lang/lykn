//! Real native Test registration and staging behavior.

use std::fs;
use std::process::{Command, Output, Stdio};

fn lykn_bin() -> String {
    env!("CARGO_BIN_EXE_lykn").to_string()
}

fn project_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("project root")
}

fn run(args: &[&str], cwd: &std::path::Path) -> Output {
    Command::new(lykn_bin())
        .args(args)
        .env("LYKN_BIN", lykn_bin())
        .stdin(Stdio::null())
        .env("NO_COLOR", "1")
        .env_remove("FORCE_COLOR")
        .current_dir(cwd)
        .output()
        .expect("run registered lykn test command")
}

fn source() -> &'static str {
    "(import-macros \"testing\" (test is-equal))\n(test \"native staging\" (is-equal (+ 1 1) 2))\n"
}

#[test]
fn compile_only_stages_inside_external_and_parent_paths_without_flattening() {
    let root = project_root();
    let fixture_root = tempfile::tempdir().unwrap();
    let out = fixture_root.path().join("out");
    let nested_a = fixture_root.path().join("outside/a/shared_test.lykn");
    let nested_b = fixture_root.path().join("outside/b/shared_test.lykn");
    fs::create_dir_all(nested_a.parent().unwrap()).unwrap();
    fs::create_dir_all(nested_b.parent().unwrap()).unwrap();
    fs::write(&nested_a, source()).unwrap();
    fs::write(&nested_b, source()).unwrap();
    let inside = root.join("target/arc08-native-stage/inside_test.lykn");
    fs::create_dir_all(inside.parent().unwrap()).unwrap();
    fs::write(&inside, source()).unwrap();
    let parent_dir = tempfile::tempdir_in(root.parent().unwrap()).unwrap();
    let parent_source = parent_dir.path().join("parent_test.lykn");
    fs::write(&parent_source, source()).unwrap();
    let parent_operand = format!(
        "../{}/parent_test.lykn",
        parent_dir.path().file_name().unwrap().to_string_lossy()
    );

    let output = run(
        &[
            "test",
            "--compile-only",
            "--out-dir",
            out.to_str().unwrap(),
            inside.to_str().unwrap(),
            nested_a.to_str().unwrap(),
            nested_b.to_str().unwrap(),
            &parent_operand,
        ],
        &root,
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        out.join("target/arc08-native-stage/inside_test.js")
            .is_file()
    );
    assert!(
        out.join("__external__/root")
            .join(nested_a.strip_prefix("/").unwrap().with_extension("js"))
            .is_file()
    );
    assert!(
        out.join("__external__/root")
            .join(nested_b.strip_prefix("/").unwrap().with_extension("js"))
            .is_file()
    );
    assert!(
        out.join("__external__/root")
            .join(
                parent_source
                    .strip_prefix("/")
                    .unwrap()
                    .with_extension("js")
            )
            .is_file()
    );
    assert!(!inside.with_extension("js").exists());
    assert!(!nested_a.with_extension("js").exists());
    assert_ne!(
        out.join("__external__/root")
            .join(nested_a.strip_prefix("/").unwrap().with_extension("js")),
        out.join("__external__/root")
            .join(nested_b.strip_prefix("/").unwrap().with_extension("js")),
    );
    let consumer = tempfile::tempdir().unwrap();
    let built = root.join("target/lykn/build");
    let project = serde_json::json!({
        "imports": {
            "lang/": format!("{}/", built.join("lang").display()),
            "testing/": format!("{}/", built.join("testing").display()),
            "testing": built.join("testing/mod.js").to_string_lossy(),
        }
    });
    fs::write(
        consumer.path().join("project.json"),
        serde_json::to_vec(&project).unwrap(),
    )
    .unwrap();
    let nested_source = consumer.path().join("test/nested/default_test.lykn");
    fs::create_dir_all(nested_source.parent().unwrap()).unwrap();
    fs::write(&nested_source, "(bind default-value 1)\n").unwrap();
    let default_output = run(
        &["test", "--compile-only", "test/nested/default_test.lykn"],
        consumer.path(),
    );
    assert!(
        default_output.status.success(),
        "{}",
        String::from_utf8_lossy(&default_output.stderr)
    );
    assert!(
        consumer
            .path()
            .join("target/lykn/test/test/nested/default_test.js")
            .is_file()
    );
    assert!(!nested_source.with_extension("js").exists());
    let _ = fs::remove_dir_all(root.join("target/arc08-native-stage"));
}

#[test]
fn distinct_same_stem_sources_fail_before_output_wipe() {
    let root = project_root();
    let fixture_root = tempfile::tempdir().unwrap();
    let source_dir = root.join("target/arc08-native-collision");
    fs::create_dir_all(&source_dir).unwrap();
    let lykn = source_dir.join("same_test.lykn");
    let lyk = source_dir.join("same_test.lyk");
    fs::write(&lykn, source()).unwrap();
    fs::write(&lyk, "(const x 1)\n").unwrap();
    let out = fixture_root.path().join("out");
    fs::create_dir_all(&out).unwrap();
    fs::write(out.join("sentinel"), "keep").unwrap();

    let result = run(
        &[
            "test",
            "--compile-only",
            "--out-dir",
            out.to_str().unwrap(),
            lykn.to_str().unwrap(),
            lyk.to_str().unwrap(),
        ],
        &root,
    );
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("map to the same output"), "{stderr}");
    assert_eq!(fs::read_to_string(out.join("sentinel")).unwrap(), "keep");
    let _ = fs::remove_dir_all(source_dir);
}

#[test]
fn empty_compile_only_returns_and_document_modes_run_markdown_and_html() {
    let root = project_root();
    let empty = tempfile::tempdir().unwrap();
    let no_files = run(&["test", "--compile-only"], empty.path());
    assert_eq!(no_files.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&no_files.stderr).contains("No .lykn test files found to compile.")
    );

    let docs = tempfile::tempdir().unwrap();
    let markdown = docs.path().join("sample.md");
    let html = docs.path().join("sample.html");
    fs::write(
        &markdown,
        "```lisp\n(bind md-value 1)\n```\n```lykn\n(bind default-value 2)\n```\n",
    )
    .unwrap();
    fs::write(
        &html,
        "<script type=\"text/lykn\">(bind html-value 3)</script>",
    )
    .unwrap();
    let output = run(
        &[
            "test",
            "--docs",
            markdown.to_str().unwrap(),
            "--docs",
            html.to_str().unwrap(),
            "--fence",
            "lisp",
            "--fence",
            "lykn",
        ],
        &root,
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert!(stderr.contains("Generated 2 test file(s)"), "{stderr}");
}

#[test]
fn trailing_deno_deny_remains_effective_after_existing_all_grant() {
    let root = project_root();
    let fixture_root = tempfile::tempdir().unwrap();
    let fixture = fixture_root.path().join("permission_test.lykn");
    fs::write(&fixture, "(import-macros \"testing\" (test is-equal))\n(test \"denied read\" (is-equal (await (Deno:readTextFile \"/etc/hosts\")) \"\"))\n").unwrap();
    let out = fixture_root.path().join("out");
    let output = run(
        &[
            "test",
            "--out-dir",
            out.to_str().unwrap(),
            fixture.to_str().unwrap(),
            "--",
            "--deny-read=/etc/hosts",
        ],
        &root,
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let combined = format!("{stdout}\n{stderr}");
    assert!(
        !output.status.success(),
        "a denied Deno read must fail; output:\n{combined}"
    );
    assert!(
        combined.contains("denied") || combined.contains("read access"),
        "{combined}"
    );
}

#[cfg(unix)]
#[test]
fn directory_run_keeps_symlink_alias_name_and_executes_selected_test() {
    use std::os::unix::fs::symlink;

    let root = project_root();
    let target = tempfile::tempdir().unwrap();
    let source_dir = target.path().join("actual");
    fs::create_dir_all(&source_dir).unwrap();
    let ordinary = source_dir.join("ordinary.lykn");
    fs::write(
        &ordinary,
        "(import-macros \"testing\" (test is-equal))\n(test \"alias name preserved\" (is-equal (+ 1 1) 2))\n",
    )
    .unwrap();
    let alias_root = root.join("target/arc08-symlink-alias");
    let _ = fs::remove_dir_all(&alias_root);
    fs::create_dir_all(&alias_root).unwrap();
    let alias = alias_root.join("alias_test.lykn");
    symlink(&ordinary, &alias).unwrap();
    let out = target.path().join("out");

    let result = run(
        &[
            "test",
            "target/arc08-symlink-alias",
            "--out-dir",
            out.to_str().unwrap(),
        ],
        &root,
    );
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(result.status.success(), "{stderr}");
    assert!(
        out.join("target/arc08-symlink-alias/alias_test.js")
            .is_file()
    );
    assert!(!ordinary.with_extension("js").exists());
    let output_text = format!("{}\n{}", String::from_utf8_lossy(&result.stdout), stderr);
    assert!(
        output_text.contains("alias name preserved"),
        "{output_text}"
    );
    assert!(output_text.contains("1 passed"), "{output_text}");
    let _ = fs::remove_dir_all(alias_root);
}
