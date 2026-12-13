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
                consumer_scope.clone(): {
                    "jsr:arc06-special": mapped_macro_url.clone(),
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

        let external_config_path = cwd.join("deno.json");
        let external_map_path = cwd.join("external-import-map.json");
        let external_lock_path = cwd.join("deno.lock");
        let external_alias = "jsr:arc06-external-scope";
        let missing_alias = "jsr:arc06-missing-target";
        let missing_macro_dir = cwd.join("missing-macro-target");
        std::fs::create_dir_all(&missing_macro_dir)
            .expect("create mapped macro directory with a missing source");
        std::fs::write(missing_macro_dir.join("deno.json"), b"{}\n")
            .expect("write mapped macro package metadata");
        let missing_macro_url = url::Url::from_file_path(missing_macro_dir.join("mod.lykn"))
            .expect("missing macro path should form a file URL")
            .to_string();
        let external_macro_url = url::Url::from_file_path(&mapped_macro_path)
            .expect("external-map macro path should form a file URL")
            .to_string();
        std::fs::write(
            &external_map_path,
            serde_json::to_vec(&serde_json::json!({
                "imports": {
                    "astring": "npm:arc06-poisoned-consumer-alias@99.0.0",
                },
                "scopes": {
                    consumer_scope.clone(): {
                        external_alias: external_macro_url,
                    },
                },
            }))
            .expect("serialize external import map"),
        )
        .expect("write external import map with only a scoped macro alias");
        std::fs::write(
            &external_config_path,
            br#"{"importMap":"./external-import-map.json"}"#,
        )
        .expect("select external import map in consumer config");
        std::fs::write(
            &external_lock_path,
            br#"{
  "version": "5",
  "workspace": {
    "dependencies": [
      "npm:arc06-poisoned-consumer-alias@99.0.0"
    ]
  }
}
"#,
        )
        .expect("write a valid user lock for the selected external map");
        let external_config_before = std::fs::read(&external_config_path).unwrap();
        let external_map_before = std::fs::read(&external_map_path).unwrap();
        let external_lock_before = std::fs::read(&external_lock_path).unwrap();
        let external_compiler =
            TestCompiler::new(&external_config_path).expect("prepare external-map compiler");
        std::fs::write(
            &source_path,
            format!(
                "(import-macros \"{external_alias}\" (forty-two))\n(console:log (forty-two))\n"
            ),
        )
        .expect("write source using the external scoped alias");
        let external_output = cwd.join("external scoped output.js");
        external_compiler
            .compile_file(&source_path, &external_output, true, cwd)
            .expect("resolve scoped alias through the selected external import map");
        let external_javascript = std::fs::read_to_string(&external_output).unwrap();
        assert!(
            external_javascript.contains("console.log(42)"),
            "{external_javascript}"
        );
        assert_eq!(
            std::fs::read(&external_config_path).unwrap(),
            external_config_before
        );
        assert_eq!(
            std::fs::read(&external_map_path).unwrap(),
            external_map_before
        );
        assert_eq!(
            std::fs::read(&external_lock_path).unwrap(),
            external_lock_before
        );

        // Truly bare names are routed through the product's project.json tiers
        // before this callback; exercise the generated resolver child itself
        // without claiming that the public macro path invokes it for bare names.
        let unmapped_alias = "arc06-unmapped-bare-alias";
        let resolver_request = serde_json::json!({"specifier": unmapped_alias}).to_string();
        let resolver_failure = Command::new("deno")
            .current_dir(cwd)
            .args(["eval", "--config"])
            .arg(&external_config_path)
            .args(["--ext=js", &external_compiler.resolver])
            .env("LYKN_TEST_RESOLVER_REQUEST", resolver_request)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .expect("run the existing Lykn-compiled resolver child directly");
        assert_eq!(
            resolver_failure.status.code(),
            Some(1),
            "stdout={} stderr={}",
            String::from_utf8_lossy(&resolver_failure.stdout),
            String::from_utf8_lossy(&resolver_failure.stderr)
        );
        assert!(resolver_failure.stdout.is_empty());
        let resolver_error: serde_json::Value =
            serde_json::from_slice(&resolver_failure.stderr).expect("resolver emits JSON error");
        assert!(
            resolver_error["error"]
                .as_str()
                .unwrap()
                .contains(unmapped_alias),
            "{resolver_error}"
        );
        assert!(!String::from_utf8_lossy(&resolver_failure.stderr).contains("Uncaught"));
        assert!(!String::from_utf8_lossy(&resolver_failure.stderr).contains("\n    at "));
        assert_eq!(
            std::fs::read(&external_config_path).unwrap(),
            external_config_before
        );
        assert_eq!(
            std::fs::read(&external_map_path).unwrap(),
            external_map_before
        );
        assert_eq!(
            std::fs::read(&external_lock_path).unwrap(),
            external_lock_before
        );

        let missing_map = serde_json::json!({
            "imports": {
                "astring": "npm:arc06-poisoned-consumer-alias@99.0.0",
            },
            "scopes": {
                consumer_scope.clone(): {
                    missing_alias: missing_macro_url,
                },
            },
        });
        std::fs::write(
            &external_map_path,
            serde_json::to_vec(&missing_map).unwrap(),
        )
        .expect("map alias to a missing macro source");
        std::fs::write(
            &source_path,
            format!("(import-macros \"{missing_alias}\" (forty-two))\n(console:log (forty-two))\n"),
        )
        .expect("write source using the mapped missing target");
        let missing_output = cwd.join("missing macro output.js");
        let missing_error = external_compiler
            .compile_file(&source_path, &missing_output, true, cwd)
            .expect_err("mapped missing macro source must fail in the driver");
        let missing_diagnostic = missing_error.to_string();
        assert!(
            missing_diagnostic.contains("no macro entry found"),
            "{missing_diagnostic}"
        );
        assert!(
            missing_diagnostic.contains(missing_macro_dir.to_str().unwrap()),
            "{missing_diagnostic}"
        );
        assert!(
            missing_diagnostic.contains(source_path.to_str().unwrap()),
            "{missing_diagnostic}"
        );
        assert!(
            !missing_diagnostic.contains("Uncaught (in promise)"),
            "{missing_diagnostic}"
        );
        assert!(
            !missing_diagnostic.contains("file:///"),
            "{missing_diagnostic}"
        );
        assert!(
            !missing_output.exists(),
            "failed output must not be activated"
        );
        assert_eq!(
            std::fs::read(&external_config_path).unwrap(),
            external_config_before
        );
        assert_eq!(
            std::fs::read(&external_map_path).unwrap(),
            serde_json::to_vec(&missing_map).unwrap()
        );
        assert_eq!(
            std::fs::read(&external_lock_path).unwrap(),
            external_lock_before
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
            diagnostic.contains(source_path.to_str().unwrap()),
            "{diagnostic}"
        );
        assert!(
            !diagnostic.contains("Uncaught (in promise)"),
            "{diagnostic}"
        );
        assert!(!diagnostic.contains("file:///"), "{diagnostic}");
        assert!(
            !failed_output.exists(),
            "failed output must not be activated"
        );

        assert!(!cwd.join("test-compile.lykn").exists());
        assert!(!cwd.join("test-resolve.lykn").exists());
    }
}
