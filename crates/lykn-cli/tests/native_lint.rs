use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn run(cwd: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lykn"))
        .args(args)
        .current_dir(cwd)
        .env("NO_COLOR", "1")
        .env_remove("FORCE_COLOR")
        .env_remove("LYKN_PLUGIN_CONTEXT")
        .stdin(Stdio::null())
        .output()
        .expect("run Lykn CLI")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is UTF-8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is UTF-8")
}

#[test]
fn literal_clean_and_seeded_text_contracts_are_unchanged() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(temp.path().join("clean.lykn"), "").unwrap();

    let clean = run(temp.path(), &["lint", "clean.lykn"]);
    assert_eq!(clean.status.code(), Some(0));
    assert_eq!(stdout(&clean), "");
    assert_eq!(stderr(&clean), "✓ no lint findings (1 file(s))\n");

    fs::write(
        temp.path().join("sample.lykn"),
        "(bind fs (require \"fs\"))\n",
    )
    .unwrap();
    let finding = run(temp.path(), &["lint", "sample.lykn"]);
    assert_eq!(finding.status.code(), Some(1));
    assert_eq!(
        stdout(&finding),
        "sample.lykn:1:11: error [no-require]: `require` compiles to a CommonJS call that fails in the ESM output\n  suggestion: use `(import \"module\" (names))` for ES-module imports\n"
    );
    assert_eq!(
        stderr(&finding),
        "\n1 finding(s): 1 error(s), 0 warning(s)\n"
    );
}

#[test]
fn literal_json_contract_and_text_alias_are_unchanged() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(temp.path().join("clean.lykn"), "").unwrap();
    let clean = run(temp.path(), &["lint", "--format=json", "clean.lykn"]);
    assert_eq!(clean.status.code(), Some(0));
    assert_eq!(stdout(&clean), "[]\n");
    assert_eq!(stderr(&clean), "");

    fs::write(
        temp.path().join("sample.lykn"),
        "(bind fs (require \"fs\"))\n",
    )
    .unwrap();
    let json = run(temp.path(), &["lint", "--format=json", "sample.lykn"]);
    assert_eq!(json.status.code(), Some(1));
    assert_eq!(stderr(&json), "");
    let expected = serde_json::json!([{
        "rule": "no-require",
        "severity": "error",
        "message": "`require` compiles to a CommonJS call that fails in the ESM output",
        "file": "sample.lykn",
        "span": {
            "start": { "line": 1, "column": 11 },
            "end": { "line": 1, "column": 18 }
        },
        "suggestion": "use `(import \"module\" (names))` for ES-module imports"
    }]);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&stdout(&json)).unwrap(),
        expected
    );

    let explicit_text = run(temp.path(), &["lint", "--format=text", "clean.lykn"]);
    assert_eq!(explicit_text.status.code(), Some(0));
    assert_eq!(stderr(&explicit_text), "✓ no lint findings (1 file(s))\n");
}

#[test]
fn validation_order_extension_parse_and_kernel_exemption_are_preserved() {
    let temp = tempfile::tempdir().unwrap();
    let no_paths = run(temp.path(), &["lint", "--format=not-a-format"]);
    assert_eq!(no_paths.status.code(), Some(2));
    assert_eq!(stdout(&no_paths), "");
    assert_eq!(
        stderr(&no_paths),
        "usage: lykn lint <paths…>  (files or directories; --format=json)\n"
    );

    let invalid_format = run(
        temp.path(),
        &["lint", "--format=not-a-format", "missing.lykn"],
    );
    assert_eq!(invalid_format.status.code(), Some(2));
    assert_eq!(
        stderr(&invalid_format),
        "error: unknown --format 'not-a-format' (expected 'text' or 'json')\n"
    );

    fs::write(temp.path().join("wrong.txt"), "content").unwrap();
    let wrong_extension = run(temp.path(), &["lint", "wrong.txt"]);
    assert_eq!(wrong_extension.status.code(), Some(2));
    assert_eq!(
        stderr(&wrong_extension),
        "error: not a .lykn file: wrong.txt\n"
    );

    let missing = run(temp.path(), &["lint", "missing.lykn"]);
    assert_eq!(missing.status.code(), Some(2));
    assert_eq!(
        stderr(&missing),
        "error: path does not exist: missing.lykn\n"
    );

    fs::write(temp.path().join("malformed.lykn"), "(bind").unwrap();
    let malformed = run(temp.path(), &["lint", "malformed.lykn"]);
    assert_eq!(malformed.status.code(), Some(2));
    assert!(stderr(&malformed).starts_with("malformed.lykn: cannot lint (parse error):"));

    fs::write(temp.path().join("kernel.lyk"), "arbitrary kernel contents").unwrap();
    let kernel = run(temp.path(), &["lint", "kernel.lyk"]);
    assert_eq!(kernel.status.code(), Some(0));
    assert_eq!(stdout(&kernel), "");
    assert_eq!(stderr(&kernel), "✓ no lint findings (0 file(s))\n");
}

