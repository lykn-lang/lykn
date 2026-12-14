use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use tempfile::TempDir;

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/plugins");

struct Harness {
    temp: Option<TempDir>,
    base: PathBuf,
    provider: PathBuf,
    consumer: PathBuf,
    probe: PathBuf,
    sentinel: PathBuf,
    exit_17: PathBuf,
}

impl Harness {
    fn new() -> Self {
        let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/lykn/plugin-tests");
        fs::create_dir_all(&target).unwrap();
        let temp = tempfile::Builder::new()
            .prefix("executable ")
            .tempdir_in(target)
            .unwrap();
        let base = temp.path().canonicalize().unwrap();
        let provider = base.join("provider/target");
        fs::create_dir_all(&provider).unwrap();
        let consumer = base.join("consumer");
        fs::create_dir_all(consumer.join("packages/app/broken")).unwrap();
        fs::create_dir_all(consumer.join("packages/app")).unwrap();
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
        fs::write(
            consumer.join("packages/app/main.lykn"),
            "(this is invalid Lykn",
        )
        .unwrap();
        let harness = Self {
            probe: provider.join("executable-probe.js"),
            sentinel: provider.join("catalogue-sentinel.js"),
            exit_17: provider.join("exit-17.js"),
            temp: Some(temp),
            base,
            provider,
            consumer,
        };
        harness.compile_fixture("executable-probe.lykn", &harness.probe);
        harness.compile_fixture("catalogue-sentinel.lykn", &harness.sentinel);
        harness.compile_fixture("exit-17.lykn", &harness.exit_17);
        harness
    }

    fn compile_fixture(&self, source: &str, output: &Path) {
        let source = Path::new(FIXTURES).join(source);
        let result = Command::new(env!("CARGO_BIN_EXE_lykn"))
            .args(["compile"])
            .arg(source)
            .arg("--output")
            .arg(output)
            .current_dir(&self.provider)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_success(&result);
        assert!(
            output.is_file(),
            "compiled fixture missing: {}",
            output.display()
        );
    }

    fn registration(name: &str, summary: &str, program: &Path, args: &[String]) -> Value {
        json!({
            "name": name,
            "summary": summary,
            "provider": {
                "kind": "executable",
                "program": program,
                "args": args,
            }
        })
    }

    fn set_plugins(&self, entries: Vec<Value>) {
        let config = json!({
            "workspace": ["./packages/app"],
            "imports": {},
            "lykn": {"plugins": {"version": 1, "commands": entries}}
        });
        fs::write(
            self.consumer.join("project.json"),
            format!("{}\n", serde_json::to_string_pretty(&config).unwrap()),
        )
        .unwrap();
    }

