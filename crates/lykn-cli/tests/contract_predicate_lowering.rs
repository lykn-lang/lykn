use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};
use tempfile::TempDir;

const OBSERVE: &str = r#"
(func observe
  :args (:string label :function thunk)
  :body
  (try
    (console:log (JSON:stringify (obj :label label :value (thunk))))
    (catch err
      (console:log
        (JSON:stringify
          (obj :label label
            :error (obj :name err:name :message err:message)))))))
"#;

struct Observation {
    label: &'static str,
    expected_value: Option<Value>,
    error_message: Option<&'static str>,
}

struct Fixture {
    name: &'static str,
    source: String,
    observations: Vec<Observation>,
    following_statement_output: Option<&'static str>,
}

fn observation(label: &'static str, expected_value: Value) -> Observation {
    Observation {
        label,
        expected_value: Some(expected_value),
        error_message: None,
    }
}

fn rejected(label: &'static str, expected_message: &'static str) -> Observation {
    Observation {
        label,
        expected_value: None,
        error_message: Some(expected_message),
    }
}

fn fixture(name: &'static str, body: &str, observations: Vec<Observation>) -> Fixture {
    Fixture {
        name,
        source: format!("{OBSERVE}\n{body}"),
        observations,
        following_statement_output: None,
    }
}

fn fixtures() -> Vec<Fixture> {
    let mut nested_value_context = fixture(
        "nested-value-context",
        r#"
(func nested-check
  :args (:any x)
  :pre
    (cond
      ((and (> x 0) (or (= x 42) (= x 43))) (not (!= x 42)))
      (:else false))
  :body x)
(observe "nested-valid" (fn () (nested-check 42)))
(observe "nested-invalid" (fn () (nested-check 43)))
(bind following-statement 99)
(if (= following-statement 99)
  (console:log "following-statement-ok")
  (console:log "following-statement-wrong"))
"#,
        vec![
            observation("nested-valid", json!(42)),
            rejected(
                "nested-invalid",
                "nested-check: pre-condition failed: (cond ((and (> x 0) (or (= x 42) (= x 43))) (not (!= x 42))) (:else false)) — caller blame",
            ),
        ],
    );
    nested_value_context.following_statement_output = Some("following-statement-ok");

    vec![
        fixture(
            "exact-yaml",
            r#"
(func parse-yaml-fixture :args (:string text) :returns :object :pre (= text "answer: 42") :body (obj :answer 42))
(exports parse-yaml-fixture)
(observe "yaml-valid" (fn () (parse-yaml-fixture "answer: 42")))
(observe "yaml-invalid" (fn () (parse-yaml-fixture "answer: 41")))
"#,
            vec![
                observation("yaml-valid", json!({"answer": 42})),
                rejected(
                    "yaml-invalid",
                    "parse-yaml-fixture: pre-condition failed: (= text \"answer: 42\") — caller blame",
                ),
            ],
        ),
        fixture(
            "strict-pre",
            r#"
(func strict-pre :args (:any x) :pre (= x 42) :body x)
(observe "pre-valid" (fn () (strict-pre 42)))
(observe "pre-invalid" (fn () (strict-pre "42")))
"#,
            vec![
                observation("pre-valid", json!(42)),
                rejected(
                    "pre-invalid",
                    "strict-pre: pre-condition failed: (= x 42) — caller blame",
                ),
            ],
        ),
        fixture(
            "strict-post",
            r#"
(func strict-post :args (:any x) :post (= ~ 42) :body x)
(observe "post-valid" (fn () (strict-post 42)))
(observe "post-invalid" (fn () (strict-post "42")))
"#,
            vec![
                observation("post-valid", json!(42)),
                rejected(
                    "post-invalid",
                    "strict-post: post-condition failed: (= ~ 42) — callee blame",
                ),
            ],
        ),
        fixture(
            "multi-clause",
            r#"
(func multi-check
  (:args (:any actual)
   :pre (= actual 42)
   :post (= ~ 42)
   :body actual)
  (:args (:any actual :any expected)
   :pre (= expected 42)
   :post (= ~ 42)
   :body actual))
(observe "multi-arity1-valid" (fn () (multi-check 42)))
(observe "multi-arity1-pre-invalid" (fn () (multi-check "42")))
(observe "multi-arity2-valid" (fn () (multi-check 42 42)))
(observe "multi-arity2-pre-invalid" (fn () (multi-check 41 41)))
(observe "multi-arity2-post-invalid" (fn () (multi-check 41 42)))
"#,
            vec![
                observation("multi-arity1-valid", json!(42)),
                rejected(
                    "multi-arity1-pre-invalid",
                    "multi-check: pre-condition failed: (= actual 42) — caller blame",
                ),
                observation("multi-arity2-valid", json!(42)),
                rejected(
                    "multi-arity2-pre-invalid",
                    "multi-check: pre-condition failed: (= expected 42) — caller blame",
                ),
                rejected(
                    "multi-arity2-post-invalid",
                    "multi-check: post-condition failed: (= ~ 42) — callee blame",
                ),
            ],
        ),
        fixture(
            "generator",
            r#"
(genfunc guarded-sequence
  :args (:any x)
  :yields :any
  :pre (= x 42)
  :body (yield x))
(observe "generator-valid" (fn () (Array:from (guarded-sequence 42))))
(observe "generator-invalid" (fn () (Array:from (guarded-sequence "42"))))
"#,
            vec![
                observation("generator-valid", json!([42])),
                rejected(
                    "generator-invalid",
                    "guarded-sequence: pre-condition failed: (= x 42) — caller blame",
                ),
            ],
        ),
        nested_value_context,
        fixture(
            "resolved-bound-head",
            r#"
(func callback-check
  :args (:function not)
  :pre (not false)
  :body 7)
(observe "bound-negation-valid" (fn () (callback-check (fn (:boolean value) (if value false true)))))
(observe "bound-negation-invalid" (fn () (callback-check (fn (:boolean value) value))))
"#,
            vec![
                observation("bound-negation-valid", json!(7)),
                rejected(
                    "bound-negation-invalid",
                    "callback-check: pre-condition failed: (not false) — caller blame",
                ),
            ],
        ),
    ]
}

fn execute(command: &mut Command) -> Result<Output, String> {
    command
        .output()
        .map_err(|error| format!("failed to start command: {error}"))
}

fn run_fixture(fixture: &Fixture, failures: &mut Vec<String>) {
    let temp = match TempDir::new() {
        Ok(temp) => temp,
        Err(error) => {
            failures.push(format!("{}: create temp directory: {error}", fixture.name));
            return;
        }
    };
    let source_path = temp.path().join("fixture.lykn");
    let output_path = temp.path().join("fixture.js");
    if let Err(error) = std::fs::write(&source_path, &fixture.source) {
        failures.push(format!("{}: write source: {error}", fixture.name));
        return;
    }

    let compile = execute(
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .current_dir(temp.path())
            .arg("compile")
            .arg(&source_path)
            .arg("-o")
            .arg(&output_path),
    );
    let compile = match compile {
        Ok(output) => output,
        Err(error) => {
            failures.push(format!("{}: strict compile {error}", fixture.name));
            return;
        }
    };
    if !compile.status.success() {
        failures.push(format!(
            "{}: strict compile exit {:?}\nstdout: {}\nstderr: {}\n{} observations unrun",
            fixture.name,
            compile.status.code(),
            String::from_utf8_lossy(&compile.stdout),
            String::from_utf8_lossy(&compile.stderr),
            fixture.observations.len(),
        ));
        return;
    }

    let run = execute(
        Command::new("deno")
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
    );
    let run = match run {
        Ok(output) => output,
        Err(error) => {
            failures.push(format!(
                "{}: Deno runtime failed to start: {error}; {} observations unrun",
                fixture.name,
                fixture.observations.len(),
            ));
            return;
        }
    };
    let stdout = String::from_utf8_lossy(&run.stdout);
    let stderr = String::from_utf8_lossy(&run.stderr);
    if !run.status.success() {
        failures.push(format!(
            "{}: Deno exit {:?}\nstdout: {stdout}\nstderr: {stderr}\n{} observations not established",
            fixture.name,
            run.status.code(),
            fixture.observations.len(),
        ));
        return;
    }

    if let Some(marker) = fixture.following_statement_output {
        if !stdout.lines().any(|line| line == marker) {
            failures.push(format!(
                "{}: following statement-position if did not emit {marker:?}; stdout: {stdout}",
                fixture.name
            ));
        }
        if stdout
            .lines()
            .any(|line| line == "following-statement-wrong")
        {
            failures.push(format!(
                "{}: following if selected its wrong branch; stdout: {stdout}",
                fixture.name
            ));
        }
    }
    let records: Vec<Value> = stdout
        .lines()
        .filter(|line| Some(*line) != fixture.following_statement_output)
        .filter_map(|line| match serde_json::from_str(line) {
            Ok(record) => Some(record),
            Err(error) => {
                failures.push(format!(
                    "{}: non-JSON runtime stdout {line:?}: {error}",
                    fixture.name
                ));
                None
            }
        })
        .collect();
    if records.len() != fixture.observations.len() {
        failures.push(format!(
            "{}: expected {} observations, got {}\nstdout: {stdout}\nstderr: {stderr}",
            fixture.name,
            fixture.observations.len(),
            records.len(),
        ));
    }

    for expected in &fixture.observations {
        let Some(record) = records
            .iter()
            .find(|record| record.get("label").and_then(Value::as_str) == Some(expected.label))
        else {
            failures.push(format!(
                "{} / {}: missing runtime observation; stdout: {stdout}",
                fixture.name, expected.label
            ));
            continue;
        };
        if let Some(value) = &expected.expected_value {
            if record.get("value") != Some(value) {
                failures.push(format!(
                    "{} / {}: expected value {value}, got {record}",
                    fixture.name, expected.label
                ));
            }
            if record.get("error").is_some() {
                failures.push(format!(
                    "{} / {}: expected success, got {record}",
                    fixture.name, expected.label
                ));
            }
        } else if let Some(message) = expected.error_message
            && (record.pointer("/error/name") != Some(&json!("Error"))
                || !record
                    .pointer("/error/message")
                    .and_then(Value::as_str)
                    .is_some_and(|actual| actual.contains(message)))
        {
            failures.push(format!(
                "{} / {}: expected runtime Error containing {message:?}, got {record}",
                fixture.name, expected.label
            ));
        }
    }
    eprintln!(
        "OBSERVED {}: {} inputs; exit={:?}; stdout={stdout:?}; stderr={stderr:?}",
        fixture.name,
        fixture.observations.len(),
        run.status.code(),
    );
}

