use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use tempfile::TempDir;

struct Fixture {
    temp: Option<TempDir>,
    #[cfg(target_os = "linux")]
    root: PathBuf,
    work: PathBuf,
    lykn: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().expect("create cold formatter fixture");
        let root = temp.path().canonicalize().expect("canonical fixture root");
        assert!(
            !root.starts_with(Path::new(env!("CARGO_MANIFEST_DIR"))),
            "copied-binary fixture must be outside the checkout"
        );
        assert!(
            !root
                .ancestors()
                .any(|ancestor| ancestor.join("project.json").is_file()),
            "copied-binary fixture must not inherit a project"
        );
        let work = root.join("empty caller cwd");
        fs::create_dir(&work).expect("create empty caller cwd");
        let bin = root.join("copied bin");
        fs::create_dir(&bin).expect("create copied binary directory");
        let lykn = bin.join("lykn");
        #[cfg(unix)]
        {
            // Avoid an inherited writable executable descriptor causing ETXTBSY.
            let copy = Command::new("cp")
                .arg(env!("CARGO_BIN_EXE_lykn"))
                .arg(&lykn)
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
        fs::copy(env!("CARGO_BIN_EXE_lykn"), &lykn).expect("copy built Lykn executable");
        Self {
            temp: Some(temp),
            #[cfg(target_os = "linux")]
            root,
            work,
            lykn,
        }
    }

    fn run(&self, cwd: &Path, args: &[&str]) -> Output {
        Command::new(&self.lykn)
            .args(args)
            .current_dir(cwd)
            .env("PATH", "")
            .env("NO_COLOR", "1")
            .env_remove("FORCE_COLOR")
            .env_remove("LYKN_PLUGIN_CONTEXT")
            .stdin(Stdio::null())
            .output()
            .expect("run copied Lykn CLI")
    }