#[test]
fn typed_help_invalid_flag_and_project_collision_are_protected() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(temp.path().join("clean.lykn"), "").unwrap();
    fs::write(
        temp.path().join("project.json"),
        r#"{"imports":{},"lykn":{"plugins":{"version":1,"commands":[{"name":"lint","summary":"collision","provider":{"kind":"executable","program":"/bin/false","args":[]}}]}}}"#,
    )
    .unwrap();

    let typed_help = run(temp.path(), &["lint", "--help"]);
    let named_help = run(temp.path(), &["help", "lint"]);
    assert_eq!(typed_help.status.code(), Some(0));
    assert_eq!(named_help.status.code(), Some(0));
    assert_eq!(stdout(&typed_help), stdout(&named_help));
    assert!(stdout(&typed_help).contains("Lint lykn source (.lykn) for idiom/style issues"));

    let invalid_flag = run(temp.path(), &["lint", "--not-a-real-option"]);
    assert_eq!(invalid_flag.status.code(), Some(2));
    assert!(stderr(&invalid_flag).contains("Usage: lykn lint"));

    let lint = run(temp.path(), &["lint", "clean.lykn"]);
    assert_eq!(lint.status.code(), Some(0));
    assert_eq!(stderr(&lint), "✓ no lint findings (1 file(s))\n");
}

#[test]
fn unreadable_file_returns_the_original_read_error() {
    let temp = tempfile::tempdir().unwrap();
    let unreadable = temp.path().join("unreadable.lykn");
    fs::write(&unreadable, [0xff]).unwrap();

    let output = run(temp.path(), &["lint", "unreadable.lykn"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).starts_with("error reading unreadable.lykn:"));
}

#[test]
fn recursive_operands_keep_display_spelling_duplicates_and_empty_success() {
    let temp = tempfile::tempdir().unwrap();
    let nested = temp.path().join("src").join("nested");
    fs::create_dir_all(&nested).unwrap();
    fs::write(nested.join("z.lykn"), "(bind fs (require \"fs\"))\n").unwrap();
    fs::write(
        temp.path().join("src").join("a.lykn"),
        "(bind fs (require \"fs\"))\n",
    )
    .unwrap();

    let recursive = run(temp.path(), &["lint", "./src"]);
    assert_eq!(recursive.status.code(), Some(1));
    assert!(stderr(&recursive).contains("2 finding(s): 2 error(s), 0 warning(s)"));

    let recursive_json = run(temp.path(), &["lint", "--format=json", "./src"]);
    assert_eq!(recursive_json.status.code(), Some(1));
    let listed = serde_json::from_str::<serde_json::Value>(&stdout(&recursive_json)).unwrap();
    assert_eq!(
        listed
            .as_array()
            .unwrap()
            .iter()
            .map(|finding| finding["file"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["./src/a.lykn", "./src/nested/z.lykn"]
    );

    let duplicate = run(temp.path(), &["lint", "./src/a.lykn", "src/a.lykn"]);
    assert_eq!(duplicate.status.code(), Some(1));
    assert!(stderr(&duplicate).contains("2 finding(s): 2 error(s), 0 warning(s)"));

    let empty = temp.path().join("empty");
    fs::create_dir(&empty).unwrap();
    let empty_dir = run(temp.path(), &["lint", "empty"]);
    assert_eq!(empty_dir.status.code(), Some(0));
    assert_eq!(stderr(&empty_dir), "✓ no lint findings (0 file(s))\n");
}

#[test]
fn copied_binary_lints_relative_unicode_paths_without_project_or_path_tools() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    assert!(!root.starts_with(Path::new(env!("CARGO_MANIFEST_DIR"))));
    assert!(
        !root
            .ancestors()
            .any(|path| path.join("project.json").is_file())
    );
    let work = root.join("空 folder");
    fs::create_dir(&work).unwrap();
    fs::write(work.join("雪 file.lykn"), "").unwrap();
    let bin = root.join("copied bin");
    fs::create_dir(&bin).unwrap();
    let copied = bin.join("lykn");
    #[cfg(unix)]
    {
        let copy = Command::new("cp")
            .arg(env!("CARGO_BIN_EXE_lykn"))
            .arg(&copied)
            .stdin(Stdio::null())
            .output()
            .expect("copy built Lykn executable in a separate process");
        assert!(
            copy.status.success(),
            "cp status={:?}\nstdout={}\nstderr={}",
            copy.status.code(),
            String::from_utf8_lossy(&copy.stdout),
            String::from_utf8_lossy(&copy.stderr)
        );
    }
    #[cfg(not(unix))]
    fs::copy(env!("CARGO_BIN_EXE_lykn"), &copied).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&copied, fs::Permissions::from_mode(0o755)).unwrap();
    }

    for args in [vec!["lint", "雪 file.lykn"], vec!["lint", "."]] {
        let output = Command::new(&copied)
            .args(args)
            .current_dir(&work)
            .env("PATH", "")
            .env("NO_COLOR", "1")
            .env_remove("FORCE_COLOR")
            .env_remove("LYKN_PLUGIN_CONTEXT")
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(stdout(&output), "");
        assert_eq!(stderr(&output), "✓ no lint findings (1 file(s))\n");
    }
}
