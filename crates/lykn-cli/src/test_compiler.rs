//! Current-host JavaScript compiler bridge for consumer test compilation.

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

const DRIVER_SOURCE: &str = include_str!("test-compile.lykn");
const RESOLVER_SOURCE: &str = include_str!("test-resolve.lykn");
const DRIVER_ENV: &str = "LYKN_TEST_COMPILER_REQUEST";
const STDERR_LIMIT: usize = 32 * 1024;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DriverRequest<'a> {
    source_path: &'a str,
    output_path: &'a str,
    consumer_cwd: &'a str,
    user_config: &'a str,
    strict: bool,
    resolver_source: &'a str,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum TestCompilerError {
    #[error("cannot compile embedded current-host helper: {0}")]
    HelperCompile(String),
    #[error("cannot prepare current-host compiler invocation: {0}")]
    Invocation(String),
    #[error("current-host compiler exited with {status}: {diagnostic}")]
    Child {
        status: ExitStatus,
        diagnostic: String,
    },
}

impl TestCompilerError {
    pub(crate) fn exit_code(&self) -> i32 {
        match self {
            Self::Child { status, .. } => status.code().unwrap_or(1),
            Self::HelperCompile(_) | Self::Invocation(_) => 1,
        }
    }
}

pub(crate) struct TestCompiler {
    driver: String,
    resolver: String,
    materialized: PathBuf,
    config: PathBuf,
    lock: PathBuf,
    user_config: PathBuf,
}

impl TestCompiler {
    pub(crate) fn new(user_config: &Path) -> Result<Self, TestCompilerError> {
        let driver = crate::compile::compile_source(
            DRIVER_SOURCE,
            Some(Path::new("test-compile.lykn")),
            false,
            false,
        )
        .map_err(|error| TestCompilerError::HelperCompile(error.to_string()))?;
        let resolver = crate::compile::compile_source(
            RESOLVER_SOURCE,
            Some(Path::new("test-resolve.lykn")),
            false,
            false,
        )
        .map_err(|error| TestCompilerError::HelperCompile(error.to_string()))?;
        let materialized = lykn_lang::expander::embedded::materialize_packages()
            .map_err(|error| TestCompilerError::Invocation(error.to_string()))?
            .canonicalize()
            .map_err(|error| TestCompilerError::Invocation(error.to_string()))?;
        let config = materialized.join("packages/lang/deno.json");
        let lock = materialized.join("packages/lang/deno.lock");
        let user_config = absolute_path(user_config)?;

        Ok(Self {
            driver,
            resolver,
            materialized,
            config,
            lock,
            user_config,
        })
    }

    pub(crate) fn compile_file(
        &self,
        source_path: &Path,
        output_path: &Path,
        strict: bool,
        consumer_cwd: &Path,
    ) -> Result<(), TestCompilerError> {
        let source_path = absolute_path(source_path)?;
        let output_path = absolute_path(output_path)?;
        let consumer_cwd = absolute_path(consumer_cwd)?;
        let source_path = path_text(&source_path)?;
        let output_path = path_text(&output_path)?;
        let consumer_cwd = path_text(&consumer_cwd)?;
        let user_config = path_text(&self.user_config)?;
        let request = DriverRequest {
            source_path,
            output_path,
            consumer_cwd,
            user_config,
            strict,
            resolver_source: &self.resolver,
        };
        let request = serde_json::to_string(&request)
            .map_err(|error| TestCompilerError::Invocation(error.to_string()))?;
        let mut command = Command::new("deno");
        command
            .current_dir(&self.materialized)
            .args(["eval", "--config"])
            .arg(&self.config)
            .arg("--lock")
            .arg(&self.lock)
            .args(["--frozen-lockfile=true", "--ext=js"])
            .arg(&self.driver)
            .env(DRIVER_ENV, request)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let output = command
            .output()
            .map_err(|error| TestCompilerError::Invocation(error.to_string()))?;
        if !output.status.success() {
            return Err(TestCompilerError::Child {
                status: output.status,
                diagnostic: bounded_stderr(&output.stderr),
            });
        }
        Ok(())
    }
}

fn absolute_path(path: &Path) -> Result<PathBuf, TestCompilerError> {
    if path.is_absolute() {
        Ok(path.to_path_buf())
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .map_err(|error| TestCompilerError::Invocation(error.to_string()))
    }
}

fn path_text(path: &Path) -> Result<&str, TestCompilerError> {
    path.to_str().ok_or_else(|| {
        TestCompilerError::Invocation(format!("path is not valid UTF-8: {}", path.display()))
    })
}