#[test]
fn strict_native_contract_predicates_lower_and_preserve_blame() {
    let fixtures = fixtures();
    assert_eq!(fixtures.len(), 7, "fixed fixture family denominator");
    assert_eq!(
        fixtures
            .iter()
            .map(|fixture| fixture.observations.len())
            .sum::<usize>(),
        17,
        "fixed input observation denominator"
    );

    let mut failures = Vec::new();
    for fixture in &fixtures {
        run_fixture(fixture, &mut failures);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
fn builtin_type_boundary_fixture_passes_checked_and_stripped_native_cli() {
    const DENO_ARGS: &[&str] = &[
        "run",
        "--no-config",
        "--cached-only",
        "--no-npm",
        "--no-remote",
        "--deny-net",
        "--no-prompt",
    ];
    let checked = json!([
        ["symbol:param", "accepted", "string"],
        [
            "symbol:tagged",
            "TypeError",
            "checkSymbol: arg 'value' expected symbol, got object"
        ],
        [
            "symbol:primitive",
            "TypeError",
            "checkSymbol: arg 'value' expected symbol, got number"
        ],
        [
            "symbol:null",
            "TypeError",
            "checkSymbol: arg 'value' expected symbol, got object"
        ],
        ["bigint:param", "accepted", "string"],
        [
            "bigint:tagged",
            "TypeError",
            "checkBigint: arg 'value' expected bigint, got object"
        ],
        [
            "bigint:primitive",
            "TypeError",
            "checkBigint: arg 'value' expected bigint, got number"
        ],
        [
            "bigint:null",
            "TypeError",
            "checkBigint: arg 'value' expected bigint, got object"
        ],
        ["promise:param-shadow", "accepted", "string"],
        [
            "promise:tagged",
            "TypeError",
            "checkPromise: arg 'value' expected promise, got object"
        ],
        [
            "promise:primitive",
            "TypeError",
            "checkPromise: arg 'value' expected promise, got number"
        ],
        [
            "promise:null",
            "TypeError",
            "checkPromise: arg 'value' expected promise, got object"
        ],
        [
            "promise:thenable",
            "TypeError",
            "checkPromise: arg 'value' expected promise, got object"
        ],
        ["symbol:bind", "accepted", "string"],
        [
            "symbol:bind-tagged",
            "TypeError",
            "bind: binding 'checked' expected symbol, got object"
        ],
        ["grouped:bind", "accepted", "string"],
        ["symbol:field", "accepted", "object"],
        ["named:tagged-control", "accepted", "string"],
        ["symbol:return", "accepted", "symbol"],
        [
            "symbol:return-tagged",
            "TypeError",
            "returnSymbol: return value expected symbol, got object"
        ],
        ["bigint:return", "accepted", "bigint"],
        ["promise:return", "accepted", "object"],
        ["promise:async-bind", "accepted", "string"],
        ["symbol:yield", "accepted", "string"],
        ["symbol:yield-tagged", "TypeError"],
        [["symbol:effect-valid", "accepted", "string"], 1],
        [
            [
                "symbol:effect-tagged",
                "TypeError",
                "checkSymbol: arg 'value' expected symbol, got object"
            ],
            0
        ],
        [["bigint:effect-valid", "accepted", "string"], 1],
        [
            [
                "bigint:effect-tagged",
                "TypeError",
                "checkBigint: arg 'value' expected bigint, got object"
            ],
            0
        ],
        [["promise:effect-valid", "accepted", "string"], 1],
        [
            [
                "promise:effect-tagged",
                "TypeError",
                "checkPromise: arg 'value' expected promise, got object"
            ],
            0
        ],
    ]);
    let mut stripped = checked.clone();
    *stripped.as_array_mut().unwrap() = vec![
        json!(["symbol:param", "accepted", "string"]),
        json!(["symbol:tagged", "accepted", "string"]),
        json!(["symbol:primitive", "accepted", "string"]),
        json!(["symbol:null", "accepted", "string"]),
        json!(["bigint:param", "accepted", "string"]),
        json!(["bigint:tagged", "accepted", "string"]),
        json!(["bigint:primitive", "accepted", "string"]),
        json!(["bigint:null", "accepted", "string"]),
        json!(["promise:param-shadow", "accepted", "string"]),
        json!(["promise:tagged", "accepted", "string"]),
        json!(["promise:primitive", "accepted", "string"]),
        json!(["promise:null", "accepted", "string"]),
        json!(["promise:thenable", "accepted", "string"]),
        json!(["symbol:bind", "accepted", "string"]),
        json!(["symbol:bind-tagged", "accepted", "string"]),
        json!(["grouped:bind", "accepted", "string"]),
        json!(["symbol:field", "accepted", "object"]),
        json!(["named:tagged-control", "accepted", "string"]),
        json!(["symbol:return", "accepted", "symbol"]),
        json!(["symbol:return-tagged", "accepted", "object"]),
        json!(["bigint:return", "accepted", "bigint"]),
        json!(["promise:return", "accepted", "object"]),
        json!(["promise:async-bind", "accepted", "string"]),
        json!(["symbol:yield", "accepted", "string"]),
        json!(["symbol:yield-tagged", "accepted"]),
        json!([["symbol:effect-valid", "accepted", "string"], 1]),
        json!([["symbol:effect-tagged", "accepted", "string"], 1]),
        json!([["bigint:effect-valid", "accepted", "string"], 1]),
        json!([["bigint:effect-tagged", "accepted", "string"], 1]),
        json!([["promise:effect-valid", "accepted", "string"], 1]),
        json!([["promise:effect-tagged", "accepted", "string"], 1]),
    ];
    assert_eq!(checked.as_array().unwrap().len(), 31);
    assert_eq!(stripped.as_array().unwrap().len(), 31);

    let source_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../test/fixtures/builtin-type-boundaries.lykn");
    for (name, strip_assertions, expected) in
        [("checked", false, checked), ("stripped", true, stripped)]
    {
        let temp = TempDir::new().expect("create typed boundary CLI fixture");
        let output_path = temp.path().join("builtin-type-boundaries.js");
        let mut compile = Command::new(env!("CARGO_BIN_EXE_lykn"));
        compile.current_dir(temp.path()).arg("compile");
        if strip_assertions {
            compile.arg("--strip-assertions");
        }
        let compiled = execute(compile.arg(&source_path).arg("-o").arg(&output_path))
            .unwrap_or_else(|error| panic!("{name} native compile did not start: {error}"));
        assert_eq!(
            compiled.status.code(),
            Some(0),
            "{name} native compile failed: {}",
            String::from_utf8_lossy(&compiled.stderr)
        );

        let run = execute(
            Command::new("deno")
                .current_dir(temp.path())
                .args(DENO_ARGS)
                .arg(&output_path),
        )
        .unwrap_or_else(|error| panic!("{name} Deno runtime did not start: {error}"));
        assert_eq!(
            run.status.code(),
            Some(0),
            "{name} Deno runtime failed: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert!(
            run.stderr.is_empty(),
            "{name} Deno stderr: {:?}",
            run.stderr
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&run.stdout).unwrap(),
            expected,
            "{name} runtime"
        );
    }
}

#[test]
fn named_synchronous_generator_two_selection_witness_preserves_resume_boundary() {
    const DENO_ARGS: &[&str] = &[
        "run",
        "--no-config",
        "--cached-only",
        "--no-npm",
        "--no-remote",
        "--deny-net",
        "--no-prompt",
    ];
    const CHECKED: &str = concat!(
        "[\"valid\",[\"iterator\",\"next-1\",\"select-left\",\"read-left\",\"next-2\",\"select-right\",\"read-right\",\"close\"],\"alpha\",\"beta\",[\"iterator\",\"next-1\",\"select-left\",\"read-left\",\"next-2\",\"select-right\",\"read-right\",\"close\",\"body\"]]\n",
        "[\"bad-left\",\"TypeError\",[\"iterator\",\"next-1\",\"select-left\",\"next-2\",\"select-right\",\"read-right\",\"close\"]]\n",
        "[\"bad-right\",\"TypeError\",[\"iterator\",\"next-1\",\"select-left\",\"read-left\",\"next-2\",\"select-right\",\"close\"]]\n",
    );
    const STRIPPED: &str = concat!(
        "[\"valid\",[\"iterator\",\"next-1\",\"select-left\",\"read-left\",\"next-2\",\"select-right\",\"read-right\",\"close\"],\"alpha\",\"beta\",[\"iterator\",\"next-1\",\"select-left\",\"read-left\",\"next-2\",\"select-right\",\"read-right\",\"close\",\"body\"]]\n",
        "[\"bad-left\",[\"iterator\",\"next-1\",\"select-left\",\"next-2\",\"select-right\",\"read-right\",\"close\"],null,\"beta\",[\"iterator\",\"next-1\",\"select-left\",\"next-2\",\"select-right\",\"read-right\",\"close\",\"body\"]]\n",
        "[\"bad-right\",[\"iterator\",\"next-1\",\"select-left\",\"read-left\",\"next-2\",\"select-right\",\"close\"],\"alpha\",null,[\"iterator\",\"next-1\",\"select-left\",\"read-left\",\"next-2\",\"select-right\",\"close\",\"body\"]]\n",
    );
    let source_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/two-selections-one-iterator.lykn");

    for (name, strip_assertions, expected) in
        [("checked", false, CHECKED), ("stripped", true, STRIPPED)]
    {
        let temp = TempDir::new().expect("create two-selection generator fixture");
        let output_path = temp.path().join("two-selections-one-iterator.js");
        let mut compile = Command::new(env!("CARGO_BIN_EXE_lykn"));
        compile.current_dir(temp.path()).arg("compile");
        if strip_assertions {
            compile.arg("--strip-assertions");
        }
        let compiled = execute(compile.arg(&source_path).arg("-o").arg(&output_path))
            .unwrap_or_else(|error| panic!("{name} native compile did not start: {error}"));
        assert_eq!(
            compiled.status.code(),
            Some(0),
            "{name} native compile failed: {}",
            String::from_utf8_lossy(&compiled.stderr)
        );

        let run = execute(
            Command::new("deno")
                .current_dir(temp.path())
                .args(DENO_ARGS)
                .arg(&output_path),
        )
        .unwrap_or_else(|error| panic!("{name} Deno runtime did not start: {error}"));
        assert_eq!(
            run.status.code(),
            Some(0),
            "{name} Deno runtime failed: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert!(
            run.stderr.is_empty(),
            "{name} Deno stderr: {:?}",
            run.stderr
        );
        assert_eq!(
            String::from_utf8_lossy(&run.stdout),
            expected,
            "{name} runtime"
        );
    }
}

#[test]
fn nested_clause_boundary_fixture_preserves_selection_order_and_stripping() {
    const DENO_ARGS: &[&str] = &[
        "run",
        "--no-config",
        "--cached-only",
        "--no-npm",
        "--no-remote",
        "--deny-net",
        "--no-prompt",
    ];
    let checked = json!([
        {"label":"selected-valid","value":["seed","seed",4,5,"seed"],"events":["get:user","get:contact","default:name","get:_","get:_","default:after","body"]},
        {"label":"selected-wrong","error":{"name":"TypeError","message":"selectedWrong: arg 'target' expected object, got string","same":false},"events":["get:user","get:target","default:name","default:discard","default:after"]},
        {"label":"repeated-selector","value":["one","two"],"events":["get:contact","get:contact","body"]},
        {"label":"throwing-getter","error":{"name":"Error","message":"nested-getter-sentinel","same":true},"events":["get:user"]},
        {"label":"tdz-selector","error":{"name":"ReferenceError","message":"Cannot access 'later' before initialization","same":false},"events":[]},
        {"label":"descendant-before-parent","error":{"name":"TypeError","message":"descendantBeforeParent: arg 'score' expected number, got undefined","same":false},"events":["get:descendant"]},
        {"label":"unaffected-clause","value":"fallback","events":[]},
        {"label":"iterator-subtree","value":["leaf-value",1,2],"events":["leaf:get","iterator:start","iterator:next:1","iterator:next:2","iterator:close","iterator:body"]},
        {"label":"iterator-before-throwing-leaf","error":{"name":"Error","message":"iterator leaf failure","same":true},"events":["leaf:throw"]}
    ]);
    let stripped = json!([
        {"label":"selected-valid","value":["seed","seed",4,5,"seed"],"events":["get:user","get:contact","default:name","get:_","get:_","default:after","body"]},
        {"label":"selected-wrong","value":["wrong-seed","wrong-seed",6,7,"wrong-seed"],"events":["get:user","get:target","default:name","default:discard","default:after","body"]},
        {"label":"repeated-selector","value":["one","two"],"events":["get:contact","get:contact","body"]},
        {"label":"throwing-getter","error":{"name":"Error","message":"nested-getter-sentinel","same":true},"events":["get:user"]},
        {"label":"tdz-selector","error":{"name":"ReferenceError","message":"Cannot access 'later' before initialization","same":false},"events":[]},
        {"label":"descendant-before-parent","value":["descendant",null],"events":["get:descendant","descendant-body"]},
        {"label":"unaffected-clause","value":"fallback","events":[]},
        {"label":"iterator-subtree","value":["leaf-value",1,2],"events":["leaf:get","iterator:start","iterator:next:1","iterator:next:2","iterator:close","iterator:body"]},
        {"label":"iterator-before-throwing-leaf","error":{"name":"Error","message":"iterator leaf failure","same":true},"events":["leaf:throw"]}
    ]);
    assert_eq!(checked.as_array().unwrap().len(), 9);
    assert_eq!(stripped.as_array().unwrap().len(), 9);

    let source_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../test/fixtures/nested-clause-boundaries.lykn");
    for (name, strip_assertions, expected) in
        [("checked", false, checked), ("stripped", true, stripped)]
    {
        let temp = TempDir::new().expect("create nested clause boundary fixture");
        let output_path = temp.path().join("nested-clause-boundaries.js");
        let mut compile = Command::new(env!("CARGO_BIN_EXE_lykn"));
        compile.current_dir(temp.path()).arg("compile");
        if strip_assertions {
            compile.arg("--strip-assertions");
        }
        let compiled = execute(compile.arg(&source_path).arg("-o").arg(&output_path))
            .unwrap_or_else(|error| panic!("{name} native compile did not start: {error}"));
        assert_eq!(
            compiled.status.code(),
            Some(0),
            "{name} native compile failed: {}",
            String::from_utf8_lossy(&compiled.stderr)
        );

        let run = execute(
            Command::new("deno")
                .current_dir(temp.path())
                .args(DENO_ARGS)
                .arg(&output_path),
        )
        .unwrap_or_else(|error| panic!("{name} Deno runtime did not start: {error}"));
        assert_eq!(
            run.status.code(),
            Some(0),
            "{name} Deno runtime failed: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert!(
            run.stderr.is_empty(),
            "{name} Deno stderr: {:?}",
            run.stderr
        );
        let records = String::from_utf8_lossy(&run.stdout)
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).expect("parse observation record"))
            .collect::<Vec<_>>();
        assert_eq!(
            Value::Array(records),
            expected,
            "{name} nested clause runtime"
        );
    }
}

