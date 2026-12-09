//! Trusted JSR transport through the embedded, fetch-only Lykn helper.

use sha2::{Digest, Sha256};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdout, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

const FETCH_TIMEOUT: Duration = Duration::from_secs(35);
const STDERR_LIMIT: usize = 32 * 1024;
const FETCH_HELPER: &str = include_str!("registry_fetch.lykn");

#[derive(Debug)]
pub(super) struct ChildOutput {
    pub(super) status: ExitStatus,
    pub(super) stdout: Vec<u8>,
    pub(super) stderr: Vec<u8>,
    pub(super) stderr_truncated: bool,
}

#[derive(Debug)]
pub(super) struct FileOutput {
    pub(super) size: u64,
    pub(super) checksum: String,
}

#[derive(Debug)]
pub(super) enum RegistryError {
    Infrastructure(String),
    Operation(String),
}

pub(super) fn error_message(error: RegistryError) -> String {
    match error {
        RegistryError::Infrastructure(message) => format!("[host-tool] {message}"),
        RegistryError::Operation(message) => message,
    }
}

pub(super) fn is_infrastructure_message(message: &str) -> bool {
    message.starts_with("[host-tool] ")
}

pub(super) fn strip_error_kind(message: &str) -> &str {
    message.strip_prefix("[host-tool] ").unwrap_or(message)
}

pub(super) fn fetch(
    path: &[&str],
    max_bytes: u64,
    deno_dir: &std::path::Path,
) -> Result<Vec<u8>, RegistryError> {
    let (command, source) = fetch_command(path, deno_dir)?;
    let output = run_child(command, source.into_bytes(), max_bytes, FETCH_TIMEOUT)?;
    if !output.status.success() {
        return Err(RegistryError::Operation(format!(
            "registry request failed ({}): {}",
            output.status,
            diagnostic_text(&output.stderr, output.stderr_truncated)
        )));
    }
    Ok(output.stdout)
}

pub(super) fn fetch_to_file(
    path: &[&str],
    max_bytes: u64,
    deno_dir: &Path,
    destination: &Path,
) -> Result<FileOutput, RegistryError> {
    let (command, source) = fetch_command(path, deno_dir)?;
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
        .map_err(|error| {
            RegistryError::Infrastructure(format!(
                "cannot create streamed package file {}: {error}",
                destination.display()
            ))
        })?;
    let (status, output, stderr, stderr_truncated) =
        run_child_with(command, source.into_bytes(), FETCH_TIMEOUT, move |stdout| {
            stream_to_file(stdout, file, max_bytes)
        })?;
    if !status.success() {
        return Err(RegistryError::Operation(format!(
            "registry request failed ({status}): {}",
            diagnostic_text(&stderr, stderr_truncated)
        )));
    }
    Ok(output)
}