fn bounded_stderr(stderr: &[u8]) -> String {
    let text = String::from_utf8_lossy(stderr);
    if text.len() <= STDERR_LIMIT {
        return text.into_owned();
    }
    let mut boundary = STDERR_LIMIT;
    while !text.is_char_boundary(boundary) {
        boundary -= 1;
    }
    format!("{} [diagnostic truncated]", &text[..boundary])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_host_bridge_resolves_special_file_macro_paths() {
        let fixture = tempfile::tempdir().expect("create compiler bridge fixture");
        let cwd = fixture.path();
        let macro_dir = cwd.join("macros # 100% literal%20 λ");
        let mapped_macro_dir = cwd.join("mapped-macros");
        let source_dir = cwd.join("source # 100% literal%20 λ");
        std::fs::create_dir_all(&macro_dir).expect("create macro directory");
        std::fs::create_dir_all(&mapped_macro_dir).expect("create mapped macro directory");
        std::fs::create_dir_all(&source_dir).expect("create source directory");

        let macro_path = macro_dir.join("mod.lykn");
        let mapped_macro_path = mapped_macro_dir.join("mod.lykn");
        let source_path = source_dir.join("case.lykn");
        let output_path = cwd.join("compiled output.js");
        let config_path = cwd.join("project.json");
        let macro_url = url::Url::from_file_path(&macro_path)
            .expect("special macro directory should form a file URL")
            .to_string();
        let mapped_macro_url = url::Url::from_file_path(&mapped_macro_path)
            .expect("mapped macro path should form a file URL")
            .to_string();
        let consumer_scope = url::Url::from_directory_path("/")
            .expect("filesystem root should form a scope URL")
            .to_string();
        let config = serde_json::json!({
            "imports": {
                "astring": "npm:arc06-poisoned-consumer-alias@99.0.0",
                "jsr:arc06-global": mapped_macro_url.clone(),
            },
            "scopes": {
                consumer_scope: {
                    "jsr:arc06-special": mapped_macro_url,
                },
            }
        });
        std::fs::write(
            &config_path,
            serde_json::to_vec(&config).expect("serialize consumer config"),
        )
        .expect("write consumer config with conflicting aliases and scoped target");
        std::fs::write(&macro_path, "(export (macro forty-two () `42))\n")
            .expect("write macro module");
        std::fs::write(&mapped_macro_path, "(export (macro forty-two () `42))\n")
            .expect("write mapped macro module");
        std::fs::write(mapped_macro_dir.join("deno.json"), b"{}\n")
            .expect("write mapped package metadata");
        std::fs::write(
            &source_path,
            format!("(import-macros \"{macro_url}\" (forty-two))\n(console:log (forty-two))\n"),
        )
        .expect("write test source");

        let compiler = TestCompiler::new(&config_path).expect("prepare current-host bridge");
        compiler
            .compile_file(&source_path, &output_path, true, cwd)
            .expect("compile through current-host JS bridge");

        let javascript = std::fs::read_to_string(&output_path).expect("read compiled output");
        assert!(javascript.contains("console.log(42)"), "{javascript}");

        let mapped_output = cwd.join("mapped compiled output.js");
        std::fs::write(
            &source_path,
            "(import-macros \"jsr:arc06-special\" (forty-two))\n(console:log (forty-two))\n",
        )
        .expect("write import-map-backed test source");
        compiler
            .compile_file(&source_path, &mapped_output, true, cwd)
            .expect("resolve consumer import-map alias through Deno");
        let mapped_javascript =
            std::fs::read_to_string(&mapped_output).expect("read import-map output");
        assert!(
            mapped_javascript.contains("console.log(42)"),
            "{mapped_javascript}"
        );

        let global_map_output = cwd.join("global-map output.js");
        std::fs::write(
            &source_path,
            "(import-macros \"jsr:arc06-global\" (forty-two))\n(console:log (forty-two))\n",
        )
        .expect("write global-import-map test source");
        compiler
            .compile_file(&source_path, &global_map_output, true, cwd)
            .expect("resolve consumer import-map alias through Deno");
        let global_map_javascript =
            std::fs::read_to_string(&global_map_output).expect("read global-map output");
        assert!(
            global_map_javascript.contains("console.log(42)"),
            "{global_map_javascript}"
        );

        std::fs::write(
            &config_path,
            br#"{"imports":{"jsr:arc06-special":"%%%invalid-target"}}"#,
        )
        .expect("write invalid consumer import map");
        std::fs::write(
            &source_path,
            "(import-macros \"jsr:arc06-special\" (forty-two))\n(console:log (forty-two))\n",
        )
        .expect("write invalid-map test source");
        let failed_output = cwd.join("failed compilation.js");
        let error = compiler
            .compile_file(&source_path, &failed_output, true, cwd)
            .expect_err("invalid consumer map must fail compilation");
        let diagnostic = error.to_string();
        assert!(diagnostic.contains("jsr:arc06-special"), "{diagnostic}");
        assert!(
            diagnostic.contains(config_path.to_str().unwrap()),
            "{diagnostic}"
        );
        assert!(
            !failed_output.exists(),
            "failed output must not be activated"
        );

        assert!(!cwd.join("test-compile.lykn").exists());
        assert!(!cwd.join("test-resolve.lykn").exists());
    }
}