#[test]
fn ordinary_formal_boundary_fixture_preserves_staging_and_stripping() {
    const DENO_ARGS: &[&str] = &[
        "run",
        "--no-config",
        "--cached-only",
        "--no-npm",
        "--no-remote",
        "--deny-net",
        "--no-prompt",
    ];
    let checked = json!([
        [
            "method",
            [
                "receiver",
                [23, ["Ada!", 23, "outer"], 30, "body", ["x", "y"], 4]
            ],
            ["get:contact", "leaf-default", "later-default", "pre"]
        ],
        [
            "constructed",
            [[23, ["Ada!", 23, "outer"], 30, "body", [], 1], true],
            ["get:contact", "leaf-default", "later-default", "pre"]
        ],
        ["fn", "Ada", ["get:contact", "fn-default", "fn-body"]],
        ["throwing", "Error", "selector", true, ["get:throwing"]],
        [
            "invalid-leaf",
            "TypeError",
            "readContact: arg 'copied' expected number, got string",
            false,
            ["get:invalid-leaf", "leaf-default", "later-default"]
        ],
        [
            "invalid-parent",
            "TypeError",
            "anonymous: arg 'contact' expected object, got string",
            false,
            ["fn-default"]
        ],
        [1, 1]
    ]);
    let stripped = json!([
        [
            "method",
            [
                "receiver",
                [23, ["Ada!", 23, "outer"], 30, "body", ["x", "y"], 4]
            ],
            ["get:contact", "leaf-default", "later-default"]
        ],
        [
            "constructed",
            [[23, ["Ada!", 23, "outer"], 30, "body", [], 1], true],
            ["get:contact", "leaf-default", "later-default"]
        ],
        ["fn", "Ada", ["get:contact", "fn-default", "fn-body"]],
        ["throwing", "Error", "selector", true, ["get:throwing"]],
        [
            "invalid-leaf",
            "TypeError",
            "Cannot read properties of undefined (reading 'marker')",
            false,
            ["get:invalid-leaf", "leaf-default", "later-default"]
        ],
        ["invalid-parent", null, ["fn-default", "fn-body"]],
        [1, 1]
    ]);
    assert_eq!(checked.as_array().unwrap().len(), 7);
    assert_eq!(stripped.as_array().unwrap().len(), 7);

    let source_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../test/fixtures/ordinary-formal-boundaries.lykn");
    for (name, strip_assertions, expected) in
        [("checked", false, checked), ("stripped", true, stripped)]
    {
        let temp = TempDir::new().expect("create ordinary formal boundary fixture");
        let output_path = temp.path().join("ordinary-formal-boundaries.js");
        let mut compile = Command::new(env!("CARGO_BIN_EXE_lykn"));
        compile.current_dir(temp.path()).arg("compile");
        if strip_assertions {
            compile.arg("--strip-assertions");
        }
        let compiled = execute(compile.arg(&source_path).arg("-o").arg(&output_path))
            .unwrap_or_else(|error| panic!("{name} native compile did not start: {error}"));
        assert_eq!(
            compiled.status.code(),
            Some(0),
            "{name} native compile failed: {}",
            String::from_utf8_lossy(&compiled.stderr)
        );

        let run = execute(
            Command::new("deno")
                .current_dir(temp.path())
                .args(DENO_ARGS)
                .arg(&output_path),
        )
        .unwrap_or_else(|error| panic!("{name} Deno runtime did not start: {error}"));
        assert_eq!(
            run.status.code(),
            Some(0),
            "{name} Deno runtime failed: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert!(
            run.stderr.is_empty(),
            "{name} Deno stderr: {:?}",
            run.stderr
        );
        let records = String::from_utf8_lossy(&run.stdout)
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).expect("parse observation record"))
            .collect::<Vec<_>>();
        assert_eq!(Value::Array(records), expected, "{name} ordinary runtime");
    }
}