    fn run(&self, cwd: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .args(args)
            .current_dir(cwd)
            .env("NO_COLOR", "1")
            .env_remove("FORCE_COLOR")
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    fn consumer_cwd(&self) -> PathBuf {
        self.consumer.join("packages/app/broken")
    }

    fn probe_registration(&self) -> Value {
        let prefix = vec![
            "run".to_owned(),
            "--no-prompt".to_owned(),
            "--allow-env=LYKN_PLUGIN_CONTEXT,LYKN".to_owned(),
            self.probe.display().to_string(),
        ];
        Self::registration(
            "test-plugin",
            "Run the executable probe",
            &PathBuf::from(env!("CARGO_BIN_EXE_lykn")),
            &prefix,
        )
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        if std::thread::panicking()
            && let Some(temp) = self.temp.take()
        {
            let path = temp.keep();
            eprintln!(
                "preserved plugin test evidence after failure: {}",
                path.display()
            );
        }
    }
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "status={:?}\nstdout={}\nstderr={}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn real_child_receives_exact_tail_context_cwd_io_and_exit_status() {
    let h = Harness::new();
    h.set_plugins(vec![h.probe_registration()]);
    let tail = [
        "test-command",
        "two words",
        "雪",
        "--help",
        "--allow-all",
        "--",
        "$(touch nope)",
    ];
    let output = h.run(
        &h.consumer_cwd(),
        &[
            "test-plugin",
            tail[0],
            tail[1],
            tail[2],
            tail[3],
            tail[4],
            tail[5],
            tail[6],
        ],
    );
    assert_success(&output);
    let out = stdout(&output);
    let err = stderr(&output);
    assert!(out.contains("PLUGIN_CHILD"), "{out}");
    assert_eq!(err, "PLUGIN_DIAG\n");
    let args_line = out
        .lines()
        .find(|line| line.starts_with('['))
        .expect("Deno args line");
    let args: Vec<String> = serde_json::from_str(args_line).unwrap();
    assert_eq!(args, tail);
    let context: Value =
        serde_json::from_str(out.lines().find(|line| line.starts_with('{')).unwrap()).unwrap();
    assert_eq!(
        context,
        json!({
            "version": 1,
            "command": "test-plugin",
            "projectRoot": h.consumer,
            "invocationCwd": h.consumer_cwd(),
            "lyknExecutable": env!("CARGO_BIN_EXE_lykn"),
        })
    );
    assert_eq!(
        out.lines().nth(2),
        Some(h.consumer.to_str().expect("consumer root is UTF-8"))
    );
    assert_eq!(out.lines().last(), Some(env!("CARGO_BIN_EXE_lykn")));
    assert!(
        !h.consumer.join("nope").exists(),
        "shell metacharacter was interpreted"
    );

    let exit = Harness::registration(
        "exit-control",
        "Return status 17",
        &PathBuf::from(env!("CARGO_BIN_EXE_lykn")),
        &[
            "run".into(),
            "--no-prompt".into(),
            "--allow-env=LYKN_PLUGIN_CONTEXT,LYKN".into(),
            h.exit_17.display().to_string(),
        ],
    );
    h.set_plugins(vec![exit]);
    assert_eq!(
        h.run(&h.consumer, &["exit-control"]).status.code(),
        Some(17)
    );
}

#[test]
fn catalogue_is_static_sorted_and_diagnostics_are_isolated() {
    let h = Harness::new();
    let marker = h.base.join("catalogue-marker");
    let sentinel = Harness::registration(
        "sentinel",
        "Writes only when invoked",
        &PathBuf::from(env!("CARGO_BIN_EXE_lykn")),
        &[
            "run".into(),
            "--no-prompt".into(),
            format!("--allow-write={}", marker.display()),
            "--allow-env=LYKN_PLUGIN_CONTEXT,LYKN".into(),
            h.sentinel.display().to_string(),
            marker.display().to_string(),
        ],
    );
    let probe = h.probe_registration();
    let aardvark = Harness::registration(
        "aardvark-tool",
        "Alphabetically first project command",
        &PathBuf::from(env!("CARGO_BIN_EXE_lykn")),
        &[],
    );
    let zebra = Harness::registration(
        "zebra-tool",
        "Alphabetically last project command",
        &PathBuf::from(env!("CARGO_BIN_EXE_lykn")),
        &[],
    );
    let invalid = json!({"name":"broken-entry","summary":false,"provider":{}});
    h.set_plugins(vec![sentinel.clone(), probe, aardvark, zebra, invalid]);

    let core_build = h.run(&h.consumer, &["build"]);
    assert_eq!(core_build.status.code(), Some(1));
    let build_error = stderr(&core_build);
    assert!(
        build_error.contains("packages/app/main.lykn"),
        "{build_error}"
    );
    assert!(build_error.contains("error"), "{build_error}");

    // Positive control: the compiled sentinel can create the marker when run.
    assert_success(&h.run(&h.consumer, &["sentinel"]));
    assert_eq!(fs::read_to_string(&marker).unwrap(), "executed");
    fs::remove_file(&marker).unwrap();

    let help = h.run(&h.consumer, &["--help"]);
    assert_success(&help);
    let help_text = stdout(&help);
    let short_help = h.run(&h.consumer, &["-h"]);
    let command_help = h.run(&h.consumer, &["help"]);
    assert_success(&short_help);
    assert_success(&command_help);
    assert_eq!(stdout(&short_help), help_text);
    assert_eq!(stdout(&command_help), help_text);
    assert_eq!(help_text.matches("Commands:").count(), 1);
    let expected = [
        "aardvark-tool",
        "add",
        "build",
        "check",
        "compile",
        "dist",
        "fmt",
        "help",
        "link",
        "lint",
        "new",
        "plugin",
        "publish",
        "run",
        "sentinel",
        "test",
        "test-plugin",
        "unlink",
        "zebra-tool",
    ];
    let rows = help_text
        .split_once("Commands:\n")
        .unwrap()
        .1
        .lines()
        .take_while(|line| !line.trim().is_empty())
        .map(|line| line.split_whitespace().next().unwrap().to_owned())
        .collect::<Vec<_>>();
    assert_eq!(rows, expected);
    assert!(stderr(&help).contains("registration 4 (broken-entry)"));
    assert!(!marker.exists(), "root help ran a provider");

    let help_project = h.run(&h.consumer, &["help", "sentinel"]);
    assert_eq!(help_project.status.code(), Some(2));
    assert!(!marker.exists(), "help PROJECT ran a provider");
    let provider_help = h.run(&h.consumer, &["test-plugin", "--help"]);
    assert_success(&provider_help);
    let provider_text = stdout(&provider_help);
    let provider_args = provider_text
        .lines()
        .find(|line| line.starts_with('['))
        .unwrap();
    assert_eq!(
        serde_json::from_str::<Vec<String>>(provider_args).unwrap(),
        ["--help"]
    );

    for args in [["plugin", "--help"], ["help", "plugin"], ["plugin", "help"]] {
        let nested = h.run(&h.consumer, &args);
        assert_success(&nested);
        let nested_text = stdout(&nested);
        let expected_nested = ["add", "create", "help", "link", "list", "prepare", "unlink"];
        let nested_rows = nested_text
            .split_once("Commands:\n")
            .unwrap()
            .1
            .lines()
            .take_while(|line| !line.trim().is_empty())
            .map(|line| line.split_whitespace().next().unwrap().to_owned())
            .collect::<Vec<_>>();
        assert_eq!(nested_rows, expected_nested, "{nested_text}");
    }

    let list = h.run(&h.consumer, &["plugin", "list"]);
    assert_eq!(list.status.code(), Some(2));
    assert!(stdout(&list).contains("test-plugin"));
    assert!(stderr(&list).contains("broken-entry"));
    assert!(!marker.exists(), "plugin list ran a provider");

    let invalid_selected = h.run(&h.consumer, &["broken-entry"]);
    assert_eq!(invalid_selected.status.code(), Some(2));
    assert!(
        stderr(&invalid_selected).contains("registration 4 (broken-entry)"),
        "{}",
        stderr(&invalid_selected)
    );
    assert!(!stderr(&invalid_selected).contains("not a core command"));
    assert!(!marker.exists(), "invalid registration ran a provider");

    let version = h.run(&h.consumer, &["--version"]);
    assert_success(&version);
    assert!(stderr(&version).is_empty());
    assert!(!marker.exists());

    // A valid unrelated provider remains usable beside invalid metadata, and
    // this broken consumer source is never compiled by the executable adapter.
    assert_success(&h.run(&h.consumer_cwd(), &["test-plugin", "test-command"]));
}

#[test]
fn duplicates_core_collisions_escape_and_unknown_suggestions_are_safe() {
    let h = Harness::new();
    let marker = h.base.join("must-not-run");
    let colliding = Harness::registration(
        "build",
        "Must not shadow core build",
        &PathBuf::from(env!("CARGO_BIN_EXE_lykn")),
        &[
            "run".into(),
            "--no-prompt".into(),
            format!("--allow-write={}", marker.display()),
            h.sentinel.display().to_string(),
            marker.display().to_string(),
        ],
    );
    let compile_collision = Harness::registration(
        "compile",
        "Must not retry invalid core compile arguments as a plugin",
        &PathBuf::from(env!("CARGO_BIN_EXE_lykn")),
        &[
            "run".into(),
            "--no-prompt".into(),
            format!("--allow-write={}", marker.display()),
            h.sentinel.display().to_string(),
            marker.display().to_string(),
        ],
    );
    let help_collision = Harness::registration(
        "help",
        "Must not shadow generated help",
        &PathBuf::from(env!("CARGO_BIN_EXE_lykn")),
        &[
            "run".into(),
            "--no-prompt".into(),
            format!("--allow-write={}", marker.display()),
            h.sentinel.display().to_string(),
            marker.display().to_string(),
        ],
    );
    let fmt_collision = Harness::registration(
        "fmt",
        "Must not shadow shipped legacy fmt",
        &PathBuf::from(env!("CARGO_BIN_EXE_lykn")),
        &[
            "run".into(),
            "--no-prompt".into(),
            format!("--allow-write={}", marker.display()),
            h.sentinel.display().to_string(),
            marker.display().to_string(),
        ],
    );
    let duplicate_a = Harness::registration(
        "duplicate",
        "first",
        &PathBuf::from(env!("CARGO_BIN_EXE_lykn")),
        &[],
    );
    let duplicate_b = Harness::registration(
        "duplicate",
        "second",
        &PathBuf::from(env!("CARGO_BIN_EXE_lykn")),
        &[],
    );
    let probe = h.probe_registration();
    h.set_plugins(vec![
        colliding,
        compile_collision,
        help_collision,
        fmt_collision,
        duplicate_a,
        duplicate_b,
        probe,
    ]);

    let help_subcommand = h.run(&h.consumer, &["help"]);
    assert_success(&help_subcommand);
    assert!(
        !marker.exists(),
        "provider replaced the generated help command"
    );
    let listing = h.run(&h.consumer, &["plugin", "list"]);
    assert_eq!(listing.status.code(), Some(2));
    assert!(!stdout(&listing).contains("Must not shadow generated help"));
    assert!(stderr(&listing).contains("registration 2 (help)"));
    assert!(stderr(&listing).contains("registration 3 (fmt)"));
    let core_help = h.run(&h.consumer, &["--", "build", "--help"]);
    assert_eq!(core_help.status.code(), Some(2));
    assert!(!stderr(&core_help).contains("cannot be selected with an escape separator"));
    assert!(!marker.exists());
    let escaped_fmt_help = h.run(&h.consumer, &["--", "fmt", "--help"]);
    assert_eq!(escaped_fmt_help.status.code(), Some(2));
    let invalid_fmt = h.run(&h.consumer, &["fmt", "--not-a-real-option"]);
    assert_eq!(invalid_fmt.status.code(), Some(2));
    assert!(!stderr(&invalid_fmt).contains("cannot be selected with an escape separator"));
    assert!(!marker.exists());
    let ordinary_help = h.run(&h.consumer, &["build", "--help"]);
    assert_success(&ordinary_help);
    assert!(stdout(&ordinary_help).contains("Build all workspace packages"));
    let duplicate = h.run(&h.consumer, &["duplicate"]);
    assert_eq!(duplicate.status.code(), Some(2));
    assert!(stderr(&duplicate).contains("duplicate registration"));
    assert!(!marker.exists());
    let invalid_core = h.run(&h.consumer, &["compile", "--not-a-real-option"]);
    assert_eq!(invalid_core.status.code(), Some(2));
    assert!(!stderr(&invalid_core).contains("cannot be selected with an escape separator"));
    assert!(!marker.exists());
    let unknown = h.run(&h.consumer, &["test:unit"]);
    assert_eq!(unknown.status.code(), Some(2));
    let unknown_error = stderr(&unknown);
    assert!(
        unknown_error.contains("similar subcommand"),
        "{unknown_error}"
    );
    assert!(unknown_error.contains("test"), "{unknown_error}");
    assert!(!unknown_error.contains("cannot be selected with an escape separator"));
    assert!(!marker.exists());
    assert_success(&h.run(&h.consumer, &["test-plugin", "core-still-works"]));
}

#[test]
fn malformed_namespace_missing_program_and_absent_project_have_defined_results() {
    let h = Harness::new();
    fs::write(
        h.consumer.join("project.json"),
        r#"{"lykn":{"plugins":"bad"}}"#,
    )
    .unwrap();
    let version = h.run(&h.consumer, &["--version"]);
    assert_success(&version);
    assert!(stderr(&version).is_empty());
    let list = h.run(&h.consumer, &["plugin", "list"]);
    assert_eq!(list.status.code(), Some(2));
    assert!(stderr(&list).contains("lykn.plugins must be an object"));

    h.set_plugins(vec![Harness::registration(
        "missing-executable",
        "Missing executable",
        &h.base.join("provider/does-not-exist"),
        &[],
    )]);
    let missing = h.run(&h.consumer, &["missing-executable"]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(stderr(&missing).contains("failed to launch plugin command missing-executable"));

    let outside = tempfile::tempdir().unwrap();
    assert!(
        !outside
            .path()
            .ancestors()
            .any(|dir| dir.join("project.json").is_file()),
        "no-project control unexpectedly has a project.json ancestor"
    );
    let root_help = Command::new(env!("CARGO_BIN_EXE_lykn"))
        .arg("--help")
        .current_dir(outside.path())
        .output()
        .unwrap();
    assert_success(&root_help);
    let empty_list = Command::new(env!("CARGO_BIN_EXE_lykn"))
        .args(["plugin", "list"])
        .current_dir(outside.path())
        .output()
        .unwrap();
    assert_success(&empty_list);
    assert!(
        String::from_utf8(empty_list.stdout)
            .unwrap()
            .contains("(none)")
    );
}