fn fetch_command(path: &[&str], deno_dir: &Path) -> Result<(Command, String), RegistryError> {
    let source = crate::compile::compile_source(
        FETCH_HELPER,
        Some(std::path::Path::new("registry_fetch.lykn")),
        false,
        false,
    )
    .map_err(|error| {
        RegistryError::Operation(format!(
            "cannot compile embedded registry fetch helper: {error}"
        ))
    })?;
    let mut command = Command::new("deno");
    command
        .args([
            "run",
            "--quiet",
            "--no-config",
            "--no-lock",
            "--no-prompt",
            "--allow-net=jsr.io",
            "-",
        ])
        .args(path)
        .env("DENO_DIR", deno_dir)
        .env("DENO_NO_PACKAGE_JSON", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    Ok((command, source))
}

pub(super) fn run_deno(
    args: &[String],
    deno_dir: &std::path::Path,
    timeout: Duration,
) -> Result<ChildOutput, RegistryError> {
    let mut command = Command::new("deno");
    command
        .args(args)
        .env("DENO_DIR", deno_dir)
        .env("DENO_NO_PACKAGE_JSON", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    run_child(command, Vec::new(), 1024 * 1024, timeout)
}

fn run_child(
    command: Command,
    input: Vec<u8>,
    stdout_limit: u64,
    timeout: Duration,
) -> Result<ChildOutput, RegistryError> {
    let (status, stdout, stderr, stderr_truncated) =
        run_child_with(command, input, timeout, move |stdout| {
            read_bounded(stdout, stdout_limit, true)
        })?;
    let (stdout, _) = stdout;
    Ok(ChildOutput {
        status,
        stdout,
        stderr,
        stderr_truncated,
    })
}

#[derive(Debug, Clone)]
enum WorkerFailure {
    OutputLimit,
    Read(String),
    Write(String),
    Input(String),
    Panicked,
}

impl WorkerFailure {
    fn into_registry_error(self) -> RegistryError {
        match self {
            Self::OutputLimit => RegistryError::Operation(
                "registry response exceeded its declared size limit".to_owned(),
            ),
            Self::Read(message) | Self::Write(message) | Self::Input(message) => {
                RegistryError::Infrastructure(message)
            }
            Self::Panicked => RegistryError::Infrastructure("Deno I/O worker panicked".to_owned()),
        }
    }
}

fn run_child_with<R, F>(
    mut command: Command,
    input: Vec<u8>,
    timeout: Duration,
    stdout_reader: F,
) -> Result<(ExitStatus, R, Vec<u8>, bool), RegistryError>
where
    R: Send + 'static,
    F: FnOnce(ChildStdout) -> Result<R, WorkerFailure> + Send + 'static,
{
    let mut child = command
        .spawn()
        .map_err(|error| RegistryError::Infrastructure(format!("cannot start Deno: {error}")))?;
    let stdout = match child.stdout.take() {
        Some(stdout) => stdout,
        None => {
            terminate_and_reap(&mut child).map_err(RegistryError::Infrastructure)?;
            return Err(RegistryError::Infrastructure(
                "Deno stdout was not piped".to_owned(),
            ));
        }
    };
    let stderr = match child.stderr.take() {
        Some(stderr) => stderr,
        None => {
            drop(stdout);
            terminate_and_reap(&mut child).map_err(RegistryError::Infrastructure)?;
            return Err(RegistryError::Infrastructure(
                "Deno stderr was not piped".to_owned(),
            ));
        }
    };
    let stdin = child.stdin.take();
    let (failure_tx, failure_rx) = mpsc::channel();
    let out_failure = failure_tx.clone();
    let out_thread = thread::spawn(move || {
        let result = stdout_reader(stdout);
        if let Err(failure) = &result {
            let _ = out_failure.send(failure.clone());
        }
        result
    });
    let err_failure = failure_tx.clone();
    let err_thread = thread::spawn(move || {
        let result = read_bounded(stderr, STDERR_LIMIT as u64, false);
        if let Err(failure) = &result {
            let _ = err_failure.send(failure.clone());
        }
        result
    });
    let input_failure = failure_tx;
    let input_thread = thread::spawn(move || -> Result<(), WorkerFailure> {
        if let Some(mut stdin) = stdin
            && let Err(error) = stdin.write_all(&input).and_then(|_| stdin.flush())
        {
            let failure = WorkerFailure::Input(format!("cannot write Deno stdin: {error}"));
            let _ = input_failure.send(failure.clone());
            return Err(failure);
        }
        Ok(())
    });

    let deadline = Instant::now() + timeout;
    let status = loop {
        if let Ok(failure) = failure_rx.try_recv() {
            let termination = terminate_and_reap(&mut child);
            let workers = join_terminal_workers(input_thread, out_thread, err_thread);
            termination.map_err(RegistryError::Infrastructure)?;
            let _ = workers;
            return Err(failure.into_registry_error());
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(20)),
            Ok(None) => {
                let termination = terminate_and_reap(&mut child);
                let workers = join_terminal_workers(input_thread, out_thread, err_thread);
                termination.map_err(RegistryError::Infrastructure)?;
                workers?;
                return Err(RegistryError::Operation(format!(
                    "Deno exceeded its {} second deadline",
                    timeout.as_secs()
                )));
            }
            Err(error) => {
                let termination = terminate_and_reap(&mut child);
                let workers = join_terminal_workers(input_thread, out_thread, err_thread);
                termination.map_err(RegistryError::Infrastructure)?;
                workers?;
                return Err(RegistryError::Infrastructure(format!(
                    "cannot wait for Deno: {error}"
                )));
            }
        }
    };
    let (output_result, stderr, stderr_truncated) =
        join_terminal_workers(input_thread, out_thread, err_thread)?;
    Ok((status, output_result, stderr, stderr_truncated))
}

fn read_bounded(
    mut reader: impl Read,
    limit: u64,
    fail_on_limit: bool,
) -> Result<(Vec<u8>, bool), WorkerFailure> {
    let mut retained = Vec::new();
    let mut buffer = [0u8; 8192];
    let mut truncated = false;
    loop {
        let count = reader
            .read(&mut buffer)
            .map_err(|error| WorkerFailure::Read(format!("cannot read Deno output: {error}")))?;
        if count == 0 {
            return Ok((retained, truncated));
        }
        let remaining = limit.saturating_sub(retained.len() as u64) as usize;
        let keep = remaining.min(count);
        retained.extend_from_slice(&buffer[..keep]);
        if keep < count {
            if fail_on_limit {
                return Err(WorkerFailure::OutputLimit);
            }
            truncated = true;
        }
    }
}

fn stream_to_file(
    reader: impl Read,
    mut output: File,
    limit: u64,
) -> Result<FileOutput, WorkerFailure> {
    let output_summary = stream_to_writer(reader, &mut output, limit)?;
    output.sync_all().map_err(|error| {
        WorkerFailure::Write(format!("cannot sync streamed package file: {error}"))
    })?;
    Ok(output_summary)
}

fn stream_to_writer(
    mut reader: impl Read,
    mut output: impl Write,
    limit: u64,
) -> Result<FileOutput, WorkerFailure> {
    let mut hasher = Sha256::new();
    let mut size = 0u64;
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let count = reader.read(&mut buffer).map_err(|error| {
            WorkerFailure::Read(format!("cannot read package response: {error}"))
        })?;
        if count == 0 {
            output.flush().map_err(|error| {
                WorkerFailure::Write(format!("cannot flush streamed package file: {error}"))
            })?;
            return Ok(FileOutput {
                size,
                checksum: format!("sha256-{:x}", hasher.finalize()),
            });
        }
        let next = size.saturating_add(count as u64);
        if next > limit {
            return Err(WorkerFailure::OutputLimit);
        }
        output.write_all(&buffer[..count]).map_err(|error| {
            WorkerFailure::Write(format!("cannot write streamed package file: {error}"))
        })?;
        hasher.update(&buffer[..count]);
        size = next;
    }
}

