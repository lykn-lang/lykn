//! Trusted JSR transport through the embedded, fetch-only Lykn helper.

use std::io::{Read, Write};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const FETCH_TIMEOUT: Duration = Duration::from_secs(35);
const STDERR_LIMIT: usize = 32 * 1024;
const FETCH_HELPER: &str = include_str!("registry_fetch.lykn");

#[derive(Debug)]
pub(super) struct ChildOutput {
    pub(super) status: ExitStatus,
    pub(super) stdout: Vec<u8>,
    pub(super) stdout_truncated: bool,
    pub(super) stderr: Vec<u8>,
    pub(super) stderr_truncated: bool,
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
    let args = [
        "run",
        "--quiet",
        "--no-config",
        "--no-lock",
        "--no-prompt",
        "--allow-net=jsr.io",
        "-",
    ];
    let mut command = Command::new("deno");
    command
        .args(args)
        .args(path)
        .env("DENO_DIR", deno_dir)
        .env("DENO_NO_PACKAGE_JSON", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let output = run_child(command, source.into_bytes(), max_bytes, FETCH_TIMEOUT)?;
    if !output.status.success() {
        return Err(RegistryError::Operation(format!(
            "registry request failed ({}): {}",
            output.status,
            diagnostic_text(&output.stderr, output.stderr_truncated)
        )));
    }
    if output.stdout_truncated {
        return Err(RegistryError::Operation(
            "registry response exceeded its declared size limit".to_owned(),
        ));
    }
    Ok(output.stdout)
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
    mut command: Command,
    input: Vec<u8>,
    stdout_limit: u64,
    timeout: Duration,
) -> Result<ChildOutput, RegistryError> {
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
    let out_thread = thread::spawn(move || read_bounded(stdout, stdout_limit));
    let err_thread = thread::spawn(move || read_bounded(stderr, STDERR_LIMIT as u64));
    let input_thread = thread::spawn(move || -> std::io::Result<()> {
        if let Some(mut stdin) = stdin {
            stdin.write_all(&input)?;
            stdin.flush()?;
        }
        Ok(())
    });

    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(20)),
            Ok(None) => {
                let termination = terminate_and_reap(&mut child);
                let output_read = join_reader(out_thread);
                let error_read = join_reader(err_thread);
                let input_join = input_thread.join();
                termination.map_err(RegistryError::Infrastructure)?;
                output_read.map_err(RegistryError::Infrastructure)?;
                error_read.map_err(RegistryError::Infrastructure)?;
                if input_join.is_err() {
                    return Err(RegistryError::Infrastructure(
                        "Deno stdin writer panicked".to_owned(),
                    ));
                }
                return Err(RegistryError::Operation(format!(
                    "Deno exceeded its {} second deadline",
                    timeout.as_secs()
                )));
            }
            Err(error) => {
                let termination = terminate_and_reap(&mut child);
                let output_read = join_reader(out_thread);
                let error_read = join_reader(err_thread);
                let input_join = input_thread.join();
                termination.map_err(RegistryError::Infrastructure)?;
                output_read.map_err(RegistryError::Infrastructure)?;
                error_read.map_err(RegistryError::Infrastructure)?;
                if input_join.is_err() {
                    return Err(RegistryError::Infrastructure(
                        "Deno stdin writer panicked".to_owned(),
                    ));
                }
                return Err(RegistryError::Infrastructure(format!(
                    "cannot wait for Deno: {error}"
                )));
            }
        }
    };
    let write_result = input_thread.join();
    let output_result = join_reader(out_thread);
    let error_result = join_reader(err_thread);
    let write_result = write_result
        .map_err(|_| RegistryError::Infrastructure("Deno stdin writer panicked".to_owned()))?;
    let (stdout, stdout_truncated) = output_result.map_err(RegistryError::Infrastructure)?;
    let (stderr, stderr_truncated) = error_result.map_err(RegistryError::Infrastructure)?;
    if let Err(error) = write_result {
        if status.success() {
            return Err(RegistryError::Infrastructure(format!(
                "cannot write Deno stdin: {error}"
            )));
        }
    }
    Ok(ChildOutput {
        status,
        stdout,
        stdout_truncated,
        stderr,
        stderr_truncated,
    })
}

fn read_bounded(mut reader: impl Read, limit: u64) -> std::io::Result<(Vec<u8>, bool)> {
    let mut retained = Vec::new();
    let mut buffer = [0u8; 8192];
    let mut truncated = false;
    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 {
            return Ok((retained, truncated));
        }
        let remaining = limit.saturating_sub(retained.len() as u64) as usize;
        let keep = remaining.min(count);
        retained.extend_from_slice(&buffer[..keep]);
        if keep < count {
            truncated = true;
        }
    }
}

fn join_reader(
    handle: thread::JoinHandle<std::io::Result<(Vec<u8>, bool)>>,
) -> Result<(Vec<u8>, bool), String> {
    handle
        .join()
        .map_err(|_| "Deno output reader panicked".to_owned())?
        .map_err(|error| format!("cannot read Deno output: {error}"))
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

    #[test]
    fn host_tool_output_is_bounded_and_deadline_reaps_child() {
        let mut printer = Command::new("printf");
        printer
            .arg("0123456789")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let output = run_child(printer, Vec::new(), 4, Duration::from_secs(2)).unwrap();
        assert!(output.status.success());
        assert_eq!(output.stdout, b"0123");
        assert!(output.stdout_truncated);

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
