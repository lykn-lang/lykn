use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;
use tempfile::TempDir;

#[path = "support/kernel_writer.rs"]
mod kernel_writer;

struct Fixture {
    name: &'static str,
    expected_json: &'static str,
}

const FIXTURES: &[Fixture] = &[
    Fixture {
        name: "E1-sync-values.lykn",
        expected_json: r#"{"value":41,"falseValue":42,"typeof":"number","noElsePrefix":41,"nestedEquality":true,"prefixEffect":1}"#,
    },
    Fixture {
        name: "E2-async-branches.lykn",
        expected_json: r#"{"sync":{"trace":["sync","after-branch","after-call"],"value":42},"await":{"trace":["await","after-call","after-branch"],"value":7},"bothAwaited":[42,7]}"#,
    },
    Fixture {
        name: "E3-promise-value.lykn",
        expected_json: r#"{"same":true,"thenType":"function","resolved":9}"#,
    },
    Fixture {
        name: "E4-deferred-function.lykn",
        expected_json: r#"{"constructionCalls":0,"immediateType":"function","invocationCalls":1,"result":9}"#,
    },
    Fixture {
        name: "E5-effects-errors.lykn",
        expected_json: r#"{"trace":["selected","await-selected"],"selectedMessage":"selected boom","rejectionMessage":"await rejected","outer":"outer","scoped":"inner","asyncValueMessage":"value boom"}"#,
    },
    Fixture {
        name: "A6-await-operand.lykn",
        expected_json: r#"[["left","right",3,4,5],["selected"],true,10]"#,
    },
    Fixture {
        name: "A7-await-consumer.lykn",
        expected_json: r#"[41,"1-2",9]"#,
    },
    Fixture {
        name: "A8-await-power.lykn",
        expected_json: "[8,9,16]",
    },
    Fixture {
        name: "A9-await-low-operand.lykn",
        expected_json: "[5,5,7,8,12,true]",
    },
    Fixture {
        name: "A10-await-constructor.lykn",
        expected_json: "0",
    },
    Fixture {
        name: "A11-await-yield.lykn",
        expected_json: r#"[{"value":"ready","done":false},{"value":7,"done":false},{"value":"delegate","done":false},{"value":11,"done":false}]"#,
    },
];

const LET_FIXTURES: &[Fixture] = &[
    Fixture {
        name: "L1-let-statement.lykn",
        expected_json: "8",
    },
    Fixture {
        name: "L2-let-value.lykn",
        expected_json: "9",
    },
    Fixture {
        name: "L3-let-promise-tail.lykn",
        expected_json: "[true,9]",
    },
    Fixture {
        name: "L4-let-statement-nested.lykn",
        expected_json: "[6,[4,7]]",
    },
    Fixture {
        name: "L5-let-early-return.lykn",
        expected_json: "9",
    },
    Fixture {
        name: "L6-let-typed-tail.lykn",
        expected_json: "8",
    },
    Fixture {
        name: "L7-let-default.lykn",
        expected_json: "9",
    },
    Fixture {
        name: "L8-let-deferred.lykn",
        expected_json: r#"["function",7,["before-await"]]"#,
    },
    Fixture {
        name: "L9-let-sync-typed.lykn",
        expected_json: "8",
    },
    Fixture {
        name: "L10-let-statement-return.lykn",
        expected_json: "9",
    },
    Fixture {
        name: "L11-let-effects.lykn",
        expected_json: r#"[true,9,"function",3,true,["init","after-call","body","after"]]"#,
    },
    Fixture {
        name: "L12-let-value-slots.lykn",
        expected_json: "[7,9]",
    },
    Fixture {
        name: "L13-let-statement-guards.lykn",
        expected_json: "2",
    },
];

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../test/fixtures/async-expression-values")
        .join(name)
}

fn execute(command: &mut Command) -> Result<Output, String> {
    command
        .output()
        .map_err(|error| format!("failed to start process: {error}"))
}