    #[cfg(unix)]
    fn run_os(&self, cwd: &Path, args: &[OsString]) -> Output {
        Command::new(&self.lykn)
            .args(args)
            .current_dir(cwd)
            .env("PATH", "")
            .env("NO_COLOR", "1")
            .env_remove("FORCE_COLOR")
            .env_remove("LYKN_PLUGIN_CONTEXT")
            .stdin(Stdio::null())
            .output()
            .expect("run copied Lykn CLI with native path arguments")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if std::thread::panicking()
            && let Some(temp) = self.temp.take()
        {
            let path = temp.keep();
            eprintln!(
                "preserved native fmt fixture after failure: {}",
                path.display()
            );
        }
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("formatter output is UTF-8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("formatter diagnostics are UTF-8")
}

#[test]
fn copied_cli_previews_multiple_caller_relative_files_without_deno() {
    let fixture = Fixture::new();
    let nested = fixture.work.join("nested");
    fs::create_dir(&nested).unwrap();
    fs::write(nested.join("雪 file.lykn"), "(define greeting   \"雪\")").unwrap();
    fs::write(
        fixture.work.join("second.lykn"),
        "(define x 1)\n(define y 2)",
    )
    .unwrap();

    let output = fixture.run(
        &fixture.work,
        &["fmt", "nested/雪 file.lykn", "second.lykn"],
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout(&output),
        "(define greeting \"雪\")(define x 1)\n(define y 2)"
    );
    assert_eq!(stderr(&output), "");
    assert_eq!(
        fs::read_to_string(nested.join("雪 file.lykn")).unwrap(),
        "(define greeting   \"雪\")"
    );
}

#[test]
fn write_check_and_both_flags_preserve_bytes_streams_and_precedence() {
    let fixture = Fixture::new();
    let nested = fixture.work.join("nested");
    fs::create_dir(&nested).unwrap();
    let spaced = nested.join("space file.lykn");
    fs::write(&spaced, "(define value    9)").unwrap();

    let write = fixture.run(&fixture.work, &["fmt", "-w", "nested/space file.lykn"]);
    assert_eq!(write.status.code(), Some(0));
    assert_eq!(stdout(&write), "");
    assert_eq!(stderr(&write), "nested/space file.lykn: formatted\n");
    assert_eq!(fs::read_to_string(&spaced).unwrap(), "(define value 9)");

    let check_formatted = fixture.run(&fixture.work, &["fmt", "-c", "nested/space file.lykn"]);
    assert_eq!(check_formatted.status.code(), Some(0));
    assert_eq!(stdout(&check_formatted), "");
    assert_eq!(stderr(&check_formatted), "");

    let unformatted = fixture.work.join("both.lykn");
    let original = "(define both    3)";
    fs::write(&unformatted, original).unwrap();
    let both = fixture.run(&fixture.work, &["fmt", "-w", "-c", "both.lykn"]);
    assert_eq!(both.status.code(), Some(1));
    assert_eq!(stdout(&both), "");
    assert_eq!(
        stderr(&both),
        "both.lykn: not formatted\n1 file(s) not formatted\n"
    );
    assert_eq!(fs::read_to_string(&unformatted).unwrap(), original);
}

#[test]
fn failures_keep_usage_read_parse_and_first_error_behavior() {
    let fixture = Fixture::new();

    let no_files = fixture.run(&fixture.work, &["fmt"]);
    assert_eq!(no_files.status.code(), Some(1));
    assert_eq!(stdout(&no_files), "");
    assert_eq!(stderr(&no_files), "Usage: lykn fmt <file.lykn>\n");

    let missing = fixture.run(&fixture.work, &["fmt", "missing.lykn"]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(stderr(&missing).starts_with("error reading missing.lykn:"));

    fs::write(fixture.work.join("malformed.lykn"), "(define").unwrap();
    let malformed = fixture.run(&fixture.work, &["fmt", "malformed.lykn"]);
    assert_eq!(malformed.status.code(), Some(1));
    assert!(stderr(&malformed).starts_with("malformed.lykn: "));

    let invalid_flag = fixture.run(&fixture.work, &["fmt", "--not-a-real-option"]);
    assert_eq!(invalid_flag.status.code(), Some(2));
    assert!(stderr(&invalid_flag).contains("Usage: lykn fmt"));

    let fmt_help = fixture.run(&fixture.work, &["fmt", "--help"]);
    let named_fmt_help = fixture.run(&fixture.work, &["help", "fmt"]);
    assert_eq!(fmt_help.status.code(), Some(0));
    assert_eq!(named_fmt_help.status.code(), Some(0));
    assert_eq!(stdout(&fmt_help), stdout(&named_fmt_help));
    assert!(stdout(&fmt_help).contains("-w, --write"));
    assert!(stdout(&fmt_help).contains("-c, --check"));
    assert!(stdout(&fmt_help).contains("--line-width <N>"));

    fs::write(fixture.work.join("first.lykn"), "(first   file)").unwrap();
    fs::write(fixture.work.join("third.lykn"), "(third file)").unwrap();
    let first_error = fixture.run(
        &fixture.work,
        &["fmt", "first.lykn", "missing-between.lykn", "third.lykn"],
    );
    assert_eq!(first_error.status.code(), Some(1));
    assert_eq!(stdout(&first_error), "(first file)");
    assert!(stderr(&first_error).starts_with("error reading missing-between.lykn:"));
}

#[cfg(target_os = "linux")]
#[test]
fn non_utf8_caller_and_operand_work_for_fmt_and_root_help() {
    use std::os::unix::ffi::OsStringExt;

    let fixture = Fixture::new();
    let caller = fixture
        .root
        .join(OsString::from_vec(b"non-utf8-cwd-\xfe".to_vec()));
    fs::create_dir(&caller).unwrap();
    let operand = OsString::from_vec(b"non-utf8-operand-\xff.lykn".to_vec());
    let operand_path = PathBuf::from(operand.clone());
    fs::write(caller.join(&operand_path), "(define  path  4)").unwrap();

    let help = fixture.run(&caller, &["--help"]);
    assert_eq!(help.status.code(), Some(0));
    assert!(stdout(&help).contains("fmt"));
    assert_eq!(stderr(&help), "");

    let fmt = fixture.run_os(&caller, &[OsString::from("fmt"), operand]);
    assert_eq!(fmt.status.code(), Some(0));
    assert_eq!(stdout(&fmt), "(define path 4)");
    assert_eq!(stderr(&fmt), "");
}

#[cfg(unix)]
#[test]
fn non_utf8_operand_reaches_native_file_io_before_external_context_encoding() {
    use std::os::unix::ffi::OsStringExt;

    let fixture = Fixture::new();
    let operand = OsString::from_vec(b"missing-operand-\xff.lykn".to_vec());
    let output = fixture.run_os(&fixture.work, &[OsString::from("fmt"), operand]);

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).starts_with("error reading missing-operand-"));
    assert!(!stderr(&output).contains("cannot be represented as absolute UTF-8"));
    assert!(!stderr(&output).contains("Usage: lykn fmt"));
}