#[test]
fn async_nested_formal_stages_without_moving_await() {
    const SOURCE: &str = r#"
(bind async-probe
  (async
    (func async-probe
      :args ((object (alias :object contact (object :number value))))
      :body (await (Promise:resolve value)))))
(console:log (await (async-probe (obj :contact (obj :value 3)))))
"#;
    const DENO_ARGS: &[&str] = &[
        "run",
        "--no-config",
        "--cached-only",
        "--no-npm",
        "--no-remote",
        "--deny-net",
        "--no-prompt",
    ];
    let temp = TempDir::new().expect("create async parameter control");
    let source_path = temp.path().join("async-control.lykn");
    let output_path = temp.path().join("async-control.js");
    std::fs::write(&source_path, SOURCE).expect("write Lykn async control");
    let compiled = execute(
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .current_dir(temp.path())
            .arg("compile")
            .arg(&source_path)
            .arg("-o")
            .arg(&output_path),
    )
    .expect("async native compile starts");
    assert_eq!(
        compiled.status.code(),
        Some(0),
        "async native compile failed: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let javascript = std::fs::read_to_string(&output_path).expect("read async JavaScript");
    assert!(
        javascript.contains("async function asyncProbe(raw_arg")
            && javascript.contains("return await Promise.resolve(value)"),
        "async callable should stage formals while retaining its await body:\n{javascript}"
    );
    let run = execute(
        Command::new("deno")
            .current_dir(temp.path())
            .args(DENO_ARGS)
            .arg(&output_path),
    )
    .expect("async Deno runtime starts");
    assert_eq!(
        run.status.code(),
        Some(0),
        "async Deno runtime failed: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&run.stdout), "3\n");
}

#[test]
fn ordinary_staging_keeps_adjacent_array_iterator_order() {
    const SOURCE: &str = r#"
(bind events (array))
(bind contact (obj))
(bind iterable (obj))
(Object:define-property iterable Symbol:iterator
  (obj :value (fn ()
    (events:push "open")
    (obj :next (fn () (events:push "next") (obj :value 1 :done false))
         :return (fn () (events:push "close") (obj :done true))))))
(func project
  :args ((object (alias :object contact (object :number value)))
         (array :any item))
  :body (events:push "body") (array value item))
(bind input (obj :contact (obj :value "wrong")))
(try (project input iterable)
  (catch err (console:log (JSON:stringify (array err:name events)))))
"#;
    const DENO_ARGS: &[&str] = &[
        "run",
        "--no-config",
        "--cached-only",
        "--no-npm",
        "--no-remote",
        "--deny-net",
        "--no-prompt",
    ];
    let temp = TempDir::new().expect("create adjacent iterator control");
    let source_path = temp.path().join("adjacent-iterator.lykn");
    let output_path = temp.path().join("adjacent-iterator.js");
    std::fs::write(&source_path, SOURCE).expect("write Lykn iterator control");
    let compiled = execute(
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .current_dir(temp.path())
            .arg("compile")
            .arg(&source_path)
            .arg("-o")
            .arg(&output_path),
    )
    .expect("native iterator control compile starts");
    assert_eq!(
        compiled.status.code(),
        Some(0),
        "native iterator control compile failed: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let javascript = std::fs::read_to_string(&output_path).expect("read iterator JavaScript");
    assert!(
        javascript.contains("function project(raw_arg")
            && javascript.contains("let {contact: typed_selector")
            && javascript.contains("let [item] = raw_arg"),
        "object projection may stage beside an unchanged array iterator pattern:\n{javascript}"
    );
    let run = execute(
        Command::new("deno")
            .current_dir(temp.path())
            .args(DENO_ARGS)
            .arg(&output_path),
    )
    .expect("native iterator control runtime starts");
    assert_eq!(
        run.status.code(),
        Some(0),
        "native iterator control runtime failed: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "[\"TypeError\",[\"open\",\"next\",\"close\"]]\n"
    );
}

#[test]
fn async_formal_boundary_fixture_preserves_promise_order_and_stripping() {
    const DENO_ARGS: &[&str] = &[
        "run",
        "--no-config",
        "--cached-only",
        "--no-npm",
        "--no-remote",
        "--deny-net",
        "--no-prompt",
    ];
    let checked = json!([
        [
            "method",
            [
                ["Ada!", "outer"],
                "body",
                ["extra"],
                3,
                "receiver",
                "receiver"
            ],
            [
                "get",
                "leaf-default",
                "later-default",
                "pre",
                "nested",
                "before-await",
                "after-call",
                "after-await",
                "tick-1",
                "then-call",
                "tick-2",
                "settled"
            ],
            1
        ],
        ["fn", "anon", ["fn-body", "after-fn"], 1],
        ["selector", "Error", true, ["throw-get", "returned-promise"]],
        [
            "guard",
            "TypeError",
            false,
            ["leaf-default", "later-default", "returned-promise"]
        ],
        ["held", [7, "hoisted", "outer-held"]]
    ]);
    let stripped = json!([
        [
            "method",
            [
                ["Ada!", "outer"],
                "body",
                ["extra"],
                3,
                "receiver",
                "receiver"
            ],
            [
                "get",
                "leaf-default",
                "later-default",
                "nested",
                "before-await",
                "after-call",
                "after-await",
                "tick-1",
                "then-call",
                "tick-2",
                "settled"
            ],
            1
        ],
        ["fn", "anon", ["fn-body", "after-fn"], 1],
        ["selector", "Error", true, ["throw-get", "returned-promise"]],
        [
            "guard",
            "fulfilled",
            [
                "leaf-default",
                "later-default",
                "nested",
                "before-await",
                "returned-promise",
                "after-await",
                "then-call"
            ]
        ],
        ["held", [7, "hoisted", "outer-held"]]
    ]);
    let source_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/async-formal-boundaries.lykn");
    for (name, strip_assertions, expected) in
        [("checked", false, checked), ("stripped", true, stripped)]
    {
        let temp = TempDir::new().expect("create async formal boundary run");
        let output_path = temp.path().join("async-formal-boundaries.js");
        let mut compile = Command::new(env!("CARGO_BIN_EXE_lykn"));
        compile.current_dir(temp.path()).arg("compile");
        if strip_assertions {
            compile.arg("--strip-assertions");
        }
        let compiled = execute(compile.arg(&source_path).arg("-o").arg(&output_path))
            .unwrap_or_else(|error| panic!("{name} async compile did not start: {error}"));
        assert_eq!(
            compiled.status.code(),
            Some(0),
            "{name} async compile failed: {}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        let javascript = std::fs::read_to_string(&output_path).expect("read async JavaScript");
        if strip_assertions {
            assert!(
                javascript
                    .contains("const inspect = async function inspect({contact: {name = mark")
                    && javascript.contains("const held = async function held({kept: {value}}"),
                "stripped async callables should retain the original formal path:\n{javascript}"
            );
        } else {
            assert!(
                javascript.contains("const inspect = async function inspect(raw_arg")
                    && javascript.contains("const readName = async (raw_arg")
                    && javascript.contains("const held = async function held(raw_arg")
                    && javascript.contains("let heldScope = undefined;"),
                "eligible async functions should keep body hoists inside the original async callable:\n{javascript}"
            );
        }
        let run = execute(
            Command::new("deno")
                .current_dir(temp.path())
                .args(DENO_ARGS)
                .arg(&output_path),
        )
        .unwrap_or_else(|error| panic!("{name} async runtime did not start: {error}"));
        assert_eq!(
            run.status.code(),
            Some(0),
            "{name} async runtime failed: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert!(
            run.stderr.is_empty(),
            "{name} async Deno stderr: {:?}",
            run.stderr
        );
        let records = String::from_utf8_lossy(&run.stdout)
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).expect("parse async observation"))
            .collect::<Vec<_>>();
        assert_eq!(Value::Array(records), expected, "{name} async runtime");
    }
}

#[test]
fn async_formal_await_and_directive_controls_keep_original_admission() {
    const DENO_ARGS: &[&str] = &[
        "run",
        "--no-config",
        "--cached-only",
        "--no-npm",
        "--no-remote",
        "--deny-net",
        "--no-prompt",
    ];
    let fixture_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test/fixtures");
    let controls = [
        (
            "await-default",
            fixture_root.join("async-await-default-control.lykn"),
            None,
        ),
        (
            "nested-async-default",
            fixture_root.join("async-nested-default-control.lykn"),
            Some("[\"Ada\",7]\n"),
        ),
    ];
    for (name, source_path, expected_stdout) in controls {
        let temp = TempDir::new().expect("create async formal admission control");
        let output_path = temp.path().join("async-formal-control.js");
        let compiled = execute(
            Command::new(env!("CARGO_BIN_EXE_lykn"))
                .current_dir(temp.path())
                .arg("compile")
                .arg(source_path)
                .arg("-o")
                .arg(&output_path),
        )
        .unwrap_or_else(|error| panic!("{name} native compile did not start: {error}"));
        assert_eq!(
            compiled.status.code(),
            Some(0),
            "{name} native compile failed: {}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        let javascript =
            std::fs::read_to_string(&output_path).expect("read async admission-control JS");
        let run = execute(
            Command::new("deno")
                .current_dir(temp.path())
                .args(DENO_ARGS)
                .arg(&output_path),
        )
        .unwrap_or_else(|error| panic!("{name} runtime did not start: {error}"));
        match expected_stdout {
            Some(expected) => {
                assert_eq!(run.status.code(), Some(0), "{name}: {:?}", run.stderr);
                assert_eq!(String::from_utf8_lossy(&run.stdout), expected);
                assert!(run.stderr.is_empty(), "{name}: {:?}", run.stderr);
                assert!(
                    javascript.contains("async function valid(raw_arg"),
                    "a nested async default should not hold its enclosing callable:\n{javascript}"
                );
            }
            None => {
                assert_ne!(
                    run.status.code(),
                    Some(0),
                    "{name} should retain SyntaxError"
                );
                assert!(run.stdout.is_empty(), "{name}: {:?}", run.stdout);
                assert!(
                    String::from_utf8_lossy(&run.stderr).contains("SyntaxError"),
                    "{name} should fail with SyntaxError: {:?}",
                    run.stderr
                );
                assert!(
                    javascript.contains("async function invalid({contact: {name}}")
                        && javascript.contains("later = await Promise.resolve(7)"),
                    "a direct formal await should retain the old signature path:\n{javascript}"
                );
            }
        }
    }

    const OBJECT_KEY_SOURCE: &str = r#"
(bind contact (obj))
(bind key-probe
  (async
    (func key-probe
      :args ((object (alias :object contact (object :any value)))
             (default :object metadata (object (await 5))))
      :body (get metadata :await))))
(console:log (await (key-probe (obj :contact (obj :value 1)))))
"#;
    let temp = TempDir::new().expect("create await-key control");
    let source_path = temp.path().join("await-key.lykn");
    let output_path = temp.path().join("await-key.js");
    std::fs::write(&source_path, OBJECT_KEY_SOURCE).expect("write await-key Lykn source");
    let compiled = execute(
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .current_dir(temp.path())
            .arg("compile")
            .arg(&source_path)
            .arg("-o")
            .arg(&output_path),
    )
    .expect("await-key native compile starts");
    assert_eq!(
        compiled.status.code(),
        Some(0),
        "await-key compile failed: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let javascript = std::fs::read_to_string(&output_path).expect("read await-key JavaScript");
    assert!(
        javascript.contains("async function keyProbe(raw_arg"),
        "a static object key named await should not suppress staging:\n{javascript}"
    );
    let run = execute(
        Command::new("deno")
            .current_dir(temp.path())
            .args(DENO_ARGS)
            .arg(&output_path),
    )
    .expect("await-key runtime starts");
    assert_eq!(
        run.status.code(),
        Some(0),
        "await-key runtime failed: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&run.stdout), "5\n");

    const STRICT_SOURCE: &str = r#"
(bind contact (obj))
(bind strict-probe
  (async
    (func strict-probe
      :args ((object (alias :object contact (object :any value))))
      :body "use strict"
            (await (Promise:resolve value)))))
(console:log (await (strict-probe (obj :contact (obj :value 1)))))
"#;
    for (name, strip_assertions) in [("checked", false), ("stripped", true)] {
        let temp = TempDir::new().expect("create strict directive admission control");
        let source_path = temp.path().join("strict-directive.lykn");
        let output_path = temp.path().join("strict-directive.js");
        std::fs::write(&source_path, STRICT_SOURCE).expect("write strict Lykn control");
        let mut compile = Command::new(env!("CARGO_BIN_EXE_lykn"));
        compile.current_dir(temp.path()).arg("compile");
        if strip_assertions {
            compile.arg("--strip-assertions");
        }
        let compiled = execute(compile.arg(&source_path).arg("-o").arg(&output_path))
            .expect("strict directive native compile starts");
        assert_eq!(
            compiled.status.code(),
            Some(0),
            "{name} strict directive compile failed: {}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        let javascript = std::fs::read_to_string(&output_path).expect("read strict JavaScript");
        assert!(
            javascript.contains("async function strictProbe({contact: {value}})")
                && javascript.contains("\"use strict\";"),
            "{name} strict callable should retain its original non-simple formal:\n{javascript}"
        );
        let run = execute(
            Command::new("deno")
                .current_dir(temp.path())
                .args(DENO_ARGS)
                .arg(&output_path),
        )
        .expect("strict directive runtime starts");
        assert_ne!(
            run.status.code(),
            Some(0),
            "{name} strict directive should remain a SyntaxError"
        );
        assert!(run.stdout.is_empty());
        assert!(String::from_utf8_lossy(&run.stderr).contains("SyntaxError"));
    }
}

#[test]
fn async_direct_body_function_declaration_stays_inside_original_async_callable() {
    const SOURCE: &str = r#"
(bind contact (obj))
(bind inspect
  (async
    (func inspect
      :args ((object (alias :object contact (object :number value))))
      :body
      (func helper :args (:number input) :body input)
      (await (Promise:resolve (helper value))))))
(console:log (await (inspect (obj :contact (obj :value 7)))))
"#;
    const DENO_ARGS: &[&str] = &[
        "run",
        "--no-config",
        "--cached-only",
        "--no-npm",
        "--no-remote",
        "--deny-net",
        "--no-prompt",
    ];
    let temp = TempDir::new().expect("create async function-hoist control");
    let source_path = temp.path().join("async-function-hoist.lykn");
    let output_path = temp.path().join("async-function-hoist.js");
    std::fs::write(&source_path, SOURCE).expect("write async function-hoist Lykn source");
    let compiled = execute(
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .current_dir(temp.path())
            .arg("compile")
            .arg(&source_path)
            .arg("-o")
            .arg(&output_path),
    )
    .expect("native async function-hoist compile starts");
    assert_eq!(
        compiled.status.code(),
        Some(0),
        "async function-hoist compile failed: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let javascript = std::fs::read_to_string(&output_path).expect("read async function-hoist JS");
    assert!(
        javascript.contains("const inspect = async function inspect(raw_arg")
            && javascript.contains("function helper")
            && javascript.contains("await Promise.resolve"),
        "an own direct body function declaration should remain inside the staged async callable:\n{javascript}"
    );
    let run = execute(
        Command::new("deno")
            .current_dir(temp.path())
            .args(DENO_ARGS)
            .arg(&output_path),
    )
    .expect("async function-hoist runtime starts");
    assert_eq!(
        run.status.code(),
        Some(0),
        "async function-hoist runtime failed: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&run.stdout), "7\n");
    assert!(run.stderr.is_empty());
}

#[test]
fn async_body_hoist_witnesses_keep_parameter_and_body_bindings_distinct() {
    const DENO_ARGS: &[&str] = &[
        "run",
        "--no-config",
        "--cached-only",
        "--no-npm",
        "--no-remote",
        "--deny-net",
        "--no-prompt",
    ];
    let fixture_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let cases = [
        (
            "baseline",
            "async-formal-hoist-baseline.lykn",
            Some(
                r#"[["parameter","undefined","parameter"],["body-item","inner",["parameter","outer","outside-helper"],"body-item"]]"#,
            ),
            None,
        ),
        (
            "overlap",
            "async-formal-hoist-overlap.lykn",
            Some(r#"[["parameter","hoisted","item"],"parameter","hoisted"]"#),
            None,
        ),
        (
            "function-var",
            "async-formal-hoist-function-var.lykn",
            Some(r#"[["hoisted","item"],"hoisted","overwritten","parameter"]"#),
            None,
        ),
        (
            "guard",
            "async-formal-hoist-guard.lykn",
            Some(r#"["returned","TypeError"]"#),
            None,
        ),
        (
            "catch-var",
            "async-formal-hoist-catch-var.lykn",
            Some(r#"["parameter","caught","inside","undefined"]"#),
            None,
        ),
        (
            "typed-function",
            "async-formal-hoist-typed-function.lykn",
            Some("TypeError inspect: arg 'item' expected string, got function"),
            None,
        ),
        (
            "sibling-shadow",
            "async-formal-hoist-sibling-shadow.lykn",
            Some(r#"["parameter","var"]"#),
            None,
        ),
        (
            "conflict",
            "async-formal-hoist-conflict.lykn",
            None,
            Some("Identifier 'conflict' has already been declared"),
        ),
        (
            "loop-conflict",
            "async-formal-hoist-loop-conflict.lykn",
            None,
            Some("Identifier 'item' has already been declared"),
        ),
        (
            "var-expression",
            "async-formal-hoist-var-expression.lykn",
            None,
            Some("Expression expected"),
        ),
        (
            "duplicate",
            "async-formal-hoist-duplicate.lykn",
            Some(r#"["parameter","last","last"]"#),
            None,
        ),
        (
            "catch-scalar-pattern-loop",
            "async-formal-catch-scalar-pattern-loop.lykn",
            Some(
                r#"[["entry","parameter","parameter"],["bare","initial"],["pattern","pattern",7],["catch-exit","loop-init","parameter"],["body-exit","parameter",7,"parameter"]]"#,
            ),
            None,
        ),
        (
            "duplicate-function-kinds",
            "async-formal-duplicate-function-kinds.lykn",
            Some(r#"[["last","choose","parameter"],"last","parameter","[object AsyncFunction]"]"#),
            None,
        ),
        (
            "catch-pattern-conflict",
            "async-formal-catch-pattern-conflict.lykn",
            None,
            Some("SyntaxError"),
        ),
        (
            "duplicate-invalid-earlier",
            "async-formal-duplicate-function-invalid-earlier.lykn",
            None,
            Some("SyntaxError"),
        ),
        (
            "catch-and-function",
            "async-formal-catch-and-function.lykn",
            Some(
                r#"[["hoist","winner","parameter"],["inside","written","parameter"],["after","winner","parameter"]]"#,
            ),
            None,
        ),
        (
            "distinct-function-runtime-names",
            "async-formal-distinct-function-runtime-names.lykn",
            Some(
                r#"[["last-dashed","camel","argument"],"last-dashed","camel","chooseOne","chooseOne__lyknName0"]"#,
            ),
            None,
        ),
        (
            "duplicate-var-runtime-name",
            "async-formal-duplicate-var-runtime-name.lykn",
            Some(
                r#"[["last-dashed","chooseOne",null,"argument"],"last-dashed","chooseOne","set"]"#,
            ),
            None,
        ),
        (
            "catch-var-runtime-name",
            "async-formal-catch-var-runtime-name.lykn",
            Some(r#"[["dashed","chooseOne",null,"argument","set"],"dashed","chooseOne",null]"#),
            None,
        ),
        (
            "patterns-and-loop",
            "async-formal-hoist-patterns-and-loop.lykn",
            Some(
                r#"["body",4,5,6,[],2,2,2,"parameter",[["parameter","undefined","undefined"],"source","property-default","array-default","init","test"]]"#,
            ),
            None,
        ),
        (
            "for-pattern",
            "async-formal-hoist-for-pattern.lykn",
            Some(r#"["from-loop",2,2,2,"parameter"]"#),
            None,
        ),
        (
            "elision-rest",
            "async-formal-hoist-elision-rest.lykn",
            Some(r#"[5,6,[8,9]]"#),
            None,
        ),
        (
            "for-header-in",
            "async-formal-hoist-for-header-in.lykn",
            Some(r#"["parameter",true]"#),
            None,
        ),
        (
            "nested-header-in",
            "async-formal-hoist-nested-header-in.lykn",
            Some(r#"["parameter",true]"#),
            None,
        ),
        (
            "arrow-header-in",
            "async-formal-hoist-arrow-header-in.lykn",
            Some(r#"["parameter",true]"#),
            None,
        ),
        (
            "no-init-pattern",
            "async-formal-hoist-no-init-pattern.lykn",
            None,
            Some("SyntaxError"),
        ),
        (
            "pattern-collision",
            "async-formal-hoist-pattern-collision.lykn",
            None,
            Some("already been declared"),
        ),
        (
            "nested-init-var",
            "async-formal-hoist-nested-init-var.lykn",
            None,
            Some("SyntaxError"),
        ),
    ];

    for (name, fixture, expected_stdout, expected_stderr) in cases {
        for strip_assertions in [false, true] {
            if strip_assertions
                && !matches!(
                    name,
                    "catch-var"
                        | "duplicate"
                        | "catch-scalar-pattern-loop"
                        | "duplicate-function-kinds"
                        | "catch-pattern-conflict"
                        | "duplicate-invalid-earlier"
                        | "catch-and-function"
                        | "distinct-function-runtime-names"
                        | "duplicate-var-runtime-name"
                        | "catch-var-runtime-name"
                )
            {
                continue;
            }
            let temp = TempDir::new().expect("create async body-hoist run");
            let output_path = temp.path().join(format!("{name}.js"));
            let source_path = fixture_root.join(fixture);
            let mut compile = Command::new(env!("CARGO_BIN_EXE_lykn"));
            compile
                .current_dir(temp.path())
                .arg("compile")
                .arg(&source_path);
            if strip_assertions {
                compile.arg("--strip-assertions");
            }
            let compiled = execute(compile.arg("-o").arg(&output_path))
                .unwrap_or_else(|error| panic!("{name} native compile did not start: {error}"));
            assert_eq!(
                compiled.status.code(),
                Some(0),
                "{name} native compile failed: {}",
                String::from_utf8_lossy(&compiled.stderr)
            );
            let javascript = std::fs::read_to_string(&output_path)
                .unwrap_or_else(|error| panic!("{name} generated JS could not be read: {error}"));
            if !strip_assertions {
                match name {
                    "baseline" => assert!(
                        javascript.contains("const body_param")
                            && javascript.contains("let outside = undefined")
                            && javascript.contains("outside = \"inner\""),
                        "combined parameter/body var should capture before body entry:\n{javascript}"
                    ),
                    "overlap" => assert!(
                        javascript.contains("const call = async function inspect(raw_arg")
                            && javascript.contains("function item()"),
                        "direct function should stay in the staged async body block:\n{javascript}"
                    ),
                    "function-var" => assert!(
                        javascript.contains("function item()")
                            && javascript.contains("item = \"overwritten\""),
                        "function hoist and initialized var assignment should retain order:\n{javascript}"
                    ),
                    "typed-function" => assert!(
                        javascript.contains("async function inspect(raw_arg")
                            && javascript.contains("function item()"),
                        "a body function sharing a typed parameter should preserve its leaf check:\n{javascript}"
                    ),
                    "sibling-shadow" => assert!(
                        javascript.contains("async function inspect(raw_arg")
                            && javascript.contains("let shadow = undefined"),
                        "a sibling lexical declaration should not block an unrelated var stage:\n{javascript}"
                    ),
                    "guard" => assert!(
                        javascript.contains("let own = undefined")
                            && javascript.contains("return await Promise.resolve"),
                        "selected-value guard should remain inside the async callable:\n{javascript}"
                    ),
                    "for-header-in" => assert!(
                        javascript.contains("for ((found = \"a\" in"),
                        "for initializer membership must be parenthesized under NoIn:\n{javascript}"
                    ),
                    "patterns-and-loop" | "for-pattern" | "elision-rest" => assert!(
                        javascript.contains(" = "),
                        "complete destructuring sites should be retained in staged code:\n{javascript}"
                    ),
                    "nested-header-in" | "arrow-header-in" => assert!(
                        javascript.contains("for ("),
                        "membership initializer should compile as a valid loop:\n{javascript}"
                    ),
                    "catch-var" | "catch-scalar-pattern-loop" => assert!(
                        javascript.contains("async function inspect(raw_arg")
                            && javascript.contains("catch ("),
                        "simple catch overlap must engage staged formals and preserve the catch site:\n{javascript}"
                    ),
                    "duplicate"
                    | "duplicate-function-kinds"
                    | "duplicate-invalid-earlier"
                    | "catch-and-function"
                    | "distinct-function-runtime-names" => assert!(
                        javascript.contains("async function inspect(raw_arg")
                            && javascript.contains("if (false)"),
                        "earlier direct declarations must remain in unreachable blocks after staging:\n{javascript}"
                    ),
                    "conflict"
                    | "loop-conflict"
                    | "var-expression"
                    | "catch-pattern-conflict"
                    | "duplicate-var-runtime-name"
                    | "catch-var-runtime-name"
                    | "no-init-pattern"
                    | "pattern-collision"
                    | "nested-init-var" => assert!(
                        javascript.contains("async function inspect({selection: {item}})")
                            || javascript.contains("async function inspect({selection: {picked}})"),
                        "unproven early-error, duplicate, or catch-name shape should retain source formals:\n{javascript}"
                    ),
                    _ => unreachable!("fixed test case table"),
                }
            }
            let run = execute(
                Command::new("deno")
                    .current_dir(temp.path())
                    .args(DENO_ARGS)
                    .arg(&output_path),
            )
            .unwrap_or_else(|error| panic!("{name} native runtime did not start: {error}"));
            if let Some(expected) = expected_stdout {
                assert_eq!(run.status.code(), Some(0), "{name}: {:?}", run.stderr);
                assert_eq!(
                    String::from_utf8_lossy(&run.stdout).trim(),
                    expected,
                    "{name}"
                );
                assert!(run.stderr.is_empty(), "{name}: {:?}", run.stderr);
            } else {
                assert_ne!(
                    run.status.code(),
                    Some(0),
                    "{name} should preserve SyntaxError"
                );
                assert!(
                    String::from_utf8_lossy(&run.stderr).contains(expected_stderr.unwrap()),
                    "{name} SyntaxError changed: {:?}",
                    run.stderr
                );
                assert!(run.stdout.is_empty(), "{name}: {:?}", run.stdout);
            }
        }
    }
}

#[test]
fn async_body_hoist_patterns_and_for_membership_work_checked_and_stripped() {
    const DENO_ARGS: &[&str] = &[
        "run",
        "--no-config",
        "--cached-only",
        "--no-npm",
        "--no-remote",
        "--deny-net",
        "--no-prompt",
    ];
    let fixture_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let cases = [
        (
            "patterns-and-loop",
            "async-formal-hoist-patterns-and-loop.lykn",
            r#"["body",4,5,6,[],2,2,2,"parameter",[["parameter","undefined","undefined"],"source","property-default","array-default","init","test"]]"#,
        ),
        (
            "for-header-in",
            "async-formal-hoist-for-header-in.lykn",
            r#"["parameter",true]"#,
        ),
        (
            "nested-header-in",
            "async-formal-hoist-nested-header-in.lykn",
            r#"["parameter",true]"#,
        ),
        (
            "arrow-header-in",
            "async-formal-hoist-arrow-header-in.lykn",
            r#"["parameter",true]"#,
        ),
    ];
    for (name, fixture, expected) in cases {
        for strip_assertions in [false, true] {
            let temp = TempDir::new().expect("create checked/stripped run");
            let output_path = temp.path().join(format!("{name}.js"));
            let mut compile = Command::new(env!("CARGO_BIN_EXE_lykn"));
            compile
                .current_dir(temp.path())
                .arg("compile")
                .arg(fixture_root.join(fixture));
            if strip_assertions {
                compile.arg("--strip-assertions");
            }
            let compiled = execute(compile.arg("-o").arg(&output_path))
                .unwrap_or_else(|error| panic!("{name} compile did not start: {error}"));
            assert_eq!(
                compiled.status.code(),
                Some(0),
                "{name} {} compile failed: {}",
                if strip_assertions {
                    "stripped"
                } else {
                    "checked"
                },
                String::from_utf8_lossy(&compiled.stderr)
            );
            let javascript = std::fs::read_to_string(&output_path)
                .unwrap_or_else(|error| panic!("{name} generated JS read failed: {error}"));
            if name != "patterns-and-loop" {
                assert!(
                    javascript.contains("for (") && javascript.contains(" in "),
                    "{name} {} output must preserve a grouped NoIn initializer:\n{javascript}",
                    if strip_assertions {
                        "stripped"
                    } else {
                        "checked"
                    }
                );
                if name == "for-header-in" {
                    assert!(
                        javascript.contains(if strip_assertions {
                            "for (var found = (\"a\" in"
                        } else {
                            "for ((found = \"a\" in"
                        }),
                        "{name} {} output must group membership in the NoIn initializer:\n{javascript}",
                        if strip_assertions {
                            "stripped"
                        } else {
                            "checked"
                        }
                    );
                }
            }
            let run = execute(
                Command::new("deno")
                    .current_dir(temp.path())
                    .args(DENO_ARGS)
                    .arg(&output_path),
            )
            .unwrap_or_else(|error| panic!("{name} runtime did not start: {error}"));
            assert_eq!(
                run.status.code(),
                Some(0),
                "{name} {} runtime failed: {}",
                if strip_assertions {
                    "stripped"
                } else {
                    "checked"
                },
                String::from_utf8_lossy(&run.stderr)
            );
            assert_eq!(String::from_utf8_lossy(&run.stdout).trim(), expected);
            assert!(run.stderr.is_empty());
        }
    }
}

#[test]
fn async_body_hoist_keeps_member_assignment_targets_rejected() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/async-formal-hoist-member-target.lykn");
    let temp = TempDir::new().expect("create unsupported pattern run");
    let output_path = temp.path().join("member-target.js");
    let compiled = execute(
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .current_dir(temp.path())
            .arg("compile")
            .arg(&fixture)
            .arg("-o")
            .arg(&output_path),
    )
    .expect("member target compile starts");
    assert_ne!(compiled.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&compiled.stderr).contains("unsupported var pattern"),
        "member assignment target must keep its original native diagnostic: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    assert!(!output_path.exists());
}

#[test]
fn generator_formal_boundaries_survive_native_and_kernel_writer() {
    const BODY_HOIST_CONTROLS: &str = r#"rest [{"value":[8,2],"done":false},{"value":12,"done":false}]
cancel {"value":77,"done":true}
throw stop
async-first {"value":[7,13],"done":false}
async-second {"value":[20,17],"done":false}
events ["setup","setup","setup","body"]"#;
    const DENO_ARGS: &[&str] = &[
        "run",
        "--no-config",
        "--cached-only",
        "--no-npm",
        "--no-remote",
        "--deny-net",
        "--no-prompt",
    ];
    const CHECKED: &str = r#"["get","get","get",["created",1,1,1,"[object GeneratorFunction]","[object AsyncGeneratorFunction]",true],["sync-error",true],["async-error",true],["null-at-call","TypeError"],["cancel",{"value":"done","done":true}],"pre","pre",["first",{"value":10,"done":false},{"value":20,"done":false},{"value":11,"done":false},{"value":21,"done":false}],["copy",{"value":[10,"receiver",2,true],"done":false}],["guard","TypeError"],"async-pre",["async",true,{"value":10,"done":false}],["async-guard","TypeError"]]"#;
    const STRIPPED: &str = r#"["get","get","get",["created",1,1,1,"[object GeneratorFunction]","[object AsyncGeneratorFunction]",true],["sync-error",true],["async-error",true],["null-at-call","TypeError"],["cancel",{"value":"done","done":true}],["first",{"value":10,"done":false},{"value":20,"done":false},{"value":11,"done":false},{"value":21,"done":false}],["copy",{"value":[10,"receiver",2,true],"done":false}],["async",true,{"value":10,"done":false}]]"#;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("locate source root");
    let fixture_root = root.join("crates/lykn-cli/tests/fixtures");
    let temp = TempDir::new().expect("create generator boundary test directory");
    // The transport consumer is Lykn and invokes the actual public kernel writer.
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
        "consumer compile: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let writer_config = prepare_public_kernel_writer(&root, temp.path(), &driver_js);

    let cases = [
        ("generator-typed-iterator-discard", "", "", true),
        ("selected-typed-iterator-discard", "", "", true),
        ("ordinary-typed-iterator-discard", "", "", true),
        ("multi-clause-iterator-projection", "", "", true),
        ("ordinary-iterator-projection", "", "", true),
        ("generator-iterator-projection", "", "", true),
        (
            "two-selections-one-iterator",
            r#"["valid",["iterator","next-1","select-left","read-left","next-2","select-right","read-right","close"],"alpha","beta",["iterator","next-1","select-left","read-left","next-2","select-right","read-right","close","body"]]
["bad-left","TypeError",["iterator","next-1","select-left","next-2","select-right","read-right","close"]]
["bad-right","TypeError",["iterator","next-1","select-left","read-left","next-2","select-right","close"]]"#,
            r#"["valid",["iterator","next-1","select-left","read-left","next-2","select-right","read-right","close"],"alpha","beta",["iterator","next-1","select-left","read-left","next-2","select-right","read-right","close","body"]]
["bad-left",["iterator","next-1","select-left","next-2","select-right","read-right","close"],null,"beta",["iterator","next-1","select-left","next-2","select-right","read-right","close","body"]]
["bad-right",["iterator","next-1","select-left","read-left","next-2","select-right","close"],"alpha",null,["iterator","next-1","select-left","read-left","next-2","select-right","close","body"]]"#,
            true,
        ),
        (
            "generator-body-hoist",
            r#"before-next ["setup"]
first {"value":[7,13,"receiver",1],"done":false}
second {"value":[19,17],"done":false}
simple [{"value":9,"done":false},{"value":21,"done":false}]
function {"value":["function",11],"done":false}
function-var {"value":[23,11],"done":false}
invalid-error TypeError owned: arg 'branch' expected object, got string
invalid-events ["setup"]"#,
            r#"before-next ["setup"]
first {"value":[7,13,"receiver",1],"done":false}
second {"value":[19,17],"done":false}
simple [{"value":9,"done":false},{"value":21,"done":false}]
function {"value":["function",11],"done":false}
function-var {"value":[23,11],"done":false}
invalid-value {"value":[null,null,"invalid",1],"done":false}
invalid-events ["setup","body"]"#,
            true,
        ),
        (
            "generator-body-hoist-controls",
            BODY_HOIST_CONTROLS,
            BODY_HOIST_CONTROLS,
            true,
        ),
        (
            "generator-rest-prototype-traps",
            r#"[{"value":["leaf",8,8,true,"undefined",true,true,true],"done":false},0]"#,
            r#"[{"value":["leaf",8,8,true,"undefined",true,true,true],"done":false},0]"#,
            true,
        ),
        (
            "generator-live-rest",
            r#"fresh-rest true
1 1 true
async-prototypes true true
sync {"value":[8,[5,6],5,6,90,0,"receiver"],"done":false} {"value":[[70],70],"done":false}
no-extra {"value":[6,[],null,null,90,0,"empty-receiver"],"done":false}
undefined-error TypeError
cancel-invalid {"value":"done","done":true}
async {"value":[9,[12,13],3,"async-receiver"],"done":false}
anonymous-async {"value":[11,[14,15],3,"anonymous-receiver"],"done":false}
escaped-rest []
bad-error TypeError
setup-error Error
escaped-error ReferenceError"#,
            r#"fresh-rest true
1 1 true
async-prototypes true true
sync {"value":[8,[5,6],5,6,90,0,"receiver"],"done":false} {"value":[[70],70],"done":false}
no-extra {"value":[6,[],null,null,90,0,"empty-receiver"],"done":false}
undefined-rest {"value":[7,[null],null,null,90,0,"undefined-receiver"],"done":false}
cancel-invalid {"value":"done","done":true}
async {"value":[9,[12,13],3,"async-receiver"],"done":false}
anonymous-async {"value":[11,[14,15],3,"anonymous-receiver"],"done":false}
escaped-rest [null]
bad {"value":[null,[3,4],3,4,90,0,"wrong-receiver"],"done":false}
setup-error Error
escaped-error ReferenceError"#,
            true,
        ),
        (
            "generator-nested-array-rest",
            r#"["iterator"]
{"value":[1,[2,3]],"done":false}
TypeError
["iterator","body"]"#,
            r#"["iterator"]
{"value":[1,[2,3]],"done":false}
{"value":["a",["b","c"]],"done":false}
["iterator","body","body"]"#,
            true,
        ),
        (
            "generator-default-source-values",
            r#"[["left","first","right","second"],{"value":[4,4],"done":false}]
["left","first-read",["call","ReferenceError"],["escape","ReferenceError"]]"#,
            r#"[["left","first","right","second"],{"value":[4,4],"done":false}]
["left","first-read",["call","ReferenceError"],["escape","ReferenceError"]]"#,
            true,
        ),
        (
            "ordinary-default-source-values",
            r#"[[10,10,"readValue"],[20,20,"readValue"],["scalar",4],["array",9],["array",3],1,5,["nested",99,"discard","async"]]"#,
            r#"[[10,10,"readValue"],[20,20,"readValue"],["scalar",4],["array",9],["array",3],1,5,["nested",99,"discard","async"]]"#,
            true,
        ),
        ("generator-formal-boundaries", CHECKED, STRIPPED, true),
        (
            "generator-computed-key",
            r#"["selected",42]"#,
            r#"["selected",42]"#,
            false,
        ),
        (
            "generator-formal-holds",
            r#"[{"value":1,"done":false},{"value":2,"done":false},{"value":3,"done":false},{"value":9,"done":false}]"#,
            r#"[{"value":1,"done":false},{"value":2,"done":false},{"value":3,"done":false},{"value":9,"done":false}]"#,
            true,
        ),
        (
            "generator-own-property",
            r#"[[],{"value":4,"done":false}]"#,
            r#"[[],{"value":4,"done":false}]"#,
            true,
        ),
        (
            "generator-live-formals",
            r#"lengths 1 1
prototype true
cancel {"value":77,"done":true}
setup ["getter","first-created","getter","unopened-created"]
first {"value":[8,8,"receiver",3],"done":false}
second {"value":[9,9],"done":false}
async-prototype true
async-value {"value":[12,12,"async-receiver",1],"done":false}
effects ["getter","first-created","getter","unopened-created","body","getter","async-created","async-body"]"#,
            r#"lengths 1 1
prototype true
cancel {"value":77,"done":true}
setup ["getter","first-created","getter","unopened-created"]
first {"value":[8,8,"receiver",3],"done":false}
second {"value":[9,9],"done":false}
async-prototype true
async-value {"value":[12,12,"async-receiver",1],"done":false}
effects ["getter","first-created","getter","unopened-created","body","getter","async-created","async-body"]"#,
            true,
        ),
        (
            "generator-live-tdz",
            r#"["child","leaf-default","saved","failed",["call",true],["escaped","ReferenceError"]]"#,
            r#"["child","leaf-default","saved","failed",["call",true],["escaped","ReferenceError"]]"#,
            true,
        ),
        (
            "generator-live-operations",
            r#"[{"value":[2,3,3,"reader",103,true,true,3],"done":false},{"value":[10,11,11,"reader",103,true,true,11],"done":false},{"value":[4,4],"done":false},{"value":[12,12],"done":false},{"value":[31,31,"receiver",1],"done":false},{"value":[41,41,"receiver",1],"done":false},1,1,"[object GeneratorFunction]","[object AsyncGeneratorFunction]"]"#,
            r#"[{"value":[2,3,3,"reader",103,true,true,3],"done":false},{"value":[10,11,11,"reader",103,true,true,11],"done":false},{"value":[4,4],"done":false},{"value":[12,12],"done":false},{"value":[31,31,"receiver",1],"done":false},{"value":[41,41,"receiver",1],"done":false},1,1,"[object GeneratorFunction]","[object AsyncGeneratorFunction]"]"#,
            true,
        ),
        (
            "generator-live-errors",
            r#"["throw-get",["sync-get",true],"throw-get",["async-get",true],"returned",["sync-guard","TypeError"],["async-guard","TypeError"]]"#,
            r#"["throw-get",["sync-get",true],"throw-get",["async-get",true],"returned","body","async-body"]"#,
            true,
        ),
        (
            "generator-live-eligibility",
            r#"[{"value":"empty","done":false},{"value":null,"done":false}]"#,
            r#"[{"value":"empty","done":false},{"value":null,"done":false}]"#,
            true,
        ),
        (
            "generator-discard-setup",
            r#"[[["discard-property","branch"],{"value":1,"done":false},["discard-property","branch","body-plain"]],[["discard-property","branch"],"TypeError","plain: arg '_' expected number, got string",["discard-property","branch"]],[["default-scalar","discard-property","default-property","branch"],{"value":2,"done":false},["default-scalar","discard-property","default-property","branch","body-staged"]],[["default-scalar","discard-property","default-property","branch"],"TypeError","staged: arg 'branch' expected object, got string",["default-scalar","discard-property","default-property","branch"]],[["default-scalar","discard-property","default-property","branch"],"TypeError","staged: rest arg '_' expected number, got string",["default-scalar","discard-property","default-property","branch"]]]"#,
            r#"[[["discard-property","branch"],{"value":1,"done":false},["discard-property","branch","body-plain"]],[["discard-property","branch"],{"value":1,"done":false},["discard-property","branch","body-plain"]],[["default-scalar","discard-property","default-property","branch"],{"value":2,"done":false},["default-scalar","discard-property","default-property","branch","body-staged"]],[["default-scalar","discard-property","default-property","branch"],{"done":false},["default-scalar","discard-property","default-property","branch","body-staged"]],[["default-scalar","discard-property","default-property","branch"],{"value":2,"done":false},["default-scalar","discard-property","default-property","branch","body-staged"]]]"#,
            true,
        ),
        (
            "generator-discard-iterator",
            r#"[[["iterator",["next",1],["next",2],["value",2],["next",3],["value",3],"close"],{"value":42,"done":false},["iterator",["next",1],["next",2],["value",2],["next",3],["value",3],"close","body"]],[["iterator",["next",1],["next",2],["value",2],["next",3],["value",3],"close"],"TypeError",["iterator",["next",1],["next",2],["value",2],["next",3],["value",3],"close"]]]"#,
            r#"[[["iterator",["next",1],["next",2],["value",2],["next",3],["value",3],"close"],{"value":42,"done":false},["iterator",["next",1],["next",2],["value",2],["next",3],["value",3],"close","body"]],[["iterator",["next",1],["next",2],["value",2],["next",3],["value",3],"close"],{"value":42,"done":false},["iterator",["next",1],["next",2],["value",2],["next",3],["value",3],"close","body"]]]"#,
            true,
        ),
        (
            "generator-discard-async",
            "valid {\"value\":8,\"done\":false}\ninvalid-error TypeError asyncDiscard: arg '_' expected number, got string",
            "valid {\"value\":8,\"done\":false}\ninvalid {\"value\":9,\"done\":false}",
            true,
        ),
        (
            "generator-discard-outer",
            r#"{"value":[41,41,42,7],"done":false}"#,
            r#"{"value":[41,41,42,7],"done":false}"#,
            true,
        ),
    ];
    for (name, checked, stripped, expect_stage) in cases {
        let fixture = if matches!(
            name,
            "multi-clause-iterator-projection"
                | "ordinary-typed-iterator-discard"
                | "selected-typed-iterator-discard"
                | "generator-typed-iterator-discard"
        ) {
            root.join(format!("test/fixtures/{name}.lykn"))
        } else {
            fixture_root.join(format!("{name}.lykn"))
        };
        for strip in [false, true] {
            let mut compile = Command::new(env!("CARGO_BIN_EXE_lykn"));
            compile.arg("compile").arg(&fixture);
            if strip {
                compile.arg("--strip-assertions");
            }
            let kernel = execute(compile.arg("--kernel-json")).expect("native kernel JSON starts");
            assert!(
                kernel.status.success(),
                "{name} kernel: {}",
                String::from_utf8_lossy(&kernel.stderr)
            );
            let kernel_path = temp.path().join(format!("{name}-{strip}.json"));
            std::fs::write(&kernel_path, &kernel.stdout).expect("write native kernel JSON");
            let transported = execute(
                Command::new("deno")
                    .current_dir(&root)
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
            .expect("public writer starts");
            assert!(
                transported.status.success(),
                "{name} writer: {}",
                String::from_utf8_lossy(&transported.stderr)
            );
            assert!(
                transported.stderr.is_empty(),
                "{name} writer stderr: {}",
                String::from_utf8_lossy(&transported.stderr)
            );
            let public_js = temp.path().join(format!("{name}-{strip}-public.mjs"));
            std::fs::write(&public_js, &transported.stdout).expect("write public output");

            let mut compile = Command::new(env!("CARGO_BIN_EXE_lykn"));
            let native_js = temp.path().join(format!("{name}-{strip}-native.mjs"));
            compile.arg("compile").arg(&fixture);
            if strip {
                compile.arg("--strip-assertions");
            }
            let compiled =
                execute(compile.arg("-o").arg(&native_js)).expect("native compile starts");
            assert!(
                compiled.status.success(),
                "{name} compile: {}",
                String::from_utf8_lossy(&compiled.stderr)
            );
            let generated = std::fs::read_to_string(&native_js).expect("read native output");
            if name == "generator-typed-iterator-discard" && strip {
                assert!(
                    generated.contains("function* before([completionValue")
                        && !generated.contains("static set value("),
                    "stripped generator must retain its array formal:\n{generated}"
                );
            } else if name == "generator-typed-iterator-discard" && !strip {
                let held = generated
                    .split("function* held(")
                    .nth(1)
                    .expect("held generator");
                assert!(
                    generated.contains("function* before(raw_arg")
                        && generated.contains("async function* asyncBefore(raw_arg")
                        && generated.contains("completionValue")
                        && generated.contains("static set value(")
                        && !held.contains("static set value("),
                    "missing generator discard staging or held geometry changed:\n{generated}"
                );
            } else if name == "selected-typed-iterator-discard" && strip {
                assert!(
                    generated.contains("const [completionValue")
                        && generated.contains("const [, {selected: {leaf}}")
                        && !generated.contains("static set value("),
                    "stripped output must retain original array destructuring:\n{generated}"
                );
            } else if name == "selected-typed-iterator-discard" && !strip {
                let held = generated
                    .split("function held(")
                    .nth(1)
                    .expect("held function");
                assert!(
                    generated.contains("static set value(")
                        && generated.contains("completionValue")
                        && generated.contains("lyknIntrinsicArrayIsArray")
                        && !held.contains("static set value("),
                    "missing selected discard staging or held geometry changed:\n{generated}"
                );
            } else if name == "multi-clause-iterator-projection" && !strip {
                assert!(
                    generated.contains("static set value(")
                        && generated.contains("const leaf = projected_value")
                        && generated.contains("lyknIntrinsicArrayIsArray"),
                    "missing selected-clause projection:\n{generated}"
                );
            } else if expect_stage && !strip {
                assert!(
                    generated.contains("raw_arg")
                        && (name.starts_with("ordinary-") || generated.contains("\"length\"")),
                    "{name} did not stage:\n{generated}"
                );
            } else {
                assert!(
                    !generated.contains("raw_arg"),
                    "{name} unexpectedly staged:\n{generated}"
                );
            }
            if name == "generator-body-hoist" && !strip {
                assert!(
                    generated.contains("body_seed")
                        && generated.contains("var item")
                        && generated.contains("function item()"),
                    "missing staged declarations:\n{generated}"
                );
            }
            if name == "ordinary-iterator-projection" && !strip {
                assert!(
                    generated.contains("function through(raw_arg")
                        && generated.contains("async function throughAsync(raw_arg")
                        && generated.contains("static set value(")
                        && generated.contains("selected_parent"),
                    "missing ordinary iterator projection:\n{generated}"
                );
            }
            if name == "ordinary-typed-iterator-discard" && !strip {
                assert!(
                    generated.contains("function through(raw_arg")
                        && generated.contains("async function throughAsync(raw_arg")
                        && generated.contains("completionValue")
                        && generated.contains("function held(["),
                    "missing typed discard projection or held signature:\n{generated}"
                );
            }
            if name.starts_with("generator-live-") && !strip {
                assert!(
                    generated.contains("static get p"),
                    "{name} missing live accessors:\n{generated}"
                );
                if matches!(
                    name,
                    "generator-live-formals" | "generator-live-operations" | "generator-live-rest"
                ) {
                    assert!(
                        generated.contains("static set p"),
                        "{name} missing live writes:\n{generated}"
                    );
                }
            }
            if name == "generator-live-eligibility" && !strip {
                assert!(
                    generated.contains("function* evalDefault({")
                        && generated.contains("function* evalBody({")
                        && generated.contains("function* inferName({")
                        && generated.contains("function* inferLogical({")
                        && generated.contains("function* loopTarget(raw_arg")
                        && generated.contains("function* emptySlots(raw_arg")
                        && generated.contains("static get s0"),
                    "eligibility must preserve held roles and stage proven selectors:\n{generated}"
                );
            }
            if name == "generator-live-rest" && !strip {
                assert!(
                    generated.contains("function* heldDiscardRest(raw_arg")
                        && generated.contains("static get s0"),
                    "discard-bearing source rest must use the live frame:\n{generated}"
                );
            }
            if name == "generator-formal-holds" {
                assert!(
                    (strip || generated.contains("function* defaulted(raw_arg"))
                        && (if strip {
                            generated.contains("...extras")
                        } else {
                            generated.contains("function* withRest(raw_arg")
                                && generated.contains("rest_descriptors")
                        })
                        && (if strip {
                            generated.contains("throughIterator([")
                        } else {
                            generated.contains("throughIterator(raw_arg")
                                && generated.contains("static set value(")
                                && generated.contains("throughIteratorDefault([")
                        })
                        && (if strip {
                            generated.contains("bodyCollision({")
                        } else {
                            generated.contains("bodyCollision(raw_arg")
                        }),
                    "held signatures changed:\n{generated}"
                );
            }
            for path in [&native_js, &public_js] {
                let run = execute(Command::new("deno").args(DENO_ARGS).arg(path))
                    .expect("generator runtime starts");
                assert!(
                    run.status.success(),
                    "{name} {}: {}",
                    path.display(),
                    String::from_utf8_lossy(&run.stderr)
                );
                assert!(
                    run.stderr.is_empty(),
                    "{name} runtime stderr: {}",
                    String::from_utf8_lossy(&run.stderr)
                );
                if name == "generator-typed-iterator-discard" {
                    assert_generator_typed_iterator_discard_output(&run.stdout, strip);
                } else if name == "selected-typed-iterator-discard" {
                    assert_selected_typed_iterator_discard_output(&run.stdout, strip);
                } else if name == "ordinary-typed-iterator-discard" {
                    assert_typed_iterator_discard_output(&run.stdout, strip);
                } else if name == "multi-clause-iterator-projection" {
                    assert_multi_iterator_projection_output(&run.stdout, strip);
                } else if name == "ordinary-iterator-projection" {
                    assert_ordinary_iterator_projection_output(&run.stdout, strip);
                } else if name == "generator-iterator-projection" {
                    assert_iterator_projection_output(&run.stdout, strip);
                } else {
                    assert_eq!(
                        String::from_utf8_lossy(&run.stdout).trim(),
                        if strip { stripped } else { checked },
                        "{name} {} strip={strip}",
                        path.display()
                    );
                }
            }
        }
    }

    let arguments_name = execute(
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .arg("compile")
            .arg(fixture_root.join("generator-rest-arguments-name.lykn")),
    )
    .expect("arguments-name early-error compile starts");
    assert!(!arguments_name.status.success());
    assert!(
        String::from_utf8_lossy(&arguments_name.stderr)
            .contains("'arguments' is forbidden as a strict-mode binding identifier"),
        "arguments-name early error changed: {}",
        String::from_utf8_lossy(&arguments_name.stderr)
    );
}

fn assert_typed_iterator_discard_output(stdout: &[u8], strip: bool) {
    let records = String::from_utf8_lossy(stdout)
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("discard observation is JSON"))
        .collect::<Vec<_>>();
    let start = json!([
        "iterator",
        ["next", 1],
        ["value", 1],
        ["next", 2],
        ["next", 3],
        ["value", 3],
        "selected"
    ]);
    let mut complete = start.as_array().unwrap().clone();
    complete.extend(
        json!(["leaf", ["next", 4], ["value", 4], "close"])
            .as_array()
            .unwrap()
            .clone(),
    );
    let mut wrong = start.as_array().unwrap().clone();
    wrong.extend(
        json!([["next", 4], ["value", 4], "close"])
            .as_array()
            .unwrap()
            .clone(),
    );
    let getter = json!(["iterator", ["next", 1], ["value", 1]]);
    let mut body = complete.clone();
    if !strip {
        body.push(json!("pre"));
    }
    body.push(json!("body"));
    let wrong_parent = if strip {
        let mut events = wrong.clone();
        events.push(json!("body"));
        json!([
            "wrong-parent",
            "returned",
            [null, 6, "receiver", 1],
            events,
            1
        ])
    } else {
        json!([
            "wrong-parent",
            "thrown",
            "TypeError",
            "through: arg 'selected' expected object, got string",
            false,
            false,
            wrong
        ])
    };
    let wrong_discard = if strip {
        let mut events = wrong.clone();
        events.push(json!("body"));
        json!([
            "wrong-discard",
            "returned",
            [null, 6, "receiver", 1],
            events,
            1
        ])
    } else {
        json!([
            "wrong-discard",
            "thrown",
            "TypeError",
            "through: arg '_' expected number, got string",
            false,
            false,
            wrong
        ])
    };
    let first = json!([
        ["valid", "returned", [7, 6, "receiver", 1], body, 1],
        wrong_parent,
        wrong_discard,
        [
            "getter",
            "thrown",
            "Error",
            "discard value getter",
            true,
            false,
            getter
        ],
        [
            "close",
            "thrown",
            "Error",
            "iterator close",
            false,
            true,
            complete
        ],
        [
            "both",
            "thrown",
            "Error",
            "discard value getter",
            true,
            false,
            getter
        ],
        [
            "exhausted",
            "thrown",
            "TypeError",
            "Cannot read properties of undefined (reading 'selected')",
            false,
            false,
            ["iterator", ["next", 1], ["value", 1], ["next", 2]]
        ]
    ]);
    let before = json!([
        "iterator",
        ["next", 1],
        ["next", 2],
        ["next", 3],
        ["value", 3],
        "selected"
    ]);
    let mut after = before.as_array().unwrap().clone();
    after.extend(
        json!(["leaf", ["next", 4], ["value", 4], "close"])
            .as_array()
            .unwrap()
            .clone(),
    );
    let mut after_body = after.clone();
    after_body.push(json!("body"));
    let mut after_wrong = before.as_array().unwrap().clone();
    after_wrong.extend(
        json!([["next", 4], ["value", 4], "close"])
            .as_array()
            .unwrap()
            .clone(),
    );
    let after_bad = if strip {
        json!(["after-bad", "returned", 7, after_body])
    } else {
        json!([
            "after-bad",
            "thrown",
            "TypeError",
            "anonymous: arg '_' expected number, got string",
            false,
            false,
            after
        ])
    };
    let after_parent = if strip {
        after_wrong.push(json!("body"));
        json!(["after-wrong-parent", "returned", null, after_wrong])
    } else {
        json!([
            "after-wrong-parent",
            "thrown",
            "TypeError",
            "anonymous: arg 'selected' expected object, got string",
            false,
            false,
            after_wrong
        ])
    };
    let mut async_body = body.clone();
    async_body.push(json!("returned-promise"));
    let async_wrong = if strip {
        let mut events = wrong.clone();
        events.extend(
            json!(["body", "returned-promise"])
                .as_array()
                .unwrap()
                .clone(),
        );
        json!(["async-wrong", "fulfilled", [null, 6], events])
    } else {
        let mut events = wrong.clone();
        events.push(json!("returned-promise"));
        json!([
            "async-wrong",
            "rejected",
            "TypeError",
            "throughAsync: arg 'selected' expected object, got string",
            false,
            false,
            events
        ])
    };
    let mut async_getter = getter.as_array().unwrap().clone();
    async_getter.push(json!("returned-promise"));
    let second = json!([
        ["after", "returned", 7, after_body],
        after_bad,
        after_parent,
        ["async", "fulfilled", [7, 6], async_body],
        async_wrong,
        [
            "async-getter",
            "rejected",
            "Error",
            "discard value getter",
            true,
            false,
            async_getter
        ]
    ]);
    assert_eq!(
        records,
        [first, second],
        "typed iterator discard strip={strip}"
    );
}

fn assert_generator_typed_iterator_discard_output(stdout: &[u8], strip: bool) {
    let actual: Value = serde_json::from_slice(stdout).expect("generator observations are JSON");
    let before = json!([
        "lookup",
        "iterator",
        ["next", 1],
        ["value", 1],
        ["next", 2],
        ["next", 3],
        ["value", 3],
        "selected",
        "leaf",
        ["next", 4],
        ["value", 4],
        "close"
    ]);
    let after = json!([
        "lookup",
        "iterator",
        ["next", 1],
        ["next", 2],
        ["value", 2],
        "selected",
        "leaf",
        ["next", 3],
        ["value", 3],
        ["next", 4],
        ["value", 4],
        "close"
    ]);
    let exhausted = json!([
        "lookup",
        "iterator",
        ["next", 1],
        ["value", 1],
        ["next", 2],
        ["next", 3],
        ["value", 3],
        "selected",
        "leaf",
        ["next", 4]
    ]);
    let success = |label: &str, setup: &Value, tail: Value| {
        let mut events = setup.as_array().unwrap().clone();
        events.push(json!("body"));
        json!([label, setup, {"value": [7, tail, "receiver", 1], "done": false}, events, 1, true])
    };
    let cancelled =
        |label: &str| json!([label, before, {"value": "stop", "done": true}, before, 1, true]);
    let resume_error = |label: &str, setup: &Value, message: &str| {
        json!([
            label,
            setup,
            "resume-error",
            "TypeError",
            message,
            false,
            false,
            false,
            setup
        ])
    };
    let bad = |label: &str, setup: &Value, message: &str| {
        if strip {
            success(label, setup, json!(6))
        } else {
            resume_error(label, setup, message)
        }
    };
    let setup_error =
        |label: &str, message: &str, getter: bool, leaf: bool, close: bool, events: Value| {
            json!([
                label,
                "setup-error",
                "Error",
                message,
                getter,
                leaf,
                close,
                events
            ])
        };
    let before_bad = "before: arg '_' expected number, got string";
    let after_bad = "anonymous: arg '_' expected number, got string";
    let parent_bad = "anonymous: arg 'selected' expected object, got function";
    let expected = json!([
        success("before", &before, json!(6)),
        bad("before-bad", &before, before_bad),
        success("after", &after, json!(6)),
        bad("after-bad", &after, after_bad),
        bad("before-guard-order", &before, before_bad),
        bad("after-guard-order", &after, parent_bad),
        success("any", &after, json!(6)),
        bad("parent", &after, parent_bad),
        cancelled("cancel"),
        cancelled("cancel-bad"),
        setup_error(
            "getter",
            "discard getter",
            true,
            false,
            false,
            json!(["lookup", "iterator", ["next", 1], ["value", 1]])
        ),
        setup_error(
            "leaf",
            "leaf getter",
            false,
            true,
            false,
            json!([
                "lookup",
                "iterator",
                ["next", 1],
                ["next", 2],
                ["value", 2],
                "selected",
                "leaf",
                "close"
            ])
        ),
        setup_error("close", "close", false, false, true, before.clone()),
        setup_error(
            "both",
            "leaf getter",
            false,
            true,
            false,
            json!([
                "lookup",
                "iterator",
                ["next", 1],
                ["value", 1],
                ["next", 2],
                ["next", 3],
                ["value", 3],
                "selected",
                "leaf",
                "close"
            ])
        ),
        success("exhausted", &exhausted, Value::Null),
        success("async", &before, json!(6)),
        bad("async-bad", &after, after_bad),
        cancelled("async-cancel")
    ]);
    assert_eq!(
        actual, expected,
        "generator typed iterator discard strip={strip}"
    );
}

fn assert_selected_typed_iterator_discard_output(stdout: &[u8], strip: bool) {
    let records = String::from_utf8_lossy(stdout)
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("selected observation is JSON"))
        .collect::<Vec<_>>();
    let before = json!([
        "lookup",
        "iterator",
        ["next", 1],
        ["value", 1],
        ["next", 2],
        ["next", 3],
        ["value", 3],
        "selected",
        "leaf",
        ["next", 4],
        ["value", 4],
        "close"
    ]);
    let after = json!([
        "lookup",
        "iterator",
        ["next", 1],
        ["next", 2],
        ["value", 2],
        "selected",
        "leaf",
        ["next", 3],
        ["value", 3],
        ["next", 4],
        ["value", 4],
        "close"
    ]);
    let exhausted = json!([
        "lookup",
        "iterator",
        ["next", 1],
        ["value", 1],
        ["next", 2],
        ["next", 3],
        ["value", 3],
        "selected",
        "leaf",
        ["next", 4]
    ]);
    let failed = json!([
        "lookup",
        "iterator",
        ["next", 1],
        ["next", 2],
        ["value", 2],
        "selected",
        "leaf",
        "close"
    ]);
    let both = json!([
        "lookup",
        "iterator",
        ["next", 1],
        ["value", 1],
        ["next", 2],
        ["next", 3],
        ["value", 3],
        "selected",
        "leaf",
        "close"
    ]);
    let getter = json!(["lookup", "iterator", ["next", 1], ["value", 1]]);
    let events = |prefix: &Value, tail: &[&str]| {
        let mut values = prefix.as_array().unwrap().clone();
        values.extend(tail.iter().map(|s| json!(s)));
        values
    };
    let contracts: &[&str] = if strip {
        &["body"]
    } else {
        &["pre", "body", "post"]
    };
    let mut rows = vec![json!([
        "before",
        "returned",
        [7, 6, "receiver", 2],
        events(&before, contracts),
        0
    ])];
    if strip {
        rows.push(json!([
            "before-bad",
            "returned",
            [7, 6, "receiver", 2],
            events(&before, contracts),
            0
        ]));
    } else {
        rows.push(json!([
            "before-bad",
            "thrown",
            "TypeError",
            "before: arg '_' expected number, got string",
            false,
            false,
            false,
            before
        ]));
    }
    rows.push(json!([
        "after",
        "returned",
        [7, 6, "receiver", 2],
        events(&after, contracts),
        0
    ]));
    if strip {
        rows.push(json!([
            "after-bad",
            "returned",
            [7, 6, "receiver", 2],
            events(&after, contracts),
            0
        ]));
    } else {
        rows.push(json!([
            "after-bad",
            "thrown",
            "TypeError",
            "after: arg '_' expected number, got string",
            false,
            false,
            false,
            after
        ]));
    }
    rows.push(json!([
        "any",
        "returned",
        [7, 6, "receiver", 2],
        events(&after, &["body"]),
        0
    ]));
    rows.push(json!([
        "getter",
        "thrown",
        "Error",
        "discard getter",
        true,
        false,
        false,
        getter
    ]));
    rows.push(json!([
        "leaf",
        "thrown",
        "Error",
        "leaf getter",
        false,
        true,
        false,
        failed
    ]));
    if strip {
        rows.push(json!([
            "parent",
            "returned",
            [7, 6, "receiver", 2],
            events(&after, contracts),
            0
        ]));
    } else {
        rows.push(json!([
            "parent",
            "thrown",
            "TypeError",
            "after: arg 'selected' expected object, got function",
            false,
            false,
            false,
            after
        ]));
    }
    rows.push(json!([
        "close", "thrown", "Error", "close", false, false, true, before
    ]));
    rows.push(json!([
        "both",
        "thrown",
        "Error",
        "leaf getter",
        false,
        true,
        false,
        both
    ]));
    rows.push(json!([
        "exhausted",
        "returned",
        [7, null, "receiver", 2],
        events(&exhausted, contracts),
        0
    ]));
    let tail: &[&str] = if strip {
        &["body", "finally"]
    } else {
        &["body", "finally", "post"]
    };
    rows.push(json!(["tail-try", "returned", 7, events(&before, tail), 0]));
    let expected = vec![
        json!(rows),
        json!(["alternate", "fallback", ["alternate"]]),
        json!(["no-match", "TypeError", []]),
        json!([
            "immutable",
            "TypeError",
            "Assignment to constant variable.",
            events(&before, &["write"])
        ]),
    ];
    assert_eq!(
        records, expected,
        "selected typed iterator discard strip={strip}"
    );
}

fn assert_multi_iterator_projection_output(stdout: &[u8], strip: bool) {
    let records = String::from_utf8_lossy(stdout)
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("multi-clause observation is JSON"))
        .collect::<Vec<_>>();
    let prefix = json!([
        "iterator",
        ["next", 1],
        ["next", 2],
        ["value", 2],
        "selected"
    ]);
    let mut full = prefix.as_array().unwrap().clone();
    full.extend(
        json!(["leaf", ["next", 3], ["value", 3], "close"])
            .as_array()
            .unwrap()
            .clone(),
    );
    let mut wrong = prefix.as_array().unwrap().clone();
    wrong.extend(
        json!([["next", 3], ["value", 3], "close"])
            .as_array()
            .unwrap()
            .clone(),
    );
    let mut failed = prefix.as_array().unwrap().clone();
    failed.extend(json!(["leaf", "close"]).as_array().unwrap().clone());
    let mut exhausted = prefix.as_array().unwrap().clone();
    exhausted.extend(json!(["leaf", ["next", 3]]).as_array().unwrap().clone());
    let mut body = full.clone();
    let mut exhausted_body = exhausted.clone();
    if !strip {
        body.push(json!("pre"));
        exhausted_body.push(json!("pre"));
    }
    body.push(json!("body"));
    exhausted_body.push(json!("body"));
    if !strip {
        body.push(json!("post"));
        exhausted_body.push(json!("post"));
    }
    let wrong_row = if strip {
        let mut events = wrong.clone();
        events.push(json!("body"));
        json!(["wrong", "returned", [null, 6, "receiver", 2], events, 0])
    } else {
        json!(["wrong", "thrown", "TypeError", false, false, wrong])
    };
    let mut write = full.clone();
    write.push(json!("write"));
    let mut expected = vec![
        json!([
            ["valid", "returned", [7, 6, "receiver", 2], body, 0],
            wrong_row,
            ["leaf", "thrown", "Error", true, false, failed],
            ["close", "thrown", "Error", false, true, full],
            ["both", "thrown", "Error", true, false, failed],
            [
                "exhausted",
                "returned",
                [7, null, "receiver", 2],
                exhausted_body,
                0
            ],
            ["alternate", "returned", "fallback", ["alternate"], 0],
            ["no-match", "thrown", "TypeError", false, false, []]
        ]),
        json!(["generic-iterable", "TypeError", []]),
        json!(["alternate-lookup", "fallback", ["alternate"]]),
        json!(["no-match-lookup", "TypeError", []]),
        json!(["TypeError", "Assignment to constant variable.", write]),
    ];
    if !strip {
        expected.push(json!([
            "descendant",
            "TypeError",
            "descendant: arg 'leaf' expected number, got undefined",
            wrong
        ]));
    }
    assert_eq!(
        records, expected,
        "multi-clause iterator projection strip={strip}"
    );
}

fn assert_ordinary_iterator_projection_output(stdout: &[u8], strip: bool) {
    let actual: Value =
        serde_json::from_slice(stdout).expect("ordinary iterator observations are JSON");
    let prefix = json!([
        "iterator",
        ["next", 1],
        ["next", 2],
        ["value", 2],
        "selected"
    ]);
    let mut full = prefix.as_array().unwrap().clone();
    full.extend(
        json!(["leaf", ["next", 3], ["value", 3], "close"])
            .as_array()
            .unwrap()
            .clone(),
    );
    let mut wrong = prefix.as_array().unwrap().clone();
    wrong.extend(
        json!([["next", 3], ["value", 3], "close"])
            .as_array()
            .unwrap()
            .clone(),
    );
    let mut failed = prefix.as_array().unwrap().clone();
    failed.extend(json!(["leaf", "close"]).as_array().unwrap().clone());
    let mut exhausted = prefix.as_array().unwrap().clone();
    exhausted.extend(json!(["leaf", ["next", 3]]).as_array().unwrap().clone());
    let mut body = full.clone();
    if !strip {
        body.push(json!("pre"));
    }
    body.push(json!("body"));
    let mut plain_body = full.clone();
    plain_body.push(json!("body"));
    let mut exhausted_body = exhausted.clone();
    if !strip {
        exhausted_body.push(json!("pre"));
    }
    exhausted_body.push(json!("body"));
    let mut async_body = body.clone();
    async_body.push(json!("returned-promise"));
    let mut async_plain = plain_body.clone();
    async_plain.push(json!("returned-promise"));
    let mut async_wrong = wrong.clone();
    if strip {
        async_wrong.push(json!("body"));
    }
    async_wrong.push(json!("returned-promise"));
    let mut async_failed = failed.clone();
    async_failed.push(json!("returned-promise"));
    let mut wrong_body = wrong.clone();
    wrong_body.push(json!("body"));
    let wrong_named = if strip {
        json!(["wrong", "returned", [null, 6, "receiver", 1], wrong_body, 1])
    } else {
        json!(["wrong", "thrown", "TypeError", false, false, wrong])
    };
    let wrong_fn = if strip {
        json!(["fn-wrong", "returned", [null, 6], wrong_body, 1])
    } else {
        json!(["fn-wrong", "thrown", "TypeError", false, false, wrong])
    };
    let async_wrong_named = if strip {
        json!([
            "async-wrong",
            "fulfilled",
            [null, 6, "async-receiver", 1],
            async_wrong,
            1
        ])
    } else {
        json!([
            "async-wrong",
            "rejected",
            "TypeError",
            false,
            false,
            async_wrong
        ])
    };
    let async_wrong_fn = if strip {
        json!(["async-fn-wrong", "fulfilled", [null, 6], async_wrong, 1])
    } else {
        json!([
            "async-fn-wrong",
            "rejected",
            "TypeError",
            false,
            false,
            async_wrong
        ])
    };
    let expected = json!([
        ["valid", "returned", [7, 6, "receiver", 1], body, 1],
        wrong_named,
        ["leaf", "thrown", "Error", true, false, failed],
        ["close", "thrown", "Error", false, true, full],
        ["both", "thrown", "Error", true, false, failed],
        [
            "exhausted",
            "returned",
            [7, null, "receiver", 1],
            exhausted_body,
            1
        ],
        ["fn", "returned", [7, 6], plain_body, 1],
        wrong_fn,
        ["constructor", true, [7, 6, 1], 1, plain_body],
        [
            "async",
            "fulfilled",
            [7, 6, "async-receiver", 1],
            async_body,
            1
        ],
        async_wrong_named,
        ["async-leaf", "rejected", "Error", true, false, async_failed],
        ["async-fn", "fulfilled", [7, 6], async_plain, 1],
        async_wrong_fn
    ]);
    assert_eq!(
        actual, expected,
        "ordinary iterator projection strip={strip}"
    );
}

fn assert_iterator_projection_output(stdout: &[u8], strip: bool) {
    let actual: Value = serde_json::from_slice(stdout).expect("iterator observations are JSON");
    let prefix = json!([
        "iterator",
        ["next", 1],
        ["next", 2],
        ["value", 2],
        "selected"
    ]);
    let mut full = prefix.as_array().unwrap().clone();
    full.extend(
        json!(["leaf", ["next", 3], ["value", 3], "close"])
            .as_array()
            .unwrap()
            .clone(),
    );
    let mut wrong = prefix.as_array().unwrap().clone();
    wrong.extend(
        json!([["next", 3], ["value", 3], "close"])
            .as_array()
            .unwrap()
            .clone(),
    );
    let mut failed = prefix.as_array().unwrap().clone();
    failed.extend(json!(["leaf", "close"]).as_array().unwrap().clone());
    let mut exhausted = prefix.as_array().unwrap().clone();
    exhausted.extend(json!(["leaf", ["next", 3]]).as_array().unwrap().clone());
    let mut full_body = full.clone();
    full_body.push(json!("body"));
    let mut exhausted_body = exhausted.clone();
    exhausted_body.push(json!("body"));
    let wrong_row = if strip {
        let mut body = wrong.clone();
        body.push(json!("body"));
        json!(["wrong", wrong, {"value": [null, 6, "receiver", 1], "done": false}, body, 1, true])
    } else {
        json!(["wrong", wrong, "TypeError", wrong])
    };
    let expected = json!([
        ["valid", full, {"value": [7, 6, "receiver", 1], "done": false}, full_body, 1, true],
        wrong_row,
        ["cancel", wrong, {"value": "stop", "done": true}, wrong, 1, true],
        ["leaf", "Error", true, false, failed],
        ["close", "Error", false, true, full],
        ["both", "Error", true, false, failed],
        ["exhausted", exhausted, {"value": [7, null, "receiver", 1], "done": false}, exhausted_body, 1, true]
    ]);
    assert_eq!(actual, expected, "iterator projection strip={strip}");
}

fn prepare_public_kernel_writer(
    root: &Path,
    directory: &Path,
    driver: &Path,
) -> std::path::PathBuf {
    let manifest: Value = serde_json::from_slice(
        &std::fs::read(root.join("packages/lang/deno.json")).expect("read compiler manifest"),
    )
    .expect("parse compiler manifest");
    let specifier = manifest["imports"]["astring"]
        .as_str()
        .expect("compiler declares astring");
    let root_lock: Value = serde_json::from_slice(
        &std::fs::read(root.join("deno.lock")).expect("read repository lock"),
    )
    .expect("parse repository lock");
    let version = root_lock["specifiers"][specifier]
        .as_str()
        .expect("astring resolution in repository lock");
    let package = format!("astring@{version}");
    let entry = &root_lock["npm"][&package];
    assert!(
        entry["integrity"].is_string(),
        "astring integrity in repository lock"
    );

    // The standalone writer imports astring. The workspace lock also lists
    // development tooling, which this test must be able to run without.
    let config = directory.join("deno.json");
    let lock = json!({
        "version": root_lock["version"],
        "specifiers": { (specifier): version },
        "npm": { (package): entry },
        "workspace": { "dependencies": [specifier] },
    });
    std::fs::write(
        &config,
        serde_json::to_vec(&json!({ "imports": { "astring": specifier } }))
            .expect("serialize writer import map"),
    )
    .expect("write standalone writer config");
    std::fs::write(
        directory.join("deno.lock"),
        serde_json::to_vec(&lock).expect("serialize standalone writer lock"),
    )
    .expect("write standalone writer lock");
    let prepared = execute(
        Command::new("deno")
            .current_dir(directory)
            .args(["cache", "--frozen", "--config"])
            .arg(&config)
            .arg(driver),
    )
    .expect("prepare public writer dependencies");
    assert!(
        prepared.status.success(),
        "prepare public writer dependencies: {}",
        String::from_utf8_lossy(&prepared.stderr)
    );
    config
}

#[test]
fn computed_binding_keys_preserve_protected_and_malformed_errors() {
    let temp = TempDir::new().expect("create computed binding error directory");
    for (name, source, diagnostic) in [
        (
            "protected",
            "(kernel:let (object (alias (computed (kernel:= Reflect 7)) value)) (obj))",
            "host-contract v2: write to protected slot Reflect",
        ),
        (
            "malformed",
            "(kernel:let (object (alias (computed \"a\" \"b\") value)) (obj :a 1))",
            "computed pattern key requires exactly one expression",
        ),
    ] {
        let input = temp.path().join(format!("{name}.lykn"));
        let output = temp.path().join(format!("{name}.mjs"));
        std::fs::write(&input, source).expect("write Lykn computed-key control");
        let compiled = execute(
            Command::new(env!("CARGO_BIN_EXE_lykn"))
                .arg("compile")
                .arg(&input)
                .arg("-o")
                .arg(&output),
        )
        .expect("computed-key compile starts");
        assert!(!compiled.status.success(), "{name} unexpectedly compiled");
        assert!(
            String::from_utf8_lossy(&compiled.stderr).contains(diagnostic),
            "{name} diagnostic: {}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        assert!(!output.exists());
    }
}
