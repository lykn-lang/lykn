use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const LONG_FORM: &str = "(  call   first-argument   second-argument   third-argument   fourth-argument   fifth-argument   sixth-argument   seventh-argument   eighth-argument )";

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lykn"))
        .args(args)
        .output()
        .expect("run real lykn CLI")
}

fn write_source(dir: &Path, name: &str, source: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, source).expect("write fixture");
    path
}

#[test]
fn formatter_cli_stdout_check_and_repeat_write_preserve_source() {
    let temp = tempfile::tempdir().expect("create formatter fixture");
    let path = write_source(
        temp.path(),
        "ordinary.lykn",
        "(  obj   :name   \"lykn\" )\n",
    );
    let path_arg = path.to_str().expect("fixture path is UTF-8");

    let preview = run(&["fmt", path_arg]);
    assert!(
        preview.status.success(),
        "{}",
        String::from_utf8_lossy(&preview.stderr)
    );
    assert_eq!(preview.stdout, b"(obj :name \"lykn\")\n");
    assert_eq!(fs::read(&path).unwrap(), b"(  obj   :name   \"lykn\" )\n");

    let unformatted = run(&["fmt", "--check", path_arg]);
    assert_eq!(unformatted.status.code(), Some(1));
    assert_eq!(fs::read(&path).unwrap(), b"(  obj   :name   \"lykn\" )\n");

    let combined = run(&["fmt", "--write", "--check", path_arg]);
    assert_eq!(combined.status.code(), Some(1));
    assert_eq!(fs::read(&path).unwrap(), b"(  obj   :name   \"lykn\" )\n");

    assert!(run(&["fmt", "--write", path_arg]).status.success());
    let once = fs::read(&path).unwrap();
    assert_eq!(once, b"(obj :name \"lykn\")\n");
    assert!(run(&["fmt", "--write", path_arg]).status.success());
    assert_eq!(fs::read(&path).unwrap(), once);
    assert!(run(&["fmt", "--check", path_arg]).status.success());
}

#[test]
fn formatter_cli_multi_file_and_unsupported_marker_are_safe() {
    let temp = tempfile::tempdir().expect("create formatter fixture");
    let first = write_source(temp.path(), "first.lykn", "(  first   value )\n");
    let second = write_source(temp.path(), "second.lykn", "(  second   value )\n");
    let first_arg = first.to_str().unwrap();
    let second_arg = second.to_str().unwrap();
    let multi = run(&["fmt", "--write", first_arg, second_arg]);
    assert!(
        multi.status.success(),
        "{}",
        String::from_utf8_lossy(&multi.stderr)
    );
    assert_eq!(fs::read(&first).unwrap(), b"(first value)\n");
    assert_eq!(fs::read(&second).unwrap(), b"(second value)\n");

    let block = write_source(temp.path(), "block.lykn", "# | block |#\n(bind valid 1)\n");
    let original = fs::read(&block).unwrap();
    let block_arg = block.to_str().unwrap();
    let failed = run(&["fmt", "--write", block_arg]);
    assert!(!failed.status.success());
    assert!(String::from_utf8_lossy(&failed.stderr).contains("#; or #|"));
    assert_eq!(fs::read(&block).unwrap(), original);

    let datum = write_source(temp.path(), "datum.lykn", "#; (ignored) value\n");
    let original = fs::read(&datum).unwrap();
    let failed = run(&["fmt", "--write", datum.to_str().unwrap()]);
    assert!(!failed.status.success());
    assert_eq!(fs::read(&datum).unwrap(), original);
}

#[test]
fn formatter_cli_accepts_markers_inside_strings_and_comments_and_rejects_bad_source() {
    let temp = tempfile::tempdir().expect("create formatter fixture");
    let valid = write_source(
        temp.path(),
        "false-positives.lykn",
        "(  value \"#; and #| text\" )\n; #; and #| are comment text\n",
    );
    let preview = run(&["fmt", valid.to_str().unwrap()]);
    assert!(
        preview.status.success(),
        "{}",
        String::from_utf8_lossy(&preview.stderr)
    );
    assert_eq!(
        preview.stdout,
        b"(value \"#; and #| text\")\n; #; and #| are comment text\n"
    );

    let long = write_source(temp.path(), "long.lykn", &format!("{LONG_FORM}\n"));
    let preview = run(&["fmt", long.to_str().unwrap()]);
    assert!(preview.status.success());
    let rendered = String::from_utf8(preview.stdout).unwrap();
    assert!(
        rendered.matches('\n').count() > 1,
        "long list should reflow: {rendered}"
    );
    assert!(rendered.contains("eighth-argument"));

    let malformed = write_source(temp.path(), "malformed.lykn", "( incomplete\n");
    let original = fs::read(&malformed).unwrap();
    let failed = run(&["fmt", "--write", malformed.to_str().unwrap()]);
    assert!(!failed.status.success());
    assert_eq!(fs::read(&malformed).unwrap(), original);
}

#[test]
fn formatter_cli_does_not_mix_newline_styles_when_reflowing() {
    let temp = tempfile::tempdir().expect("create formatter fixture");
    let source = format!("{LONG_FORM}\r\n(  short   value )\r\n");
    let path = write_source(temp.path(), "crlf.lykn", &source);
    let path_arg = path.to_str().unwrap();

    let preview = run(&["fmt", path_arg]);
    assert!(preview.status.success());
    let expected = format!("{LONG_FORM}\r\n(short value)\r\n");
    assert_eq!(preview.stdout, expected.as_bytes());
    assert!(
        preview
            .stdout
            .windows(2)
            .filter(|pair| pair[1] == b'\n')
            .all(|pair| pair[0] == b'\r')
    );

    let write = run(&["fmt", "--write", path_arg]);
    assert!(write.status.success());
    assert_eq!(fs::read(&path).unwrap(), expected.as_bytes());
    assert!(run(&["fmt", "--write", path_arg]).status.success());
    assert_eq!(fs::read(&path).unwrap(), expected.as_bytes());
    assert!(run(&["fmt", "--check", path_arg]).status.success());
}

#[test]
fn formatter_cli_retains_existing_mixed_line_terminators() {
    let temp = tempfile::tempdir().expect("create formatter fixture");
    let source = format!("{LONG_FORM}\r\n(  first   value )\n(  second   value )\n");
    let path = write_source(temp.path(), "mixed-eol.lykn", &source);
    let path_arg = path.to_str().unwrap();

    let preview = run(&["fmt", path_arg]);
    assert!(preview.status.success());
    let expected = format!("{LONG_FORM}\r\n(first value)\n(second value)\n");
    assert_eq!(preview.stdout, expected.as_bytes());
    assert_eq!(
        preview
            .stdout
            .windows(2)
            .filter(|pair| pair == &&b"\r\n"[..])
            .count(),
        1
    );
    assert_eq!(
        preview.stdout.iter().filter(|byte| **byte == b'\n').count(),
        3
    );
    assert!(run(&["fmt", "--write", path_arg]).status.success());
    assert_eq!(fs::read(&path).unwrap(), expected.as_bytes());
    assert!(run(&["fmt", "--check", path_arg]).status.success());
}
