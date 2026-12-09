use serde_json::{Value, json};
use std::collections::VecDeque;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};
use tempfile::{Builder, TempDir};

const EXAMPLES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/plugins");
const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/plugins");

struct Harness {
    temp: Option<TempDir>,
    provider: PathBuf,
    consumer: PathBuf,
    nested: PathBuf,
}

impl Harness {
    fn new() -> Self {
        let target =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/lykn/plugin-lifecycle-tests");
        fs::create_dir_all(&target).unwrap();
        let temp = Builder::new()
            .prefix("plugin lifecycle ")
            .tempdir_in(target)
            .unwrap();
        let root = temp.path().canonicalize().unwrap();
        let provider = root.join("local-provider");
        let consumer = root.join("local-consumer");
        copy_tree(&Path::new(EXAMPLES).join("local-provider"), &provider);
        copy_tree(&Path::new(EXAMPLES).join("local-consumer"), &consumer);
        let nested = consumer.join("packages/local-consumer/nested");
        fs::create_dir_all(&nested).unwrap();
        Self {
            temp: Some(temp),
            provider,
            consumer,
            nested,
        }
    }

    fn run(&self, cwd: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .args(args)
            .current_dir(cwd)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    fn set_entries(&self, entries: Vec<Value>) {
        let mut config: Value =
            serde_json::from_slice(&fs::read(self.consumer.join("project.json")).unwrap()).unwrap();
        config["lykn"]["plugins"]["commands"] = Value::Array(entries);
        fs::write(
            self.consumer.join("project.json"),
            format!("{}\n", serde_json::to_string_pretty(&config).unwrap()),
        )
        .unwrap();
    }

    fn project_entry(&self) -> Value {
        json!({"name":"local-tool","summary":"Local lifecycle tool","provider":{
            "kind":"lykn-project","project":"../local-provider","package":"@example/local-tool",
            "entrypoint":".","runtimeArgs":["--no-prompt","--allow-env=LYKN,LYKN_PLUGIN_CONTEXT"]
        }})
    }

    fn build_provider(&self) {
        let out = self.run(&self.provider, &["build"]);
        assert!(
            out.status.success(),
            "provider build: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    fn executable_entry(&self) -> Value {
        let deno = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
            .flat_map(|p| [p.join("deno"), p.join("deno.exe")])
            .find(|p| p.is_file())
            .expect("deno on PATH")
            .canonicalize()
            .unwrap();
        let js = self.provider.join("target/lykn/build/local-tool/main.js");
        json!({"name":"local-tool","summary":"Local lifecycle tool","provider":{
            "kind":"executable","program":deno,
            "args":["run","--no-config","--no-prompt","--allow-env=LYKN,LYKN_PLUGIN_CONTEXT",js]
        }})
    }

    fn launch(&self, entry: Value, mode: &str) -> Running {
        self.set_entries(vec![entry]);
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_lykn"));
        cmd.args(["local-tool", mode])
            .current_dir(&self.nested)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
        }
        let mut child = cmd.spawn().unwrap();
        let (tx, rx) = mpsc::channel();
        read_lines(child.stdout.take().unwrap(), tx.clone(), Stream::Out);
        read_lines(child.stderr.take().unwrap(), tx, Stream::Err);
        Running {
            child,
            rx,
            group: true,
            observed: VecDeque::new(),
        }
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        if std::thread::panicking()
            && let Some(temp) = self.temp.take()
        {
            eprintln!(
                "preserved plugin lifecycle evidence: {}",
                temp.keep().display()
            );
        }
    }
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for item in fs::read_dir(from).unwrap() {
        let item = item.unwrap();
        let dest = to.join(item.file_name());
        if item.file_type().unwrap().is_dir() {
            copy_tree(&item.path(), &dest);
        } else {
            fs::copy(item.path(), dest).unwrap();
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Stream {
    Out,
    Err,
}

fn read_lines<R: std::io::Read + Send + 'static>(
    reader: R,
    tx: mpsc::Sender<(Stream, String)>,
    stream: Stream,
) {
    thread::spawn(move || {
        for line in BufReader::new(reader).lines() {
            match line {
                Ok(line) => {
                    if tx.send((stream, line)).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });
}

struct Running {
    child: Child,
    rx: Receiver<(Stream, String)>,
    group: bool,
    observed: VecDeque<(Stream, String)>,
}

impl Running {
    fn wait_line(&mut self, expected: Stream, needle: &str) -> String {
        let end = Instant::now() + Duration::from_secs(15);
        while Instant::now() < end {
            for _ in 0..self.observed.len() {
                let event = self.observed.pop_front().unwrap();
                if event.0 == expected && event.1.contains(needle) {
                    return event.1;
                }
                self.observed.push_back(event);
            }
            match self.rx.recv_timeout(Duration::from_millis(100)) {
                Ok((stream, line)) => {
                    if stream == expected && line.contains(needle) {
                        return line;
                    }
                    self.observed.push_back((stream, line));
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(error) => panic!(
                    "output reader ended before {needle}: {error}; output={:?}",
                    self.observed
                ),
            }
        }
        panic!("timed out waiting for {needle}")
    }

    fn wait_pid(&mut self) -> u32 {
        let end = Instant::now() + Duration::from_secs(15);
        while Instant::now() < end {
            match self.rx.recv_timeout(Duration::from_millis(100)) {
                Ok((stream, line)) => {
                    if matches!(stream, Stream::Out)
                        && let Ok(pid) = line.parse::<u32>()
                    {
                        return pid;
                    }
                    self.observed.push_back((stream, line));
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(error) => panic!(
                    "output reader ended before provider PID: {error}; output={:?}",
                    self.observed
                ),
            }
        }
        panic!("timed out waiting for provider PID")
    }

    fn write(&mut self, value: &[u8]) {
        self.child.stdin.as_mut().unwrap().write_all(value).unwrap();
        self.child.stdin.as_mut().unwrap().flush().unwrap();
    }

    fn finish(&mut self) -> std::process::ExitStatus {
        let end = Instant::now() + Duration::from_secs(10);
        while Instant::now() < end {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status;
            }
            thread::sleep(Duration::from_millis(20));
        }
        panic!("child did not finish after observed lifecycle event")
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        #[cfg(unix)]
        if self.group {
            let group = format!("-{}", self.child.id());
            if Command::new("/bin/kill")
                .args(["-s", "0", "--"])
                .arg(&group)
                .stderr(Stdio::null())
                .status()
                .is_ok_and(|status| status.success())
            {
                let _ = Command::new("/bin/kill")
                    .args(["-s", "KILL", "--"])
                    .arg(group)
                    .stderr(Stdio::null())
                    .status();
            }
        } else {
            let _ = self.child.kill();
        }
        #[cfg(not(unix))]
        {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}

fn replace_main(h: &Harness, fixture: &str) {
    fs::copy(
        Path::new(FIXTURES).join(fixture),
        h.provider.join("packages/local-tool/main.lykn"),
    )
    .unwrap();
    h.build_provider();
}

#[test]
fn both_adapters_stream_ready_stderr_input_echo_and_numeric_status() {
    for executable in [false, true] {
        let h = Harness::new();
        replace_main(&h, "lifecycle-stream.lykn");
        let entry = if executable {
            h.executable_entry()
        } else {
            h.project_entry()
        };
        let mut process = h.launch(entry, "stream");
        process.wait_line(Stream::Out, "LIFECYCLE_STREAM_READY");
        process.wait_line(Stream::Err, "LIFECYCLE_STREAM_STDERR");
        assert!(
            process.child.try_wait().unwrap().is_none(),
            "provider must be ready before input"
        );
        process.write(b"LIVE_PAYLOAD");
        process.wait_line(Stream::Out, "LIFECYCLE_ECHO:LIVE_PAYLOAD");
        assert_eq!(process.finish().code(), Some(23));
    }
}

#[cfg(unix)]
#[test]
fn both_adapters_observe_process_group_sigint_cleanup_and_numeric_status() {
    for executable in [false, true] {
        let h = Harness::new();
        replace_main(&h, "lifecycle-signal.lykn");
        let entry = if executable {
            h.executable_entry()
        } else {
            h.project_entry()
        };
        let mut process = h.launch(entry, "watch");
        process.wait_line(Stream::Out, "LIFECYCLE_SIGNAL_READY");
        let provider_pid = process.wait_pid();
        let signal = Command::new("/bin/kill")
            .args(["-s", "INT", "--"])
            .arg(format!("-{}", process.child.id()))
            .stderr(Stdio::null())
            .status()
            .unwrap();
        assert!(signal.success(), "could not signal owned process group");
        process.wait_line(Stream::Out, "LIFECYCLE_SIGNAL_CLEANUP");
        let status = process.finish();
        assert_eq!(
            std::os::unix::process::ExitStatusExt::signal(&status),
            Some(2),
            "observed host SIGINT status: {status:?}"
        );
        let end = Instant::now() + Duration::from_secs(3);
        while Instant::now() < end {
            let alive = Command::new("/bin/kill")
                .args(["-s", "0", "--"])
                .arg(provider_pid.to_string())
                .stderr(Stdio::null())
                .status()
                .unwrap()
                .success();
            if !alive {
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }
        assert!(
            !Command::new("/bin/kill")
                .args(["-s", "0", "--"])
                .arg(provider_pid.to_string())
                .stderr(Stdio::null())
                .status()
                .unwrap()
                .success(),
            "provider survived SIGINT cleanup"
        );
    }
}

#[cfg(unix)]
#[test]
fn terminating_only_the_provider_child_reports_the_host_command_error() {
    for executable in [false, true] {
        let h = Harness::new();
        replace_main(&h, "lifecycle-signal.lykn");
        let entry = if executable {
            h.executable_entry()
        } else {
            h.project_entry()
        };
        let mut process = h.launch(entry, "watch");
        process.wait_line(Stream::Out, "LIFECYCLE_SIGNAL_READY");
        let provider_pid = process.wait_pid();
        let signal = Command::new("/bin/kill")
            .args(["-s", "TERM", "--"])
            .arg(provider_pid.to_string())
            .stderr(Stdio::null())
            .status()
            .unwrap();
        assert!(
            signal.success(),
            "could not signal the selected provider PID"
        );
        let status = process.finish();
        assert_eq!(status.code(), Some(1));
        process.wait_line(
            Stream::Err,
            "error: plugin command local-tool terminated without a numeric exit status",
        );
    }
}

#[test]
fn paired_example_builds_runs_in_consumer_context_and_observes_permissions() {
    let h = Harness::new();
    let help = h.run(&h.nested, &["local-tool", "--help"]);
    assert!(
        help.status.success(),
        "{}",
        String::from_utf8_lossy(&help.stderr)
    );
    assert!(String::from_utf8_lossy(&help.stdout).contains("Usage: lykn local-tool"));
    let call = h.run(&h.nested, &["local-tool", "two words", "雪"]);
    assert!(
        call.status.success(),
        "{}",
        String::from_utf8_lossy(&call.stderr)
    );
    let output = String::from_utf8_lossy(&call.stdout);
    assert!(output.contains("separately owned provider"), "{output}");
    assert!(
        output.contains(&format!("cwd={}", h.consumer.display())),
        "{output}"
    );
    let args_line = output
        .lines()
        .find(|line| line.starts_with("args="))
        .unwrap();
    let actual_args: Vec<String> =
        serde_json::from_str(args_line.trim_start_matches("args=")).unwrap();
    assert_eq!(actual_args, ["two words", "雪"]);
    let context_line = output
        .lines()
        .find(|line| line.starts_with("context="))
        .unwrap();
    let context: Value = serde_json::from_str(context_line.trim_start_matches("context=")).unwrap();
    assert_eq!(context["projectRoot"], h.consumer.display().to_string());
    assert_eq!(context["invocationCwd"], h.nested.display().to_string());
    assert_eq!(context["version"], 1);
    assert_eq!(context["command"], "local-tool");
    assert_eq!(context["lyknExecutable"], env!("CARGO_BIN_EXE_lykn"));
    assert!(
        output.contains("two words") && output.contains("雪"),
        "{output}"
    );

    let denied_file = h.consumer.join("private.txt");
    fs::write(&denied_file, "private sentinel").unwrap();
    let denied = h.run(
        &h.nested,
        &["local-tool", "read", denied_file.to_str().unwrap()],
    );
    assert!(
        !denied.status.success(),
        "ungranted file read unexpectedly worked"
    );
    assert!(String::from_utf8_lossy(&denied.stderr).contains("NotCapable"));

    let mut permitted = h.project_entry();
    permitted["provider"]["runtimeArgs"]
        .as_array_mut()
        .unwrap()
        .push(json!("--allow-read=private.txt"));
    h.set_entries(vec![permitted]);
    let allowed = h.run(
        &h.nested,
        &["local-tool", "read", denied_file.to_str().unwrap()],
    );
    assert!(
        allowed.status.success(),
        "scoped read grant did not work: {}",
        String::from_utf8_lossy(&allowed.stderr)
    );
    assert!(String::from_utf8_lossy(&allowed.stdout).contains("private sentinel"));

    let helper = h.provider.join("packages/local-tool/helper.lykn");
    let source = fs::read_to_string(&helper)
        .unwrap()
        .replace("separately owned provider", "edited provider");
    fs::write(helper, source).unwrap();
    let edited = h.run(&h.nested, &["local-tool"]);
    assert!(
        edited.status.success(),
        "{}",
        String::from_utf8_lossy(&edited.stderr)
    );
    assert!(String::from_utf8_lossy(&edited.stdout).contains("edited provider"));
    assert!(!String::from_utf8_lossy(&edited.stdout).contains("separately owned provider"));

    let broken = h.consumer.join("packages/local-consumer/main.lykn");
    fs::write(&broken, "(invalid consumer product").unwrap();
    let build = h.run(&h.consumer, &["build"]);
    assert_eq!(
        build.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(String::from_utf8_lossy(&build.stderr).contains("main.lykn"));
    let provider_after = h.run(&h.nested, &["local-tool"]);
    assert!(
        provider_after.status.success(),
        "{}",
        String::from_utf8_lossy(&provider_after.stderr)
    );
}

#[test]
fn catalogue_composes_adapters_and_keeps_core_and_bad_entries_isolated() {
    let h = Harness::new();
    h.build_provider();
    let mut executable = h.executable_entry();
    executable["name"] = json!("exec-tool");
    let mut duplicate_source = h.project_entry();
    duplicate_source["name"] = json!("dupe");
    let mut duplicate_exec = executable.clone();
    duplicate_exec["name"] = json!("dupe");
    let mut collision = executable.clone();
    collision["name"] = json!("build");
    let malformed = json!({"name":"unrelated-bad","summary":"bad entry","provider":{"kind":"executable","program":7,"args":[]}});
    h.set_entries(vec![
        h.project_entry(),
        executable,
        duplicate_source,
        duplicate_exec,
        collision,
        malformed,
    ]);

    let listing = h.run(&h.consumer, &["plugin", "list"]);
    assert_eq!(
        listing.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&listing.stdout)
    );
    let listed = String::from_utf8_lossy(&listing.stdout);
    let list_errors = String::from_utf8_lossy(&listing.stderr);
    assert!(
        listed.contains("local-tool") && listed.contains("exec-tool"),
        "{listed}"
    );
    assert!(
        !listed.contains("dupe") && !listed.contains("unrelated-bad"),
        "disabled entries leaked into catalogue: {listed}"
    );
    assert!(!listed.contains("build"));
    assert!(!listed.contains("hello from the separately owned provider"));
    assert!(
        list_errors.contains("duplicate registration"),
        "{list_errors}"
    );
    assert!(list_errors.contains("unrelated-bad"), "{list_errors}");
    assert!(list_errors.contains("reserved"), "{list_errors}");
    let help = h.run(&h.consumer, &["--help"]);
    assert!(help.status.success());
    let help_text = String::from_utf8_lossy(&help.stdout);
    assert!(
        help_text.contains("local-tool") && help_text.contains("exec-tool"),
        "{help_text}"
    );
    for command in ["dupe", "unrelated-bad"] {
        let selected = h.run(&h.consumer, &[command]);
        assert_eq!(
            selected.status.code(),
            Some(2),
            "{command}: {}",
            String::from_utf8_lossy(&selected.stderr)
        );
        assert!(!String::from_utf8_lossy(&selected.stdout).contains("separately owned provider"));
        assert!(String::from_utf8_lossy(&selected.stderr).contains(command));
    }
    let escaped_core = h.run(&h.consumer, &["--", "build", "--help"]);
    assert_eq!(escaped_core.status.code(), Some(2));
    let ordinary_core = h.run(&h.consumer, &["build", "--help"]);
    assert!(ordinary_core.status.success());
    assert!(
        String::from_utf8_lossy(&ordinary_core.stdout).contains("Build all workspace packages")
    );
    let invalid_core = h.run(&h.consumer, &["compile", "--not-a-real-option"]);
    assert_eq!(invalid_core.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&invalid_core.stdout).contains("separately owned provider"));
    let source = h.run(&h.consumer, &["local-tool"]);
    assert!(
        source.status.success(),
        "{}",
        String::from_utf8_lossy(&source.stderr)
    );
    let exec = h.run(&h.consumer, &["exec-tool"]);
    assert!(
        exec.status.success(),
        "{}",
        String::from_utf8_lossy(&exec.stderr)
    );
    assert!(String::from_utf8_lossy(&exec.stdout).contains("separately owned provider"));
    let core = h.run(&h.consumer, &["build", "--plugin-sentinel"]);
    assert!(!core.status.success());
    assert!(!String::from_utf8_lossy(&core.stdout).contains("separately owned provider"));
}