fn join_terminal_workers<R>(
    input: thread::JoinHandle<Result<(), WorkerFailure>>,
    output: thread::JoinHandle<Result<R, WorkerFailure>>,
    stderr: thread::JoinHandle<Result<(Vec<u8>, bool), WorkerFailure>>,
) -> Result<(R, Vec<u8>, bool), RegistryError> {
    let input = input.join();
    let output = output.join();
    let stderr = stderr.join();

    let output = output
        .map_err(|_| WorkerFailure::Panicked)
        .and_then(|result| result)
        .map_err(WorkerFailure::into_registry_error)?;
    let (stderr, stderr_truncated) = stderr
        .map_err(|_| WorkerFailure::Panicked)
        .and_then(|result| result)
        .map_err(WorkerFailure::into_registry_error)?;
    input
        .map_err(|_| WorkerFailure::Panicked)
        .and_then(|result| result)
        .map_err(WorkerFailure::into_registry_error)?;
    Ok((output, stderr, stderr_truncated))
}

fn terminate_and_reap(child: &mut Child) -> Result<(), String> {
    match child.kill() {
        Ok(()) => child
            .wait()
            .map(|_| ())
            .map_err(|error| format!("cannot reap Deno after termination: {error}")),
        Err(error) if error.kind() == std::io::ErrorKind::InvalidInput => child
            .wait()
            .map(|_| ())
            .map_err(|wait_error| format!("cannot reap Deno: {wait_error}")),
        Err(error) => Err(format!("cannot terminate Deno: {error}")),
    }
}