#[test]
fn native_compiler_preserves_async_expression_values() {
    let mut failures = Vec::new();
    assert_eq!(FIXTURES.len(), 11);
    assert_eq!(LET_FIXTURES.len(), 13);
    for (fixture, strip) in FIXTURES
        .iter()
        .chain(LET_FIXTURES)
        .flat_map(|fixture| [(fixture, false), (fixture, true)])
    {
        let expected: Value = serde_json::from_str(fixture.expected_json)
            .expect("frozen fixture expectation is valid JSON");
        let temp = match TempDir::new() {
            Ok(temp) => temp,
            Err(error) => {
                failures.push(format!("{}: create temp directory: {error}", fixture.name));
                continue;
            }
        };
        let source_path = fixture_path(fixture.name);
        let source = match std::fs::read_to_string(&source_path) {
            Ok(source) => source,
            Err(error) => {
                failures.push(format!("{}: read fixture: {error}", fixture.name));
                continue;
            }
        };
        let output_path = temp.path().join("fixture.js");
        let mut command = Command::new(env!("CARGO_BIN_EXE_lykn"));
        command
            .current_dir(temp.path())
            .arg("compile")
            .arg(&source_path);
        if strip {
            command.arg("--strip-assertions");
        }
        let compile = match execute(command.arg("-o").arg(&output_path)) {
            Ok(output) => output,
            Err(error) => {
                failures.push(format!(
                    "{}: strict compile {error}; source={source:?}",
                    fixture.name
                ));
                continue;
            }
        };
        let generated = std::fs::read_to_string(&output_path).ok();
        let dts = std::fs::read_to_string(output_path.with_extension("d.ts")).ok();
        eprintln!(
            "ASYNC_EXPR_NATIVE_PREASSERT name={} strip={strip} expected={} compile_exit={:?} stdout={:?} stderr={:?} source={:?} generated={:?} dts={:?}",
            fixture.name,
            expected,
            compile.status.code(),
            String::from_utf8_lossy(&compile.stdout),
            String::from_utf8_lossy(&compile.stderr),
            source,
            generated,
            dts,
        );
        if !compile.status.success() {
            failures.push(format!(
                "{}: strict compile exit {:?}; values unestablished; stdout={:?}; stderr={:?}; source={source:?}; generated={generated:?}; dts={dts:?}",
                fixture.name,
                compile.status.code(),
                String::from_utf8_lossy(&compile.stdout),
                String::from_utf8_lossy(&compile.stderr),
            ));
            continue;
        }
        let Some(generated) = generated else {
            failures.push(format!("{}: generated JavaScript missing", fixture.name));
            continue;
        };
        let deno = std::env::var_os("LYKN_TEST_DENO").unwrap_or_else(|| "deno".into());
        let runtime = match execute(
            Command::new(deno)
                .current_dir(temp.path())
                .args([
                    "run",
                    "--no-config",
                    "--cached-only",
                    "--no-npm",
                    "--no-remote",
                    "--deny-net",
                    "--no-prompt",
                ])
                .arg(&output_path),
        ) {
            Ok(output) => output,
            Err(error) => {
                failures.push(format!(
                    "{}: Deno runtime failed to start: {error}; source={source:?}; generated={generated:?}; values unestablished",
                    fixture.name,
                ));
                continue;
            }
        };
        let stdout = String::from_utf8_lossy(&runtime.stdout);
        let stderr = String::from_utf8_lossy(&runtime.stderr);
        eprintln!(
            "ASYNC_EXPR_NATIVE_RUNTIME name={} strip={strip} exit={:?} stdout={stdout:?} stderr={stderr:?} source={source:?} generated={generated:?} dts={dts:?}",
            fixture.name,
            runtime.status.code(),
        );
        if !runtime.status.success() {
            failures.push(format!(
                "{}: Deno exit {:?}; values unestablished; stdout={stdout:?}; stderr={stderr:?}; generated={generated:?}",
                fixture.name,
                runtime.status.code(),
            ));
            continue;
        }
        let actual: Value = match serde_json::from_str(stdout.trim()) {
            Ok(actual) => actual,
            Err(error) => {
                failures.push(format!(
                    "{}: invalid JSON ({error}); stdout={stdout:?}; stderr={stderr:?}; generated={generated:?}",
                    fixture.name,
                ));
                continue;
            }
        };
        if !runtime.stderr.is_empty() {
            failures.push(format!(
                "{}: unexpected Deno stderr {stderr:?}",
                fixture.name
            ));
        }
        if actual != expected {
            failures.push(format!(
                "{}: expected {}, got {}; source={source:?}; generated={generated:?}; stdout={stdout:?}; stderr={stderr:?}",
                fixture.name,
                expected,
                actual,
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} native failures:\n{}",
        failures.len(),
        failures.join("\n\n")
    );
}

#[test]
fn scoped_let_native_kernel_survives_public_writer() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("locate source root");
    let temp = TempDir::new().expect("create scoped-let transport directory");
    // Compile a Lykn consumer of the actual public kernel writer.
    let compiler_path = root.join("packages/lang/compiler.js");
    let driver_source = format!(
        "(import {} (compile))\n(bind kernel (JSON:parse (Deno:readTextFileSync (get Deno:args 0))))\n(console:log (compile kernel))\n",
        serde_json::to_string(compiler_path.to_str().expect("UTF-8 compiler path")).unwrap()
    );
    let driver = temp.path().join("consumer.lykn");
    let driver_js = temp.path().join("consumer.mjs");
    std::fs::write(&driver, driver_source).expect("write Lykn kernel consumer");
    let compiled = execute(
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .arg("compile")
            .arg(&driver)
            .arg("-o")
            .arg(&driver_js),
    )
    .expect("compile Lykn kernel consumer");
    assert!(
        compiled.status.success(),
        "consumer: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let writer_config = kernel_writer::prepare_public_kernel_writer(&root, temp.path(), &driver_js);

    for (fixture, strip) in LET_FIXTURES.iter().flat_map(|f| [(f, false), (f, true)]) {
        let mut command = Command::new(env!("CARGO_BIN_EXE_lykn"));
        command
            .arg("compile")
            .arg(fixture_path(fixture.name))
            .arg("--kernel-json");
        if strip {
            command.arg("--strip-assertions");
        }
        let kernel = execute(&mut command).expect("native kernel compiler starts");
        assert!(
            kernel.status.success(),
            "{} strip={strip} kernel: {}",
            fixture.name,
            String::from_utf8_lossy(&kernel.stderr)
        );
        let kernel_path = temp.path().join("kernel.json");
        std::fs::write(&kernel_path, &kernel.stdout).expect("write kernel JSON");
        let writer = execute(
            Command::new("deno")
                .current_dir(temp.path())
                .args(["run", "--config"])
                .arg(&writer_config)
                .args([
                    "--frozen",
                    "--cached-only",
                    "--no-prompt",
                    "--no-remote",
                    "--deny-net",
                    "--allow-read",
                ])
                .arg(&driver_js)
                .arg(&kernel_path),
        )
        .expect("public kernel writer starts");
        assert!(
            writer.status.success(),
            "{} strip={strip} writer: {}",
            fixture.name,
            String::from_utf8_lossy(&writer.stderr)
        );
        assert!(
            writer.stderr.is_empty(),
            "{} writer stderr: {}",
            fixture.name,
            String::from_utf8_lossy(&writer.stderr)
        );
        let output = temp.path().join("output.mjs");
        std::fs::write(&output, &writer.stdout).expect("write public writer output");
        let runtime = execute(
            Command::new("deno")
                .args([
                    "run",
                    "--no-config",
                    "--cached-only",
                    "--no-npm",
                    "--no-remote",
                    "--deny-net",
                    "--no-prompt",
                ])
                .arg(&output),
        )
        .expect("public writer output starts");
        let stdout = String::from_utf8_lossy(&runtime.stdout);
        let stderr = String::from_utf8_lossy(&runtime.stderr);
        eprintln!(
            "SCOPED_LET_KERNEL name={} strip={strip} exit={:?} stdout={stdout:?} stderr={stderr:?}",
            fixture.name,
            runtime.status.code()
        );
        assert!(
            runtime.status.success() && stderr.is_empty(),
            "{} strip={strip}: {stderr}\n{}",
            fixture.name,
            String::from_utf8_lossy(&writer.stdout)
        );
        let actual: Value =
            serde_json::from_str(stdout.trim()).expect("kernel writer output is JSON");
        let expected: Value =
            serde_json::from_str(fixture.expected_json).expect("frozen expected JSON");
        assert_eq!(actual, expected, "{} strip={strip}", fixture.name);
    }
}
