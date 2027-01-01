use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use tempfile::TempDir;

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_lykn"))
}

fn write_source(temp: &TempDir, name: &str, source: &str) -> PathBuf {
    let path = temp.path().join(name);
    fs::write(&path, source).expect("write Lykn source fixture");
    path
}

fn execute(command: &mut Command) -> Output {
    command.output().expect("start native CLI process")
}

fn compile_and_run_statement_let(source: &str, stripped: bool) -> Output {
    let temp = TempDir::new().expect("create statement-let fixture");
    let input = write_source(&temp, "statement-let.lykn", source);
    let output = temp.path().join("statement-let.js");
    let mut compile = cli();
    compile.current_dir(temp.path()).arg("compile").arg(&input);
    if stripped {
        compile.arg("--strip-assertions");
    }
    compile.arg("-o").arg(&output);
    let compiled = execute(&mut compile);
    assert!(
        compiled.status.success(),
        "statement-let source failed to compile: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );

    let deno = std::env::var_os("LYKN_TEST_DENO").unwrap_or_else(|| "deno".into());
    execute(
        Command::new(deno)
            .args([
                "run",
                "--no-config",
                "--no-remote",
                "--cached-only",
                "--no-npm",
                "--deny-net",
                "--no-prompt",
            ])
            .arg(output),
    )
}

fn check_and_compile_named_match(source: &str, stripped: bool) -> (Output, Output) {
    let temp = TempDir::new().expect("create named-match fixture");
    let input = write_source(&temp, "named-match.lykn", source);
    let checked = execute(cli().current_dir(temp.path()).arg("check").arg(&input));
    let output = temp.path().join("named-match.js");
    let mut compile = cli();
    compile.current_dir(temp.path()).arg("compile").arg(&input);
    if stripped {
        compile.arg("--strip-assertions");
    }
    let compiled = execute(compile.arg("-o").arg(output));
    (checked, compiled)
}

fn compile_and_run_named_match(source: &str, stripped: bool) -> Output {
    let temp = TempDir::new().expect("create named-match runtime fixture");
    let input = write_source(&temp, "named-match.lykn", source);
    let output = temp.path().join("named-match.js");
    let mut compile = cli();
    compile.current_dir(temp.path()).arg("compile").arg(&input);
    if stripped {
        compile.arg("--strip-assertions");
    }
    compile.arg("-o").arg(&output);
    let compiled = execute(&mut compile);
    assert!(
        compiled.status.success(),
        "named-match source failed to compile: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );

    let deno = std::env::var_os("LYKN_TEST_DENO").unwrap_or_else(|| "deno".into());
    execute(
        Command::new(deno)
            .args([
                "run",
                "--no-config",
                "--no-remote",
                "--cached-only",
                "--no-npm",
                "--deny-net",
                "--no-prompt",
            ])
            .arg(output),
    )
}

fn semantic_errors() -> [(&'static str, &'static str); 2] {
    [
        (
            "typed literal mismatch",
            "(bind :number amount \"wrong\")\n",
        ),
        (
            "incomplete top-level match",
            "(type Outcome :constructors (Accepted Rejected))\n(match Accepted (Accepted 1))\n",
        ),
    ]
}

#[test]
fn nested_exact_callable_type_positions_compile_and_run() {
    for spelling in ["function", "->"] {
        for (types, params, call) in [
            (
                "(:number (:Box :number))",
                ":number amount (:Box :number) _box",
                "42 wrapped",
            ),
            (
                "((:Box :number) :number)",
                "(:Box :number) _box :number amount",
                "wrapped 42",
            ),
            (
                "(:number (:-> (:number) :number))",
                ":number amount (:-> (:number) :number) _op",
                "42 (fn (:number n) (+ n 1))",
            ),
            (
                "((:-> (:number) :number) :number)",
                "(:-> (:number) :number) _op :number amount",
                "(fn (:number n) (+ n 1)) 42",
            ),
        ] {
            let source = format!(
                "(type (Box A) :constructors ((Wrap :A value)))\n\
                 (bind (:{spelling} {types} :number) second (fn ({params}) amount))\n\
                 (bind (:Box :number) wrapped (Box:Wrap 41))\n\
                 (console:log (second {call}))\n"
            );
            let result = compile_and_run_named_match(&source, false);
            assert!(
                result.status.success(),
                "runtime failed: {}",
                String::from_utf8_lossy(&result.stderr)
            );
            assert_eq!(result.stdout, b"42\n", "{source}");
        }
    }
}

#[test]
fn check_and_compile_routes_share_semantic_rejections_without_output() {
    for (name, source_text) in semantic_errors() {
        let temp = TempDir::new().expect("create semantic error fixture");
        let source = write_source(&temp, "input.lykn", source_text);

        let checked = execute(cli().current_dir(temp.path()).arg("check").arg(&source));
        let check_stderr = String::from_utf8_lossy(&checked.stderr);
        eprintln!(
            "NATIVE_SEMANTIC route=check case={name:?} status={:?} stdout={:?} stderr={check_stderr:?}",
            checked.status.code(),
            checked.stdout
        );
        assert!(!checked.status.success(), "check accepted {name}");
        assert!(checked.stdout.is_empty(), "check emitted stdout for {name}");
        assert!(
            check_stderr.contains("error:"),
            "missing error category: {check_stderr}"
        );
        assert!(
            check_stderr.contains(if name == "typed literal mismatch" {
                "incompatible with string literal"
            } else {
                "non-exhaustive match"
            }),
            "missing semantic diagnostic: {check_stderr}"
        );
        if name == "incomplete top-level match" {
            assert!(check_stderr.contains("2:1: error: non-exhaustive match"));
            assert!(check_stderr.contains("suggestion: add a wildcard"));
        }
        assert!(!temp.path().join("input.js").exists());
        assert!(!temp.path().join("input.d.ts").exists());

        for stripped in [false, true] {
            let mut command = cli();
            command.current_dir(temp.path()).arg("compile").arg(&source);
            if stripped {
                command.arg("--strip-assertions");
            }
            let compiled = execute(&mut command);
            let stderr = String::from_utf8_lossy(&compiled.stderr);
            eprintln!(
                "NATIVE_SEMANTIC route=stdout stripped={stripped} case={name:?} status={:?} stdout={:?} stderr={stderr:?}",
                compiled.status.code(),
                compiled.stdout
            );
            assert!(!compiled.status.success(), "compile accepted {name}");
            assert!(
                compiled.stdout.is_empty(),
                "compile emitted payload for {name}"
            );
            assert!(stderr.contains(if name == "typed literal mismatch" {
                "incompatible with string literal"
            } else {
                "non-exhaustive match"
            }));
        }

        let json = execute(
            cli()
                .current_dir(temp.path())
                .arg("compile")
                .arg(&source)
                .arg("--kernel-json"),
        );
        assert!(!json.status.success(), "kernel JSON accepted {name}");
        assert!(
            json.stdout.is_empty(),
            "kernel JSON emitted payload for {name}"
        );

        let output = temp.path().join("existing.js");
        let declaration = output.with_extension("d.ts");
        fs::write(&output, b"js sentinel\n").unwrap();
        fs::write(&declaration, b"dts sentinel\n").unwrap();
        let file = execute(
            cli()
                .current_dir(temp.path())
                .arg("compile")
                .arg(&source)
                .arg("-o")
                .arg(&output),
        );
        assert!(!file.status.success(), "file compile accepted {name}");
        assert_eq!(fs::read(&output).unwrap(), b"js sentinel\n");
        assert_eq!(fs::read(&declaration).unwrap(), b"dts sentinel\n");
    }
}

#[test]
fn statement_let_dispatch_and_scope_are_preserved_in_both_modes() {
    let cases = [
        (
            "qualified case and payload",
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (bind first (Choice:Alpha 17))\n\
             (let (picked (Choice:Beta 29))\n\
               (console:log (match picked\n\
                 ((Choice:Alpha alpha) (template \"alpha:\" alpha))\n\
                 ((Choice:Beta beta) (template \"beta:\" beta)))))",
            b"beta:29\n".as_slice(),
        ),
        (
            "namespace used only inside its scope",
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (let (picked (Choice:Beta 29))\n\
               (console:log (match picked\n\
                 ((Choice:Alpha alpha) (template \"alpha:\" alpha))\n\
                 ((Choice:Beta beta) (template \"beta:\" beta)))))",
            b"beta:29\n".as_slice(),
        ),
        (
            "literal result arms",
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (bind first (Choice:Alpha 17))\n\
             (let (picked (Choice:Beta 29))\n\
               (console:log (match picked\n\
                 ((Choice:Alpha a) \"alpha\")\n\
                 ((Choice:Beta b) \"beta\"))))",
            b"beta\n".as_slice(),
        ),
        (
            "wildcard arm",
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (bind first (Choice:Alpha 17))\n\
             (let (picked (Choice:Beta 29))\n\
               (console:log (match picked\n\
                 ((Choice:Alpha a) \"alpha\")\n\
                 (_ \"fallback\"))))",
            b"fallback\n".as_slice(),
        ),
    ];
    for (name, source, expected) in cases {
        let outcomes: Vec<_> = [false, true]
            .into_iter()
            .map(|stripped| (stripped, compile_and_run_statement_let(source, stripped)))
            .collect();
        for (stripped, output) in &outcomes {
            assert!(
                output.status.success(),
                "statement-let {name} runtime failed in stripped={stripped}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(
                output.stdout, expected,
                "wrong statement-let {name} output in stripped={stripped}"
            );
        }
    }
}

#[test]
fn named_fielded_values_require_complete_owner_family_in_retained_positions() {
    let cases = [
        (
            "alpha selected",
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (func partial :args () :returns :any :body\n\
               (do (bind selected (Choice:Alpha 17))\n\
                   (match selected ((Choice:Alpha value) value))))",
        ),
        (
            "beta selected",
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (func partial :args () :returns :any :body\n\
               (do (bind selected (Choice:Beta 29))\n\
                   (match selected ((Choice:Alpha value) value))))",
        ),
        (
            "transitive aliases",
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (func partial :args () :returns :any :body\n\
               (do (bind selected (Choice:Beta 29))\n\
                   (bind first selected second first)\n\
                   (match second ((Choice:Alpha value) value))))",
        ),
        (
            "scoped let aliases",
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (func partial :args () :returns :any :body\n\
               (let (selected (Choice:Beta 29) first selected second first)\n\
                 (match second ((Choice:Alpha value) value))))",
        ),
        (
            "call argument position",
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (func partial :args () :returns :any :body\n\
               (do (bind selected (Choice:Beta 29))\n\
                   (console:log (match selected ((Choice:Alpha value) value)))))",
        ),
        (
            "initializer position",
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (func partial :args () :returns :any :body\n\
               (do (bind selected (Choice:Beta 29))\n\
                   (bind result (match selected ((Choice:Alpha value) value)))\n\
                   result))",
        ),
        (
            "explicit return position",
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (func partial :args () :returns :any :body\n\
               (do (bind selected (Choice:Beta 29))\n\
                   (return (match selected ((Choice:Alpha value) value)))))",
        ),
    ];

    for (name, source) in cases {
        for stripped in [false, true] {
            let (checked, compiled) = check_and_compile_named_match(source, stripped);
            let check_stderr = String::from_utf8_lossy(&checked.stderr);
            let compile_stderr = String::from_utf8_lossy(&compiled.stderr);
            assert!(
                !checked.status.success(),
                "check accepted {name}: {check_stderr}"
            );
            assert!(
                check_stderr.contains("non-exhaustive match: missing '(Beta _)'"),
                "missing exact full-family diagnostic for {name}: {check_stderr}"
            );
            assert!(
                !compiled.status.success(),
                "compile accepted {name} in stripped={stripped}: {compile_stderr}"
            );
            assert!(
                compile_stderr.contains("non-exhaustive match: missing '(Beta _)'"),
                "missing exact compile diagnostic for {name} in stripped={stripped}: {compile_stderr}"
            );
            assert!(compiled.stdout.is_empty());
        }
    }
}

#[test]
fn named_fielded_value_evidence_respects_lexical_capture_and_escape() {
    let cases = [
        (
            "local parameter shadow preserves the outer alias",
            true,
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (bind value (Choice:Alpha 17) alias value)\n\
             (func ignored :args (:any value) :body 0)\n\
             (console:log (match alias ((Choice:Alpha n) n)))",
        ),
        (
            "stored object expires its aliases",
            false,
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (bind value (Choice:Alpha 17) alias value)\n\
             (bind box (obj :selected value))\n\
             (console:log (match alias ((Choice:Alpha n) n)))",
        ),
        (
            "existing deferred capture expires its origin",
            false,
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (bind value (Choice:Alpha 17) alias value)\n\
             (func hold :args () :body value)\n\
             (console:log (match alias ((Choice:Alpha n) n)))",
        ),
        (
            "forward deferred capture expires its origin",
            false,
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (func hold :args () :body value)\n\
             (bind value (Choice:Alpha 17) alias value)\n\
             (console:log (match alias ((Choice:Alpha n) n)))",
        ),
        (
            "qualified member read in stored closure captures origin",
            false,
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (bind value (Choice:Alpha 17) alias value)\n\
             (bind callback (fn () value:value))\n\
             (console:log (match alias ((Choice:Alpha n) n)))",
        ),
        (
            "qualified member call in stored closure captures origin",
            false,
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (bind value (Choice:Alpha 17) alias value)\n\
             (bind callback (fn () (value:to-string)))\n\
             (console:log (match alias ((Choice:Alpha n) n)))",
        ),
        (
            "nested forward local does not shadow outer alias",
            true,
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (bind value (Choice:Alpha 17) alias value)\n\
             (func outer :args () :body\n\
               (func hold :args () :body value)\n\
               (bind value (Choice:Beta 29))\n\
               0)\n\
             (console:log (match alias ((Choice:Alpha n) n)))",
        ),
        (
            "completed function-local producer is captured by nested callable",
            false,
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (func selected :args () :body\n\
               (bind value (Choice:Alpha 17) alias value)\n\
               (func hold :args () :body value)\n\
               (console:log (match alias ((Choice:Alpha n) n))))\n\
             (selected)",
        ),
        (
            "direct first argument escapes after later arguments evaluate",
            true,
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (func sink :args (:any ignored :any selected) :body selected)\n\
             (bind value (Choice:Alpha 17))\n\
             (console:log (sink value (match value ((Choice:Alpha n) n))))",
        ),
        (
            "completed nested escape invalidates the following argument",
            false,
            "(type Choice :constructors ((Alpha :number value) (Beta :number value)))\n\
             (func sink :args (:any ignored :any selected) :body selected)\n\
             (func escape :args (:any selected) :body 0)\n\
             (bind value (Choice:Alpha 17))\n\
             (console:log (sink (escape value) (match value ((Choice:Alpha n) n))))",
        ),
    ];

    for (name, expect_diagnostic, source) in cases {
        for stripped in [false, true] {
            let (checked, compiled) = check_and_compile_named_match(source, stripped);
            let check_stderr = String::from_utf8_lossy(&checked.stderr);
            let compile_stderr = String::from_utf8_lossy(&compiled.stderr);
            assert_eq!(
                checked.status.success(),
                !expect_diagnostic,
                "unexpected check result for {name}: {check_stderr}"
            );
            assert_eq!(
                compiled.status.success(),
                !expect_diagnostic,
                "unexpected compile result for {name} in stripped={stripped}: {compile_stderr}"
            );
            if expect_diagnostic {
                assert!(
                    check_stderr.contains("non-exhaustive match: missing '(Beta _)'")
                        && compile_stderr.contains("non-exhaustive match: missing '(Beta _)'")
                );
            }
        }
    }
}

#[test]
fn resolved_singleton_values_prove_the_local_zero_field_case_family() {
    let complete = [
        (
            "direct singleton subject",
            "(type Reading :constructors ((Value :number amount) Missing))\n\
             (console:log (match Reading:Missing\n\
               ((Reading:Value n) (+ n 1))\n\
               (Reading:Missing \"empty\")))",
            b"empty\n".as_slice(),
        ),
        (
            "namespace alias and S02 value alias",
            "(type Reading :constructors ((Value :number amount) Missing))\n\
             (bind family Reading none family:Missing alias none)\n\
             (console:log (match alias\n\
               ((Reading:Value n) (+ n 1))\n\
               (Reading:Missing \"empty\")))",
            b"empty\n".as_slice(),
        ),
    ];
    for (name, source, expected) in complete {
        let outcomes: Vec<_> = [false, true]
            .into_iter()
            .map(|stripped| (stripped, compile_and_run_statement_let(source, stripped)))
            .collect();
        for (stripped, output) in outcomes {
            assert!(
                output.status.success(),
                "complete singleton match {name} failed in stripped={stripped}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(output.stdout, expected, "wrong output for {name}");
        }
    }

    for (name, source) in [
        (
            "direct singleton",
            "(type Reading :constructors ((Fault :string reason) Missing))\n\
             (func inspect :args () :body\n\
               (console:log (match Reading:Missing (Reading:Missing \"empty\"))))",
        ),
        (
            "immutable alias chain",
            "(type Reading :constructors ((Fault :string reason) Missing))\n\
             (bind source Reading:Missing first source second first)\n\
             (console:log (match second (Reading:Missing \"empty\")))",
        ),
    ] {
        for stripped in [false, true] {
            let (checked, compiled) = check_and_compile_named_match(source, stripped);
            let check_stderr = String::from_utf8_lossy(&checked.stderr);
            let compile_stderr = String::from_utf8_lossy(&compiled.stderr);
            assert!(!checked.status.success(), "check accepted {name}");
            assert!(check_stderr.contains("non-exhaustive match: missing '(Fault _)'"));
            assert!(!compiled.status.success(), "compile accepted {name}");
            assert!(compile_stderr.contains("non-exhaustive match: missing '(Fault _)'"));
        }
    }

    let foreign = "(type Left :constructors ((Node :number value) Missing))\n\
                   (type Right :constructors ((Node :number value) Missing))\n\
                   (console:log (match Left:Missing\n\
                     (Right:Missing \"wrong\")\n\
                     (_ \"fallback\")))";
    let (checked, compiled) = check_and_compile_named_match(foreign, false);
    let check_stderr = String::from_utf8_lossy(&checked.stderr);
    let compile_stderr = String::from_utf8_lossy(&compiled.stderr);
    assert!(!checked.status.success());
    assert!(
        check_stderr.contains("belongs to a different type; expected a constructor from 'Left'")
    );
    assert!(!compiled.status.success());
    assert!(
        compile_stderr.contains("belongs to a different type; expected a constructor from 'Left'")
    );

    let fielded_function = "(type Reading :constructors ((Value :number amount) Missing))\n\
                            (bind constructor Reading:Value)\n\
                            (console:log (match constructor (Reading:Missing \"empty\")))";
    let (checked, compiled) = check_and_compile_named_match(fielded_function, false);
    assert!(
        checked.status.success(),
        "fielded constructor function was incorrectly proved: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
    assert!(compiled.status.success());

    let zero_argument_call = "(type Reading :constructors ((Value :number amount) Missing))\n\
                             (console:log (match (Reading:Missing) (Reading:Missing \"empty\")))";
    let (checked, compiled) = check_and_compile_named_match(zero_argument_call, false);
    for result in [&checked, &compiled] {
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(!result.status.success());
        assert!(
            stderr.contains("zero-field case 'Reading:Missing' is a value and cannot be called"),
            "zero-argument call did not retain its distinct diagnostic: {stderr}"
        );
    }

    let shared = "(type Reading :constructors ((Value :number amount) Missing))\n\
                  (func send :args (:any value) :body value)\n\
                  (bind family Reading first Reading:Missing second family:Missing)\n\
                  (send first)\n\
                  (bind newest Reading:Missing)\n\
                  (console:log (match second (Reading:Missing \"expired\")))\n\
                  (console:log (match newest (Reading:Missing \"fresh\")))";
    let (checked, compiled) = check_and_compile_named_match(shared, false);
    let check_stderr = String::from_utf8_lossy(&checked.stderr);
    let compile_stderr = String::from_utf8_lossy(&compiled.stderr);
    assert!(!checked.status.success());
    assert_eq!(check_stderr.matches("non-exhaustive match").count(), 1);
    assert!(check_stderr.contains("non-exhaustive match: missing '(Value _)'"));
    assert!(!compiled.status.success());
    assert_eq!(compile_stderr.matches("non-exhaustive match").count(), 1);
    assert!(compile_stderr.contains("non-exhaustive match: missing '(Value _)'"));
    assert!(
        check_stderr.contains("7:14: error: non-exhaustive match: missing '(Value _)'"),
        "wrong match was rejected: {check_stderr}"
    );
    assert!(
        compile_stderr.contains("7:14: error: non-exhaustive match: missing '(Value _)'"),
        "wrong match was rejected: {compile_stderr}"
    );

    let reescaped_old_alias = "(type Reading :constructors ((Value :number amount) Missing))\n\
                              (func send :args (:any value) :body value)\n\
                              (bind old Reading:Missing)\n\
                              (send old)\n\
                              (bind newest Reading:Missing)\n\
                              (send old)\n\
                              (console:log (match newest (Reading:Missing \"fresh\")))";
    let (checked, compiled) = check_and_compile_named_match(reescaped_old_alias, false);
    for result in [&checked, &compiled] {
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(
            result.status.success(),
            "re-escaping an old alias retained proof of the shared singleton: {stderr}"
        );
    }

    let direct_argument_then_match = "(type Reading :constructors ((Value :number amount) Missing))\n\
                                     (func send :args (:any value) :body value)\n\
                                     (bind alias Reading:Missing)\n\
                                     (send Reading:Missing\n\
                                       (console:log (match alias\n\
                                         (Reading:Missing \"seen\"))))";
    let (checked, compiled) = check_and_compile_named_match(direct_argument_then_match, false);
    for result in [&checked, &compiled] {
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(!result.status.success());
        assert!(stderr.contains("non-exhaustive match: missing '(Value _)'"));
    }

    let nested_escape_before_match = "(type Reading :constructors ((Value :number amount) Missing))\n\
                                      (func send :args (:any value) :body value)\n\
                                      (bind alias Reading:Missing)\n\
                                      (send (send alias)\n\
                                        (console:log (match alias\n\
                                          (Reading:Missing \"seen\"))))";
    let (checked, compiled) = check_and_compile_named_match(nested_escape_before_match, false);
    assert!(
        checked.status.success(),
        "completed nested call should expire singleton evidence before later arguments: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
    assert!(
        compiled.status.success(),
        "completed nested call should expire singleton evidence before later arguments: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
}

#[test]
fn same_owner_conditional_results_join_without_leaking_branch_effects() {
    let nested_tail_join = "(type Reading :constructors ((Value :number amount) Missing))\n\
                           (bind selected (if true\n\
                             (do (let (inner (Reading:Value 7)) inner))\n\
                             Reading:Missing))\n\
                           (console:log (match selected\n\
                             ((Reading:Value amount) amount)\n\
                             (Reading:Missing 23)))";
    let output = compile_and_run_statement_let(nested_tail_join, false);
    assert!(
        output.status.success(),
        "nested do/let result failed to join: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"7\n");

    let complete_join = "(type Reading :constructors ((Value :number amount) Missing))\n\
                         (bind selected (if false (Reading:Value 7) Reading:Missing))\n\
                         (console:log (match selected\n\
                           ((Reading:Value amount) amount)\n\
                           (Reading:Missing 23)))";
    for stripped in [false, true] {
        let output = compile_and_run_statement_let(complete_join, stripped);
        assert!(
            output.status.success(),
            "complete same-owner join failed with stripped={stripped}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, b"23\n");
    }

    for (name, source, missing) in [
        (
            "if direct value",
            "(type Reading :constructors ((Value :number amount) Missing))\n\
             (console:log (match (if true Reading:Missing (Reading:Value 7))\n\
               (Reading:Missing \"empty\")))",
            "(Value _)",
        ),
        (
            "cond through alias",
            "(type Reading :constructors ((Value :number amount) Missing))\n\
             (bind selected (cond (false Reading:Missing)\n\
               (:else (Reading:Value 7))) alias selected)\n\
             (console:log (match alias ((Reading:Value amount) amount)))",
            "Missing",
        ),
        (
            "throwing alternate",
            "(type Reading :constructors ((Value :number amount) Missing))\n\
             (bind selected (if true (Reading:Value 7)\n\
               (throw (new Error \"no normal result\"))))\n\
             (console:log (match selected ((Reading:Value amount) amount)))",
            "Missing",
        ),
        (
            "branch-local escape does not leak to the other alternative",
            "(type Reading :constructors ((Value :number amount) Missing))\n\
             (func send :args (:any value) :body value)\n\
             (func selected :args (:boolean choose) :body\n\
               (bind x (Reading:Value 17))\n\
               (if choose (send x)\n\
                 (console:log (match x ((Reading:Value amount) amount)))) )\n\
             (selected false)",
            "Missing",
        ),
    ] {
        for stripped in [false, true] {
            let (checked, compiled) = check_and_compile_named_match(source, stripped);
            for output in [&checked, &compiled] {
                let stderr = String::from_utf8_lossy(&output.stderr);
                assert!(
                    !output.status.success(),
                    "{name} did not prove the same owner family: {stderr}"
                );
                assert!(
                    stderr.contains(&format!("non-exhaustive match: missing '{missing}'")),
                    "{name} lost the exact missing-case diagnostic: {stderr}"
                );
            }
        }
    }

    let mixed_owner = "(type Reading :constructors ((Value :number amount) Missing))\n\
                       (type Other :constructors ((Other :number amount) Fault))\n\
                       (bind selected (if true (Reading:Value 7) Other:Fault))\n\
                       (console:log (match selected ((Reading:Value amount) amount)))";
    let (checked, compiled) = check_and_compile_named_match(mixed_owner, false);
    assert!(
        checked.status.success(),
        "mixed-owner branch was proved: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
    assert!(
        compiled.status.success(),
        "mixed-owner branch was proved: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
}

#[test]
fn conditional_join_effects_reach_all_sources_without_crossing_siblings() {
    let joined_escape = "(type Reading :constructors ((Value :number amount) Missing))\n\
                         (func send :args (:any input) :body input)\n\
                         (bind x (Reading:Value 17) y (Reading:Value 29)\n\
                               z (Reading:Value 41) first (if true x y)\n\
                               joined (if false first z))\n\
                         (send joined)\n\
                         (console:log (match x ((Reading:Value n) n)))\n\
                         (console:log (match y ((Reading:Value n) n)))\n\
                         (console:log (match z ((Reading:Value n) n)))";
    let output = compile_and_run_statement_let(joined_escape, false);
    assert!(
        output.status.success(),
        "escaping a nested join retained a source proof: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"17\n29\n41\n");

    let source_escape = "(type Reading :constructors ((Value :number amount) Missing))\n\
                         (func send :args (:any input) :body input)\n\
                         (bind x (Reading:Value 17) y (Reading:Value 29)\n\
                               joined (if true x y))\n\
                         (send x)\n\
                         (console:log (match joined ((Reading:Value n) n)))\n\
                         (console:log (match y ((Reading:Value n) n)))";
    let (checked, compiled) = check_and_compile_named_match(source_escape, false);
    for output in [&checked, &compiled] {
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "unexpected acceptance: {stderr}");
        assert_eq!(stderr.matches("non-exhaustive match").count(), 1);
        assert!(stderr.contains("non-exhaustive match: missing 'Missing'"));
    }
}

#[test]
fn conditional_join_checks_shapes_for_every_actual_case() {
    let same_case = "(type Reading :constructors ((Value :number amount) Missing))\n\
                     (bind selected (if true (Reading:Value 17) (Reading:Value 29)))\n\
                     (console:log (match selected\n\
                       ((obj :amount n) n)\n\
                       ((Reading:Value n) n)))";
    let (checked, compiled) = check_and_compile_named_match(same_case, false);
    for output in [&checked, &compiled] {
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(stderr.contains("non-exhaustive match: missing 'Missing'"));
    }

    let mixed_shape = "(type Reading :constructors ((Value :number amount) Missing))\n\
                       (bind selected (if true (Reading:Value 17) Reading:Missing))\n\
                       (console:log (match selected\n\
                         ((obj :amount n) n)\n\
                         ((Reading:Value n) n)))";
    let (checked, compiled) = check_and_compile_named_match(mixed_shape, false);
    assert!(
        checked.status.success(),
        "object field inspection was treated as safe for a zero-field branch: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
    assert!(compiled.status.success());

    let tag_shape = "(type Reading :constructors ((Value :number amount) Missing))\n\
                     (bind selected (if true (Reading:Value 17) Reading:Missing))\n\
                     (console:log (match selected\n\
                       ((obj :tag \"Value\") 17)\n\
                       ((Reading:Value n) n)))";
    let (checked, compiled) = check_and_compile_named_match(tag_shape, false);
    for output in [&checked, &compiled] {
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(stderr.contains("non-exhaustive match: missing 'Missing'"));
    }
}

#[test]
fn explicit_throw_ends_surface_sequence_before_dead_tail() {
    let escape_before_throw = r#"(type Reading :constructors ((Value :number amount) Missing))
(func send :args (:any input) :body input)
(bind value (Reading:Value 17))
(if false (do (send value) (throw (new Error "abort")) 0))
(console:log (match value ((Reading:Value n) n)))"#;
    let (checked, compiled) = check_and_compile_named_match(escape_before_throw, false);
    for output in [&checked, &compiled] {
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(stderr.contains("non-exhaustive match: missing 'Missing'"));
    }

    let throw_before_foreign_tail = r#"(type Reading :constructors ((Value :number amount) Missing))
(type Other :constructors (Missing))
(bind value (if true (Reading:Value 17) (do (throw (new Error "abort")) Other:Missing)))
(console:log (match value ((Reading:Value n) n)))"#;
    let (checked, compiled) = check_and_compile_named_match(throw_before_foreign_tail, false);
    for output in [&checked, &compiled] {
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "unexpected acceptance: {stderr}");
        assert!(stderr.contains("non-exhaustive match: missing 'Missing'"));
    }

    let escape_before_let_throw = r#"(type Reading :constructors ((Value :number amount) Missing))
(func send :args (:any input) :body input)
(bind value (Reading:Value 17))
(if false (let (stopped 0) (send value) (throw (new Error "abort")) stopped))
(console:log (match value ((Reading:Value n) n)))"#;
    let (checked, compiled) = check_and_compile_named_match(escape_before_let_throw, false);
    for output in [&checked, &compiled] {
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(stderr.contains("non-exhaustive match: missing 'Missing'"));
    }
}

#[test]
fn origin_only_conditional_alias_expires_only_its_tracked_source() {
    let source = r#"(type Reading :constructors ((Value :number amount) Missing))
(func send :args (:any input) :body input)
(bind x (Reading:Value 23) y (Reading:Value 41))
(bind open-choice (if true x (obj :tag "Value")))
(send open-choice)
(console:log (match x ((Reading:Value n) n)))
(console:log (match y ((Reading:Value n) n)))"#;
    let (checked, compiled) = check_and_compile_named_match(source, false);
    for output in [&checked, &compiled] {
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert_eq!(
            stderr.matches("non-exhaustive match").count(),
            1,
            "{stderr}"
        );
        assert!(stderr.contains("7:14: error: non-exhaustive match: missing 'Missing'"));
    }

    let shadowed = r#"(type Reading :constructors ((Value :number amount) Missing))
(func send :args (:any input) :body input)
(bind x (Reading:Value 23))
(send (if true (let (x (Reading:Value 41)) x) Reading:Missing))
(console:log (match x ((Reading:Value n) n)))"#;
    let (checked, compiled) = check_and_compile_named_match(shadowed, false);
    for output in [&checked, &compiled] {
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(stderr.contains("non-exhaustive match: missing 'Missing'"));
    }
}

#[test]
fn cells_and_reset_expire_stored_subject_origins_in_both_modes() {
    let cell = r#"(type Reading :constructors ((Value :number amount) Missing))
(bind x (Reading:Value 23) alias x store (cell alias))
(reset! store Reading:Missing)
(console:log (match (express store) ((Reading:Value n) n) (_ "empty")))
(console:log (match x ((Reading:Value n) n)))"#;
    let (checked, compiled) = check_and_compile_named_match(cell, false);
    assert!(
        checked.status.success(),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    for stripped in [false, true] {
        let runtime = compile_and_run_named_match(cell, stripped);
        assert!(
            runtime.status.success(),
            "{}",
            String::from_utf8_lossy(&runtime.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&runtime.stdout), "empty\n23\n");
    }

    let reset = r#"(type Reading :constructors ((Value :number amount) Missing))
(bind x (Reading:Value 23) store (cell null))
(reset! store x)
(console:log (match x ((Reading:Value n) n)))"#;
    let (checked, compiled) = check_and_compile_named_match(reset, false);
    assert!(
        checked.status.success(),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    for stripped in [false, true] {
        let runtime = compile_and_run_named_match(reset, stripped);
        assert!(
            runtime.status.success(),
            "{}",
            String::from_utf8_lossy(&runtime.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&runtime.stdout), "23\n");
    }
}

#[test]
fn mixed_conditional_reset_value_keeps_native_emission_and_effects() {
    let source = r#"(type Reading :constructors ((Value :number amount) Missing))
(type Other :constructors ((Value :number amount) Missing))
(func send :args (:any input) :body input)
(func sink :args (:any first :any second) :body second)
(bind x (Reading:Value 17) alias x y (Reading:Value 41))
(bind holder (cell null))
(reset! holder (if true x null))
(console:log (match alias ((Reading:Value n) n)))
(console:log (match y ((Reading:Value n) n) (Reading:Missing 0)))"#;

    for stripped in [false, true] {
        let runtime = compile_and_run_named_match(source, stripped);
        assert!(
            runtime.status.success(),
            "stripped={stripped}: {}",
            String::from_utf8_lossy(&runtime.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&runtime.stdout), "17\n41\n");
    }
}

#[test]
fn storage_and_updater_effects_resolve_the_actual_value_origin() {
    let preserved = [
        (
            "symbol-shadow",
            r#"(type Reading :constructors ((Value :number amount) Missing))
(bind x (Reading:Value 17) holder (obj) key (Symbol "stored"))
(set-symbol! holder key (if true (let (x (Reading:Value 29)) x) null))
(console:log (match x ((Reading:Value n) n)))"#,
        ),
        (
            "object-shadow",
            r#"(type Reading :constructors ((Value :number amount) Missing))
(bind x (Reading:Value 17))
(bind holder (obj :stored (if true (let (x (Reading:Value 29)) x) null)))
(console:log (match x ((Reading:Value n) n)))"#,
        ),
        (
            "array-shadow",
            r#"(type Reading :constructors ((Value :number amount) Missing))
(bind x (Reading:Value 17))
(bind holder #a((if true (let (x (Reading:Value 29)) x) null)))
(console:log (match x ((Reading:Value n) n)))"#,
        ),
        (
            "array-shadow-in-conditional",
            r#"(type Reading :constructors ((Value :number amount) Missing))
(bind x (Reading:Value 17))
(bind holder (if true #a((let (x (Reading:Value 29)) x)) null))
(console:log (match x ((Reading:Value n) n)))"#,
        ),
        (
            "grouped-set-shadow",
            r#"(type Reading :constructors ((Value :number amount) Missing))
(bind x (Reading:Value 17) holder (obj :stored null))
(multi-set! ((holder:stored (if true (let (x (Reading:Value 29)) x) null))))
(console:log (match x ((Reading:Value n) n)))"#,
        ),
    ];

    for (name, source) in preserved {
        let (checked, compiled) = check_and_compile_named_match(source, false);
        for output in [&checked, &compiled] {
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(
                !output.status.success(),
                "{name} shadow was treated as outer value"
            );
            assert!(
                stderr.contains("non-exhaustive match: missing 'Missing'"),
                "{stderr}"
            );
        }
    }

    let invalidated = [
        (
            "swap-extra",
            r#"(type Reading :constructors ((Value :number amount) Missing))
(func keep-first :args (:any current :any extra) :body current)
(bind x (Reading:Value 17) holder (cell 0))
(swap! holder keep-first (if true x null))
(console:log (match x ((Reading:Value n) n)))"#,
        ),
        (
            "multi-swap-extra",
            r#"(type Reading :constructors ((Value :number amount) Missing))
(func keep-first :args (:any current :any extra) :body current)
(bind x (Reading:Value 17) holder (cell 0))
(multi-swap! ((holder keep-first (if true x null))))
(console:log (match x ((Reading:Value n) n)))"#,
        ),
        (
            "object-store",
            r#"(type Reading :constructors ((Value :number amount) Missing))
(bind x (Reading:Value 17))
(bind holder (obj :stored (if true x null)))
(console:log (match x ((Reading:Value n) n)))"#,
        ),
        (
            "array-store",
            r#"(type Reading :constructors ((Value :number amount) Missing))
(bind x (Reading:Value 17))
(bind holder #a((if true x null)))
(console:log (match x ((Reading:Value n) n)))"#,
        ),
        (
            "array-store-in-conditional",
            r#"(type Reading :constructors ((Value :number amount) Missing))
(bind x (Reading:Value 17))
(bind holder (if true #a(x) null))
(console:log (match x ((Reading:Value n) n)))"#,
        ),
        (
            "array-store-through-let-alias",
            r#"(type Reading :constructors ((Value :number amount) Missing))
(bind x (Reading:Value 17))
(bind holder (let (y x) #a(y)))
(console:log (match x ((Reading:Value n) n)))"#,
        ),
        (
            "object-store-in-conditional",
            r#"(type Reading :constructors ((Value :number amount) Missing))
(bind x (Reading:Value 17))
(bind holder (if true (obj :key x) null))
(console:log (match x ((Reading:Value n) n)))"#,
        ),
        (
            "grouped-set-store",
            r#"(type Reading :constructors ((Value :number amount) Missing))
(bind x (Reading:Value 17) holder (obj :stored null))
(multi-set! ((holder:stored (if true x null))))
(console:log (match x ((Reading:Value n) n)))"#,
        ),
    ];

    for (name, source) in invalidated {
        let (checked, compiled) = check_and_compile_named_match(source, false);
        for output in [&checked, &compiled] {
            assert!(
                output.status.success(),
                "{name} storage should have dropped proof: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        for stripped in [false, true] {
            let runtime = compile_and_run_named_match(source, stripped);
            assert!(
                runtime.status.success(),
                "{name} runtime failed: {}",
                String::from_utf8_lossy(&runtime.stderr)
            );
            assert_eq!(String::from_utf8_lossy(&runtime.stdout), "17\n", "{name}");
        }
    }
}

#[test]
fn call_argument_effects_follow_evaluation_order_and_keep_fresh_origins() {
    let direct_argument = r#"(type Reading :constructors ((Value :number amount) Missing))
(func sink :args (:any first :any second) :body second)
(bind x (Reading:Value 23))
(sink x (match x ((Reading:Value n) n)))"#;
    let (checked, compiled) = check_and_compile_named_match(direct_argument, false);
    for output in [&checked, &compiled] {
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(stderr.contains("non-exhaustive match: missing 'Missing'"));
    }

    let completed_nested_call = r#"(type Reading :constructors ((Value :number amount) Missing))
(func send :args (:any input) :body input)
(func sink :args (:any first :any second) :body second)
(bind x (Reading:Value 23))
(console:log (sink (send x) (match x ((Reading:Value n) n))))"#;
    for stripped in [false, true] {
        let runtime = compile_and_run_named_match(completed_nested_call, stripped);
        assert!(
            runtime.status.success(),
            "{}",
            String::from_utf8_lossy(&runtime.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&runtime.stdout), "23\n");
    }

    let reconstructed = r#"(type Reading :constructors ((Value :number amount) Missing))
(func keep :args (:any input) :body input)
(bind x (Reading:Value 23))
(keep x)
(bind again (Reading:Value x:amount))
(console:log (match again ((Reading:Value n) n)))"#;
    let (checked, compiled) = check_and_compile_named_match(reconstructed, false);
    for output in [&checked, &compiled] {
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(stderr.contains("non-exhaustive match: missing 'Missing'"));
    }
}

#[test]
fn a_case_alias_cannot_replace_the_payload_in_either_mode() {
    let source = r#"(type Reading :constructors ((Value :number amount) Missing))
(bind original (Reading:Value 23) alias original)
(set! alias:amount "changed")"#;
    let dynamic = r#"(type Reading :constructors ((Value :number amount) Missing))
(bind original (Reading:Value 23) alias original)
(console:log (Reflect:set alias "amount" "changed"))
(console:log (match original
  ((Reading:Value n) n)
  (Reading:Missing 0)))"#;
    for stripped in [false, true] {
        let (checked, compiled) = check_and_compile_named_match(source, stripped);
        for output in [checked, compiled] {
            assert!(!output.status.success());
            let diagnostic = String::from_utf8_lossy(&output.stderr);
            assert!(diagnostic.contains("forbids writes"), "{diagnostic}");
        }
        let run = compile_and_run_named_match(dynamic, stripped);
        assert!(run.status.success(), "{run:?}");
        assert_eq!(run.stdout, b"false\n23\n");
    }
}

#[test]
fn shared_payload_objects_still_need_validation_after_an_external_write() {
    let source = r#"(type Reading :constructors ((Value :object data) Missing))
(func display :args (:number n) :returns :string :body (template "value " n))
(bind sample (obj :amount 23) original (Reading:Value sample))
(set! sample:amount "changed")
(try
  (console:log (match original
    ((Reading:Value data) (display data:amount))
    (Reading:Missing "empty")))
  (catch problem (console:log problem:message)))
(console:log (match original
  ((Reading:Value data) (if (= (typeof data:amount) "number") (display data:amount) "invalid amount"))
  (Reading:Missing "empty")))"#;
    for (stripped, expected) in [
        (
            false,
            "display: arg 'n' expected number, got string\ninvalid amount\n",
        ),
        (true, "value changed\ninvalid amount\n"),
    ] {
        let run = compile_and_run_named_match(source, stripped);
        assert!(run.status.success(), "{run:?}");
        assert_eq!(run.stdout, expected.as_bytes());
    }
}

#[test]
fn inline_exported_type_is_registered_for_matching_emission_and_dts() {
    let temp = TempDir::new().expect("create inline export fixture");
    let source = write_source(
        &temp,
        "exported.lykn",
        "(export (type Outcome :constructors (Accepted Rejected)))\n(match Accepted (Accepted (console:log \"accepted\")) (Rejected (console:log \"rejected\")))\n",
    );

    let check = execute(cli().current_dir(temp.path()).arg("check").arg(&source));
    let check_stderr = String::from_utf8_lossy(&check.stderr);
    assert!(
        check.status.success(),
        "check rejected complete exported type: {check_stderr}"
    );
    assert!(!check_stderr.contains("unused binding 'Outcome'"));

    let output = temp.path().join("exported.js");
    let compiled = execute(
        cli()
            .current_dir(temp.path())
            .arg("compile")
            .arg(&source)
            .arg("-o")
            .arg(&output),
    );
    let stderr = String::from_utf8_lossy(&compiled.stderr);
    assert!(
        compiled.status.success(),
        "compile rejected exported type: {stderr}"
    );
    let js = fs::read_to_string(&output).unwrap();
    let dts = fs::read_to_string(output.with_extension("d.ts")).unwrap();
    eprintln!("NATIVE_INLINE_EXPORT js={js:?} dts={dts:?}");
    assert!(
        js.contains("export const Accepted = lyknIntrinsicObjectFreeze0({ tag: \"Accepted\" });")
    );
    assert!(
        js.contains("export const Rejected = lyknIntrinsicObjectFreeze0({ tag: \"Rejected\" });")
    );
    assert!(dts.contains("export type Outcome ="));
    assert!(dts.contains("| { readonly tag: \"Accepted\" }"));
    assert!(dts.contains("| { readonly tag: \"Rejected\" }"));
    assert!(dts.contains("export const Accepted: Outcome;"));
    assert!(dts.contains("export const Rejected: Outcome;"));

    let deno = std::env::var_os("LYKN_TEST_DENO").unwrap_or_else(|| "deno".into());
    let runtime = execute(
        Command::new(deno)
            .args([
                "run",
                "--no-config",
                "--no-remote",
                "--cached-only",
                "--no-npm",
                "--deny-net",
                "--no-prompt",
            ])
            .arg(&output),
    );
    assert!(
        runtime.status.success(),
        "generated module failed: {}",
        String::from_utf8_lossy(&runtime.stderr)
    );
    assert_eq!(runtime.stdout, b"accepted\n");

    let incomplete = write_source(
        &temp,
        "incomplete.lykn",
        "(export (type Outcome :constructors (Accepted Rejected)))\n(match Accepted (Accepted 1))\n",
    );
    let failure = execute(cli().current_dir(temp.path()).arg("check").arg(&incomplete));
    let stderr = String::from_utf8_lossy(&failure.stderr);
    assert!(!failure.status.success());
    assert!(
        stderr.contains("non-exhaustive match"),
        "wrong exported match error: {stderr}"
    );
    assert!(stderr.contains("Rejected"), "missing absent case: {stderr}");

    let duplicate = write_source(
        &temp,
        "duplicate.lykn",
        "(type First :constructors (Shared))\n(export (type Second :constructors (Shared)))\n",
    );
    let failure = execute(cli().current_dir(temp.path()).arg("check").arg(&duplicate));
    let stderr = String::from_utf8_lossy(&failure.stderr);
    assert!(!failure.status.success());
    assert!(
        stderr.contains("duplicate constructor 'Shared'"),
        "legacy duplicate behavior changed: {stderr}"
    );

    let prelude_shadow = write_source(
        &temp,
        "prelude-shadow.lykn",
        "(type LocalSome :constructors (Some))\n(match Some (Some 1))\n",
    );
    let result = execute(
        cli()
            .current_dir(temp.path())
            .arg("check")
            .arg(&prelude_shadow),
    );
    assert!(
        result.status.success(),
        "existing prelude shadow behavior changed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn repeated_owner_key_is_rejected_at_later_declaration_before_emission() {
    let temp = TempDir::new().expect("create repeated owner fixture");
    let source = write_source(
        &temp,
        "duplicate-owner.lykn",
        "(type Packet :constructors (First))\n(type Packet :constructors (Second))\n",
    );

    for command_name in ["check", "compile"] {
        let output = execute(
            cli()
                .current_dir(temp.path())
                .arg(command_name)
                .arg(&source),
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success(),
            "{command_name} accepted duplicate owner"
        );
        assert!(output.stdout.is_empty(), "{command_name} emitted output");
        assert!(
            stderr.contains("duplicate normalized type owner key"),
            "{stderr}"
        );
        assert!(
            stderr.contains("2:7: error:"),
            "later name span missing: {stderr}"
        );
        assert!(
            stderr.contains("rename `Packet`"),
            "rename suggestion missing: {stderr}"
        );
    }
    assert!(!temp.path().join("duplicate-owner.js").exists());
}

#[test]
fn raw_kernel_and_macro_produced_export_controls_stay_on_the_same_path() {
    let temp = TempDir::new().expect("create source mode fixture");
    let raw = write_source(&temp, "raw.lyk", "(const rawValue 41)\n");
    let check = execute(cli().current_dir(temp.path()).arg("check").arg(&raw));
    assert!(
        check.status.success(),
        "raw .lyk check failed: {}",
        String::from_utf8_lossy(&check.stderr)
    );
    let compile = execute(cli().current_dir(temp.path()).arg("compile").arg(&raw));
    assert!(
        compile.status.success(),
        "raw .lyk compile failed: {}",
        String::from_utf8_lossy(&compile.stderr)
    );

    let expanded = write_source(
        &temp,
        "macro-export.lykn",
        "(macro declare-outcome () `(export (type MacroOutcome :constructors (Ready Failed))))\n(declare-outcome)\n(match Ready (Ready 1) (Failed 0))\n",
    );
    let check = execute(cli().current_dir(temp.path()).arg("check").arg(&expanded));
    assert!(
        check.status.success(),
        "expanded export type failed check: {}",
        String::from_utf8_lossy(&check.stderr)
    );
    let compile = execute(cli().current_dir(temp.path()).arg("compile").arg(&expanded));
    assert!(
        compile.status.success(),
        "expanded export type failed compile: {}",
        String::from_utf8_lossy(&compile.stderr)
    );
}

#[test]
fn workspace_dist_compiles_an_inline_exported_type_package() {
    let temp = TempDir::new().expect("create dist workspace");
    let package = temp.path().join("packages/types");
    fs::create_dir_all(&package).unwrap();
    fs::write(
        temp.path().join("project.json"),
        r#"{"workspace":["./packages/types"],"imports":{}}"#,
    )
    .unwrap();
    fs::write(
        package.join("deno.json"),
        r#"{"name":"@lykn/native-types","version":"0.0.1","exports":"./mod.lykn"}"#,
    )
    .unwrap();
    fs::write(
        package.join("mod.lykn"),
        "(export (type Response :constructors (Success Failure)))\n(match Success (Success 1) (Failure 0))\n",
    )
    .unwrap();

    let built = lykn_cli::dist::build_dist(temp.path()).expect("dist package builds");
    assert_eq!(built.len(), 1);
    let staged = temp.path().join("target/lykn/dist/native-types/mod.js");
    let js = fs::read_to_string(staged).unwrap();
    assert!(
        js.contains("export const Success = lyknIntrinsicObjectFreeze0({ tag: \"Success\" });")
    );
    assert!(
        js.contains("export const Failure = lyknIntrinsicObjectFreeze0({ tag: \"Failure\" });")
    );
    let dts =
        fs::read_to_string(temp.path().join("target/lykn/dist/native-types/mod.d.ts")).unwrap();
    let build_dts =
        fs::read_to_string(temp.path().join("target/lykn/build/native-types/mod.d.ts")).unwrap();
    assert_eq!(dts, build_dts);
    assert_eq!(
        dts,
        concat!(
            "export type Response =\n",
            "  | { readonly tag: \"Success\" }\n",
            "  | { readonly tag: \"Failure\" };\n",
            "export const Success: Response;\n",
            "export const Failure: Response;\n",
        )
    );
}

#[test]
fn nested_fresh_constructor_match_requires_the_full_owner_family() {
    let temp = TempDir::new().expect("create nested match fixture");
    let incomplete = write_source(
        &temp,
        "nested-partial.lykn",
        "(type Shape :constructors ((Filled :number amount) Empty))\n\
         (bind result (match (Filled 7) ((Filled amount) amount)))\n",
    );

    let checked = execute(cli().current_dir(temp.path()).arg("check").arg(&incomplete));
    let stderr = String::from_utf8_lossy(&checked.stderr);
    assert!(
        !checked.status.success(),
        "check accepted a nested partial match"
    );
    assert!(checked.stdout.is_empty(), "check emitted stdout");
    assert!(
        stderr.contains("non-exhaustive match: missing 'Empty'"),
        "{stderr}"
    );
    assert!(stderr.contains("suggestion: add a wildcard"), "{stderr}");
    assert!(!temp.path().join("nested-partial.js").exists());
    assert!(!temp.path().join("nested-partial.d.ts").exists());

    for stripped in [false, true] {
        let mut command = cli();
        command
            .current_dir(temp.path())
            .arg("compile")
            .arg(&incomplete);
        if stripped {
            command.arg("--strip-assertions");
        }
        let compiled = execute(&mut command);
        let stderr = String::from_utf8_lossy(&compiled.stderr);
        assert!(
            !compiled.status.success(),
            "compile accepted stripped={stripped}"
        );
        assert!(compiled.stdout.is_empty(), "compile emitted JS: {stderr}");
        assert!(
            stderr.contains("non-exhaustive match: missing 'Empty'"),
            "{stderr}"
        );
    }

    let complete = write_source(
        &temp,
        "nested-complete.lykn",
        "(type Shape :constructors ((Filled :number amount) Empty))\n\
         (bind result (match (Filled 7) ((Filled amount) amount) (Empty 0)))\n",
    );
    let checked = execute(cli().current_dir(temp.path()).arg("check").arg(&complete));
    assert!(
        checked.status.success(),
        "check rejected a complete nested match: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let compiled = execute(cli().current_dir(temp.path()).arg("compile").arg(&complete));
    assert!(
        compiled.status.success(),
        "compile rejected a complete nested match: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
}

#[test]
fn let_body_checked_bindings_preserve_execution_and_scope() {
    const OWNER: &str = "(type Marker :constructors ((Count :number value) Empty))";
    for (body, expected) in [
        (
            "(let (n 0) (bind (:function (:number) :Marker) make Marker:Count)
               (bind alias make) (bind m (alias 7)) (console:log m:tag m:value))",
            "Count 7\n",
        ),
        (
            "(bind factory (let (n 0) (bind (:function (:number) :Marker) make Marker:Count)
               (fn (:number x) (make x)))) (bind m (factory 9)) (console:log m:tag m:value)",
            "Count 9\n",
        ),
        (
            "(bind :Marker m (let (n 9) (bind (:function (:number) :Marker) make Marker:Count)
               (make n))) (console:log m:value)",
            "9\n",
        ),
        (
            "(bind x 41) (let (x (do (console:log 1) 5)
               y (do (console:log 2) x))
               (bind (:function (:number) :Marker) make Marker:Count)
               (bind m (make y)) (console:log x y m:value)) (console:log x)",
            "1\n2\n5 5 5\n41\n",
        ),
        (
            "(bind (:function (:string) :string) make (fn (:string text) text))
             (let (tmp 0) (bind (:function (:number) :Marker) make Marker:Count)
               (bind m (make 7)) (console:log m:value))
             (func show :args (:string text) :returns :string :body (make text))
             (console:log (show \"life\"))",
            "7\nlife\n",
        ),
        (
            "(bind :function make (let (n 9)
               (bind (:function (:number) :Marker) chosen Marker:Count) chosen))
             (bind m (make 3)) (console:log m:value)",
            "3\n",
        ),
        (
            "(let (Marker (obj :Count (fn (:number n) n)))
               (bind m (Marker:Count 8)) (console:log m))",
            "8\n",
        ),
        (
            "(bind (:function (:string) :string) make (fn (:string text) text))
             (let (make Marker:Count) (bind m (make 42)) (console:log m:value))
             (func (apply-one A B) :args (:A arg (:function (:A) :B) convert)
               :returns :B :body (convert arg))
             (func show :args (:string text) :returns :string :body (apply-one text make))
             (console:log (show \"life\"))",
            "42\nlife\n",
        ),
    ] {
        let source = format!("{OWNER}\n{body}");
        for stripped in [false, true] {
            let run = compile_and_run_statement_let(&source, stripped);
            assert!(run.status.success(), "{body}: {run:?}");
            assert_eq!(String::from_utf8_lossy(&run.stdout), expected, "{body}");
            assert!(run.stderr.is_empty(), "{body}: {run:?}");
        }
    }
}

#[test]
fn let_body_checked_bindings_reject_before_emission() {
    const OWNER: &str = "(type Marker :constructors ((Count :number value) Empty))";
    for body in [
        "(let (n 0) (bind (:function (:number) :Marker) make (fn (:number x) x)))",
        "(let (n 0) (bind (:function (:string) :Marker) make Marker:Count))",
        "(let (n 0) (let (k n) (bind (:function (:number) :Marker) make (fn (:number x) x))))",
        "(let (Marker (obj :Count (fn (:number n) n)))
           (bind (:function (:number) :Marker) make Marker:Count))",
        "(let ((:function (:number) :Marker) make (fn (:number x) x)) 0)",
        "(let (n 0) (bind :function raw Marker:Count)
           (bind (:function (:number) :Marker) make raw))",
        "(bind (:function (:number) :Marker) make
           (let (n 0) (bind (:function (:number) :number) chosen (fn (:number x) x)) chosen))",
        "(bind (:function (:number) :Marker) make Marker:Count)
         (let (n 0) (bind (:function (:string) :Marker) wrong make))",
        "(let (n 0) (bind (:function (:number) :Marker) make Marker:Count) (make \"bad\"))",
        "(bind (:function (:string) :string) make (fn (:string text) text))
         (let (n 0) (bind (:function (:number) :Marker) make Marker:Count))
         (bind (:function (:number) :Marker) other make)",
    ] {
        let temp = TempDir::new().unwrap();
        let source = write_source(&temp, "let.lykn", &format!("{OWNER}\n{body}"));
        let checked = execute(cli().current_dir(temp.path()).arg("check").arg(&source));
        assert!(!checked.status.success(), "check accepted {body}");
        for stripped in [false, true] {
            let output = temp.path().join("let.js");
            let mut compile = cli();
            compile.current_dir(temp.path()).arg("compile").arg(&source);
            if stripped {
                compile.arg("--strip-assertions");
            }
            let compiled = execute(compile.arg("-o").arg(&output));
            assert!(!compiled.status.success(), "compile accepted {body}");
            assert!(!output.exists(), "compile wrote output for {body}");
            assert!(compiled.stdout.is_empty());
            assert!(!compiled.stderr.is_empty());
        }
    }
}

#[test]
fn let_body_does_not_restore_mutated_nested_evidence() {
    let source = r#"
      (type (Container T) :constructors ((Hold :T value :any metadata)))
      (func (keep A) :args (:A value :any ignored) :returns :A :body value)
      (func erase :args (:any input) :returns :any
        :body (Reflect:set input:metadata "n" "changed"))
      (let (unused 0)
        (bind (:Container :number) saved (Container:Hold 0 (obj :n 1)))
        (bind (:Container :number) result (keep saved (erase saved)))
        (console:log result:value result:metadata:n))
    "#;
    for stripped in [false, true] {
        let (checked, compiled) = check_and_compile_named_match(source, stripped);
        assert!(!checked.status.success(), "check accepted stale evidence");
        assert!(
            !compiled.status.success(),
            "compile accepted stale evidence"
        );
        assert!(compiled.stdout.is_empty());
    }
}

#[test]
fn local_applied_constructors_require_the_lexical_payload_owner() {
    const TYPES: &str = "
      (type Parcel :constructors ((Box :number mass) Unsent))
      (type Decoy :constructors ((FakeBox :number mass) NotSent))
      (type (Pocket T) :constructors ((Packed :T item) Empty))";
    for nested in [false, true] {
        for (parameter, payload) in [
            ("Parcel", "(Parcel:Box 7)"),
            ("library", "(library:Box 7)"),
            ("library", "(Decoy:FakeBox 7)"),
        ] {
            let binding = format!("(bind (:Pocket :Parcel) wrapped (Pocket:Packed {payload}))");
            let body = if nested {
                format!("(let (k 0) {binding} (console:log wrapped:item:mass))")
            } else {
                format!("{binding} (console:log wrapped:item:mass)")
            };
            let source = format!(
                "{TYPES} (func build :args (:object {parameter}) :returns :any :body {body})
                 (build (obj :Box (fn (:number n) (obj :mass n))))"
            );
            for stripped in [false, true] {
                let (checked, compiled) = check_and_compile_named_match(&source, stripped);
                assert!(!checked.status.success(), "check accepted {source}");
                assert!(!compiled.status.success(), "compile accepted {source}");
                assert!(compiled.stdout.is_empty());
            }
        }
        let binding = "(bind (:Pocket :Parcel) wrapped (Pocket:Packed (Parcel:Box 7)))";
        let body = if nested {
            format!("(let (k 0) {binding} (console:log wrapped:item:mass))")
        } else {
            format!("{binding} (console:log wrapped:item:mass)")
        };
        let source = format!(
            "{TYPES} (func build :args (:object library) :returns :any :body {body})
             (build (obj))"
        );
        for stripped in [false, true] {
            let run = compile_and_run_statement_let(&source, stripped);
            assert!(run.status.success(), "{source}: {run:?}");
            assert_eq!(String::from_utf8_lossy(&run.stdout), "7\n");
        }
    }
    let source = format!(
        "{TYPES}
         (func build :args (:Parcel input :object Parcel) :returns :any
           :body (bind (:Pocket :Parcel) wrapped (Pocket:Packed input))
           (console:log wrapped:item:mass))
         (build (Parcel:Box 7) (obj))"
    );
    for stripped in [false, true] {
        let run = compile_and_run_statement_let(&source, stripped);
        assert!(run.status.success(), "{source}: {run:?}");
        assert_eq!(String::from_utf8_lossy(&run.stdout), "7\n");
    }
}

fn loop_compile_warnings(source: &str) -> Vec<String> {
    let (_, compiled) = check_and_compile_named_match(source, false);
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let mut warnings: Vec<_> = String::from_utf8_lossy(&compiled.stderr)
        .lines()
        .filter(|line| line.contains(": warning:"))
        .map(str::to_string)
        .collect();
    warnings.sort();
    warnings
}

#[test]
fn loop_reference_roles_compile_and_run() {
    let cases = [
        (
            "(bind rows #a(41))\n(bind extra 1)\n(bind stale 99)\n(func add :args (:number n :number delta) :returns :number :body (+ n delta))\n(for-of item rows (console:log (add item extra)))",
            vec!["3:1: warning: unused binding 'stale'"],
        ),
        (
            "(bind item 99)\n(func test-loop :args () :body\n  (for-of item #a(42) (console:log item)))\n(test-loop)",
            vec!["1:1: warning: unused binding 'item'"],
        ),
        (
            "(bind item 99)\n(for-of item #a(42) (console:log item))",
            vec!["1:1: warning: unused binding 'item'"],
        ),
        (
            "(bind mark 100)\n(bind amount 200)\n(bind records #a(41))\n(func execute :args (:number unused-argument) :body\n  (for-of n records\n    (bind mark 1)\n    (bind add (fn (:number amount) (+ amount mark)))\n    (console:log (add n))))\n(execute 0)",
            vec![
                "1:1: warning: unused binding 'mark'",
                "2:1: warning: unused binding 'amount'",
                "4:30: warning: unused binding 'unused-argument'",
            ],
        ),
        (
            "(bind rows #a(#a(5 37)))\n(bind x 99)\n(bind y 99)\n(for-of (array x y) rows\n  (console:log (+ x y)))",
            vec![
                "2:1: warning: unused binding 'x'",
                "3:1: warning: unused binding 'y'",
            ],
        ),
    ];
    for (source, expected) in cases {
        assert_eq!(loop_compile_warnings(source), expected, "{source}");
        let runtime = compile_and_run_named_match(source, false);
        assert!(
            runtime.status.success(),
            "{}",
            String::from_utf8_lossy(&runtime.stderr)
        );
        assert_eq!(runtime.stdout, b"42\n", "{source}");
    }
}

#[test]
fn loop_reference_roles_preserve_same_name_tdz() {
    let source = "(bind sample #a(20 22))\n(for-of sample sample\n  (console:log sample))";
    assert_eq!(
        loop_compile_warnings(source),
        ["1:1: warning: unused binding 'sample'"]
    );
    let runtime = compile_and_run_named_match(source, false);
    assert!(!runtime.status.success());
    assert!(String::from_utf8_lossy(&runtime.stderr).contains("before initialization"));
}

#[test]
fn loop_reference_roles_families_and_local_scopes() {
    let families = "(bind first-rows #a(40))\n(bind second-rows #a(41))\n(bind first-object (obj :third 42))\n(bind second-object (obj :fourth 43))\n(bind first-stream #a(44))\n(bind second-stream #a(45))\n(bind unused 46)\n(for-of n first-rows (console:log n))\n(kernel:for-of n second-rows (console:log n))\n(for-in label first-object (console:log label))\n(kernel:for-in label second-object (console:log label))\n(async (func finish :args () :returns :void :body\n  (for-await-of n first-stream (console:log n))\n  (kernel:for-await-of n second-stream (console:log n))))\n(await (finish))";
    assert_eq!(
        loop_compile_warnings(families),
        ["7:1: warning: unused binding 'unused'"]
    );
    let runtime = compile_and_run_named_match(families, false);
    assert!(
        runtime.status.success(),
        "{}",
        String::from_utf8_lossy(&runtime.stderr)
    );
    assert_eq!(runtime.stdout, b"40\n41\nthird\nfourth\n44\n45\n");

    let clauses = "(bind addend 1)\n(bind number 100)\n(bind choose 200)\n(for-of current #a(41)\n  (func choose\n    (:args (:number number)\n     :body (+ number addend))\n    (:args (:number number :number addend)\n     :body (+ number addend)))\n  (console:log (choose current)))";
    assert_eq!(
        loop_compile_warnings(clauses),
        [
            "2:1: warning: unused binding 'number'",
            "3:1: warning: unused binding 'choose'"
        ]
    );
    let runtime = compile_and_run_named_match(clauses, false);
    assert!(
        runtime.status.success(),
        "{}",
        String::from_utf8_lossy(&runtime.stderr)
    );
    assert_eq!(runtime.stdout, b"42\n");

    let object = "(bind key 99)\n(bind rows #a(42))\n(for-of item rows\n  (bind record (kernel:object (key item)))\n  (console:log record:key))";
    assert_eq!(
        loop_compile_warnings(object),
        ["1:1: warning: unused binding 'key'"]
    );
    let runtime = compile_and_run_named_match(object, false);
    assert!(
        runtime.status.success(),
        "{}",
        String::from_utf8_lossy(&runtime.stderr)
    );
    assert_eq!(runtime.stdout, b"42\n");
}

#[test]
fn loop_reference_roles_patterns_and_bound_heads() {
    let pattern = "(bind key :value)\n(bind fallback 42)\n(bind source-key 1)\n(bind value 99)\n(bind rows #a((obj :value undefined)))\n(for-of (object (alias (computed key) value fallback) (alias source-key other)) rows\n  (console:log value))";
    assert_eq!(
        loop_compile_warnings(pattern),
        [
            "3:1: warning: unused binding 'source-key'",
            "4:1: warning: unused binding 'value'"
        ]
    );
    let runtime = compile_and_run_named_match(pattern, false);
    assert!(
        runtime.status.success(),
        "{}",
        String::from_utf8_lossy(&runtime.stderr)
    );
    assert_eq!(runtime.stdout, b"42\n");

    let bound = "(bind for-of (fn (:number x) (+ x 1)))\n(console:log (for-of 41))";
    assert!(loop_compile_warnings(bound).is_empty());
    let runtime = compile_and_run_named_match(bound, false);
    assert!(
        runtime.status.success(),
        "{}",
        String::from_utf8_lossy(&runtime.stderr)
    );
    assert_eq!(runtime.stdout, b"42\n");

    let names = "(bind a-b 99)\n(bind _ignored 1)\n(bind exported 2)\n(exports exported)\n(for-of aB #a(42) (console:log aB))";
    assert_eq!(
        loop_compile_warnings(names),
        ["1:1: warning: unused binding 'a-b'"]
    );
    let runtime = compile_and_run_named_match(names, false);
    assert!(
        runtime.status.success(),
        "{}",
        String::from_utf8_lossy(&runtime.stderr)
    );
    assert_eq!(runtime.stdout, b"42\n");
}

#[test]
fn loop_reference_roles_enclosing_body_shadow() {
    let source = "(bind amount 99)\n(bind rows #a(41))\n(func show :args () :body\n  (bind amount 1)\n  (for-of item rows (console:log (+ item amount))))\n(show)";
    assert_eq!(
        loop_compile_warnings(source),
        ["1:1: warning: unused binding 'amount'"]
    );
    let runtime = compile_and_run_named_match(source, false);
    assert!(
        runtime.status.success(),
        "{}",
        String::from_utf8_lossy(&runtime.stderr)
    );
    assert_eq!(runtime.stdout, b"42\n");
}

#[test]
fn loop_reference_roles_sibling_function_scope() {
    let source = "(bind amount 99)\n(bind rows #a(41))\n(func show :args () :body\n  (bind add (fn (:number amount) (+ amount 1)))\n  (for-of item rows (console:log (add item))))\n(show)";
    assert_eq!(
        loop_compile_warnings(source),
        ["1:1: warning: unused binding 'amount'"]
    );
    let runtime = compile_and_run_named_match(source, false);
    assert!(
        runtime.status.success(),
        "{}",
        String::from_utf8_lossy(&runtime.stderr)
    );
    assert_eq!(runtime.stdout, b"42\n");
}

#[test]
fn loop_reference_roles_generator_body_shadow() {
    let source = "(bind amount 99)\n(bind rows #a(41))\n(genfunc show :args () :yields :number :body\n  (bind amount 1)\n  (for-of item rows (yield (+ item amount))))\n(for-of number (show) (console:log number))";
    assert_eq!(
        loop_compile_warnings(source),
        ["1:1: warning: unused binding 'amount'"]
    );
    let runtime = compile_and_run_named_match(source, false);
    assert!(
        runtime.status.success(),
        "{}",
        String::from_utf8_lossy(&runtime.stderr)
    );
    assert_eq!(runtime.stdout, b"42\n");
}

#[test]
fn loop_reference_roles_compound_call_head() {
    let source = "(bind amount 99)\n(for-of item #a(41) (console:log ((fn (:number amount) (+ amount 1)) item)))";
    assert_eq!(
        loop_compile_warnings(source),
        ["1:1: warning: unused binding 'amount'"]
    );
    let runtime = compile_and_run_named_match(source, false);
    assert!(
        runtime.status.success(),
        "{}",
        String::from_utf8_lossy(&runtime.stderr)
    );
    assert_eq!(runtime.stdout, b"42\n");
}