fn diagnostic_text(bytes: &[u8], truncated: bool) -> String {
    let text = String::from_utf8_lossy(bytes).trim().to_owned();
    if truncated {
        format!("{text} [diagnostic truncated]")
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn terminal_worker_errors_wait_for_every_join_and_preserve_input_errors() {
        let stderr_joined = Arc::new(AtomicBool::new(false));
        let input_joined = Arc::new(AtomicBool::new(false));
        let (release_stderr, wait_stderr) = mpsc::channel();
        let (output_failed, wait_for_failure) = mpsc::channel();

        let input_done = Arc::clone(&input_joined);
        let input = thread::spawn(move || {
            input_done.store(true, Ordering::SeqCst);
            Ok(())
        });
        let output = thread::spawn(move || {
            output_failed.send(()).unwrap();
            Err::<(), _>(WorkerFailure::Read(
                "controlled late stdout read error".to_owned(),
            ))
        });
        let stderr_done = Arc::clone(&stderr_joined);
        let stderr = thread::spawn(move || {
            wait_stderr.recv().unwrap();
            stderr_done.store(true, Ordering::SeqCst);
            Ok((Vec::new(), false))
        });
        let releaser = thread::spawn(move || {
            wait_for_failure.recv().unwrap();
            release_stderr.send(()).unwrap();
        });

        let result = join_terminal_workers(input, output, stderr);
        releaser.join().unwrap();
        assert!(
            matches!(result, Err(RegistryError::Infrastructure(message)) if message.contains("controlled late stdout read error"))
        );
        assert!(input_joined.load(Ordering::SeqCst));
        assert!(stderr_joined.load(Ordering::SeqCst));

        let input = thread::spawn(|| {
            Err(WorkerFailure::Input(
                "controlled stdin flush error".to_owned(),
            ))
        });
        let output = thread::spawn(|| Ok(()));
        let stderr = thread::spawn(|| Ok((Vec::new(), false)));
        assert!(matches!(
            join_terminal_workers(input, output, stderr),
            Err(RegistryError::Infrastructure(message))
                if message.contains("controlled stdin flush error")
        ));
    }

    #[test]
    fn notified_stdout_read_error_terminates_child_and_joins_workers() {
        let mut sleeper = Command::new("sleep");
        sleeper
            .arg("5")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let error = run_child_with(sleeper, Vec::new(), Duration::from_secs(5), |_stdout| {
            Err::<(), _>(WorkerFailure::Read(
                "controlled stdout read error".to_owned(),
            ))
        })
        .unwrap_err();
        assert!(
            matches!(error, RegistryError::Infrastructure(message) if message.contains("controlled stdout read error"))
        );
    }

    #[test]
    fn normal_exit_does_not_hide_inner_stdin_write_error() {
        let mut exits_immediately = Command::new("true");
        exits_immediately
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let error = run_child(
            exits_immediately,
            vec![b'x'; 4 * 1024 * 1024],
            u64::MAX,
            Duration::from_secs(2),
        )
        .unwrap_err();
        assert!(matches!(
            error,
            RegistryError::Infrastructure(message) if message.contains("cannot write Deno stdin")
        ));
    }

    #[test]
    fn host_tool_output_is_bounded_and_deadline_reaps_child() {
        let mut printer = Command::new("printf");
        printer
            .arg("0123456789")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let error = run_child(printer, Vec::new(), 4, Duration::from_secs(2)).unwrap_err();
        assert!(
            matches!(error, RegistryError::Operation(message) if message.contains("declared size limit"))
        );

        let mut unbounded = Command::new("yes");
        unbounded
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let started = Instant::now();
        let error = run_child(unbounded, Vec::new(), 4, Duration::from_secs(5)).unwrap_err();
        assert!(
            matches!(error, RegistryError::Operation(message) if message.contains("declared size limit"))
        );
        assert!(started.elapsed() < Duration::from_secs(2));

        struct BrokenWriter;
        impl Write for BrokenWriter {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::Error::new(
                    std::io::ErrorKind::BrokenPipe,
                    "test writer failure",
                ))
            }

            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let mut failing_stream = Command::new("yes");
        failing_stream
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let error = run_child_with(
            failing_stream,
            Vec::new(),
            Duration::from_secs(5),
            |stdout| stream_to_writer(stdout, BrokenWriter, u64::MAX),
        )
        .unwrap_err();
        assert!(
            matches!(error, RegistryError::Infrastructure(message) if message.contains("cannot write streamed package file"))
        );

        let mut sleeper = Command::new("sleep");
        sleeper
            .arg("5")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let error = run_child(sleeper, Vec::new(), 32, Duration::from_millis(30)).unwrap_err();
        assert!(matches!(error, RegistryError::Operation(message) if message.contains("deadline")));
    }
}
