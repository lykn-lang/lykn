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

fn semantic_errors() -> [(&'static str, &'static str); 2] {
    [
        (
            "typed literal mismatch",
            "(bind :number amount \"wrong\")\n",
        ),
        (
            "incomplete top-level match",
            "(type Outcome Accepted Rejected)\n(match Accepted (Accepted 1))\n",
        ),
    ]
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
            "(type Choice (Alpha :number value) (Beta :number value))\n\
             (bind first (Choice:Alpha 17))\n\
             (let (picked (Choice:Beta 29))\n\
               (console:log (match picked\n\
                 ((Choice:Alpha alpha) (template \"alpha:\" alpha))\n\
                 ((Choice:Beta beta) (template \"beta:\" beta)))))",
            b"beta:29\n".as_slice(),
        ),
        (
            "namespace used only inside its scope",
            "(type Choice (Alpha :number value) (Beta :number value))\n\
             (let (picked (Choice:Beta 29))\n\
               (console:log (match picked\n\
                 ((Choice:Alpha alpha) (template \"alpha:\" alpha))\n\
                 ((Choice:Beta beta) (template \"beta:\" beta)))))",
            b"beta:29\n".as_slice(),
        ),
        (
            "literal result arms",
            "(type Choice (Alpha :number value) (Beta :number value))\n\
             (bind first (Choice:Alpha 17))\n\
             (let (picked (Choice:Beta 29))\n\
               (console:log (match picked\n\
                 ((Choice:Alpha a) \"alpha\")\n\
                 ((Choice:Beta b) \"beta\"))))",
            b"beta\n".as_slice(),
        ),
        (
            "wildcard arm",
            "(type Choice (Alpha :number value) (Beta :number value))\n\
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
            "(type Choice (Alpha :number value) (Beta :number value))\n\
             (func partial :args () :returns :any :body\n\
               (do (bind selected (Choice:Alpha 17))\n\
                   (match selected ((Choice:Alpha value) value))))",
        ),
        (
            "beta selected",
            "(type Choice (Alpha :number value) (Beta :number value))\n\
             (func partial :args () :returns :any :body\n\
               (do (bind selected (Choice:Beta 29))\n\
                   (match selected ((Choice:Alpha value) value))))",
        ),
        (
            "transitive aliases",
            "(type Choice (Alpha :number value) (Beta :number value))\n\
             (func partial :args () :returns :any :body\n\
               (do (bind selected (Choice:Beta 29))\n\
                   (bind first selected second first)\n\
                   (match second ((Choice:Alpha value) value))))",
        ),
        (
            "scoped let aliases",
            "(type Choice (Alpha :number value) (Beta :number value))\n\
             (func partial :args () :returns :any :body\n\
               (let (selected (Choice:Beta 29) first selected second first)\n\
                 (match second ((Choice:Alpha value) value))))",
        ),
        (
            "call argument position",
            "(type Choice (Alpha :number value) (Beta :number value))\n\
             (func partial :args () :returns :any :body\n\
               (do (bind selected (Choice:Beta 29))\n\
                   (console:log (match selected ((Choice:Alpha value) value)))))",
        ),
        (
            "initializer position",
            "(type Choice (Alpha :number value) (Beta :number value))\n\
             (func partial :args () :returns :any :body\n\
               (do (bind selected (Choice:Beta 29))\n\
                   (bind result (match selected ((Choice:Alpha value) value)))\n\
                   result))",
        ),
        (
            "explicit return position",
            "(type Choice (Alpha :number value) (Beta :number value))\n\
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
            "(type Choice (Alpha :number value) (Beta :number value))\n\
             (bind value (Choice:Alpha 17) alias value)\n\
             (func ignored :args (:any value) :body 0)\n\
             (console:log (match alias ((Choice:Alpha n) n)))",
        ),
        (
            "stored object expires its aliases",
            false,
            "(type Choice (Alpha :number value) (Beta :number value))\n\
             (bind value (Choice:Alpha 17) alias value)\n\
             (bind box (obj :selected value))\n\
             (console:log (match alias ((Choice:Alpha n) n)))",
        ),
        (
            "existing deferred capture expires its origin",
            false,
            "(type Choice (Alpha :number value) (Beta :number value))\n\
             (bind value (Choice:Alpha 17) alias value)\n\
             (func hold :args () :body value)\n\
             (console:log (match alias ((Choice:Alpha n) n)))",
        ),
        (
            "forward deferred capture expires its origin",
            false,
            "(type Choice (Alpha :number value) (Beta :number value))\n\
             (func hold :args () :body value)\n\
             (bind value (Choice:Alpha 17) alias value)\n\
             (console:log (match alias ((Choice:Alpha n) n)))",
        ),
        (
            "qualified member read in stored closure captures origin",
            false,
            "(type Choice (Alpha :number value) (Beta :number value))\n\
             (bind value (Choice:Alpha 17) alias value)\n\
             (bind callback (fn () value:value))\n\
             (console:log (match alias ((Choice:Alpha n) n)))",
        ),
        (
            "qualified member call in stored closure captures origin",
            false,
            "(type Choice (Alpha :number value) (Beta :number value))\n\
             (bind value (Choice:Alpha 17) alias value)\n\
             (bind callback (fn () (value:to-string)))\n\
             (console:log (match alias ((Choice:Alpha n) n)))",
        ),
        (
            "nested forward local does not shadow outer alias",
            true,
            "(type Choice (Alpha :number value) (Beta :number value))\n\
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
            "(type Choice (Alpha :number value) (Beta :number value))\n\
             (func selected :args () :body\n\
               (bind value (Choice:Alpha 17) alias value)\n\
               (func hold :args () :body value)\n\
               (console:log (match alias ((Choice:Alpha n) n))))\n\
             (selected)",
        ),
        (
            "direct first argument escapes after later arguments evaluate",
            true,
            "(type Choice (Alpha :number value) (Beta :number value))\n\
             (func sink :args (:any ignored :any selected) :body selected)\n\
             (bind value (Choice:Alpha 17))\n\
             (console:log (sink value (match value ((Choice:Alpha n) n))))",
        ),
        (
            "completed nested escape invalidates the following argument",
            false,
            "(type Choice (Alpha :number value) (Beta :number value))\n\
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
            "(type Reading (Value :number amount) Missing)\n\
             (console:log (match Reading:Missing\n\
               ((Reading:Value n) (+ n 1))\n\
               (Reading:Missing \"empty\")))",
            b"empty\n".as_slice(),
        ),
        (
            "namespace alias and S02 value alias",
            "(type Reading (Value :number amount) Missing)\n\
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
            "(type Reading (Fault :string reason) Missing)\n\
             (func inspect :args () :body\n\
               (console:log (match Reading:Missing (Reading:Missing \"empty\"))))",
        ),
        (
            "immutable alias chain",
            "(type Reading (Fault :string reason) Missing)\n\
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

    let foreign = "(type Left (Node :number value) Missing)\n\
                   (type Right (Node :number value) Missing)\n\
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

    let fielded_function = "(type Reading (Value :number amount) Missing)\n\
                            (bind constructor Reading:Value)\n\
                            (console:log (match constructor (Reading:Missing \"empty\")))";
    let (checked, compiled) = check_and_compile_named_match(fielded_function, false);
    assert!(
        checked.status.success(),
        "fielded constructor function was incorrectly proved: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
    assert!(compiled.status.success());

    let zero_argument_call = "(type Reading (Value :number amount) Missing)\n\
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

    let shared = "(type Reading (Value :number amount) Missing)\n\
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

    let reescaped_old_alias = "(type Reading (Value :number amount) Missing)\n\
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

    let direct_argument_then_match = "(type Reading (Value :number amount) Missing)\n\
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

    let nested_escape_before_match = "(type Reading (Value :number amount) Missing)\n\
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
fn inline_exported_type_is_registered_for_matching_emission_and_dts() {
    let temp = TempDir::new().expect("create inline export fixture");
    let source = write_source(
        &temp,
        "exported.lykn",
        "(export (type Outcome Accepted Rejected))\n(match Accepted (Accepted (console:log \"accepted\")) (Rejected (console:log \"rejected\")))\n",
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
    assert!(js.contains("export const Accepted = { tag: \"Accepted\" };"));
    assert!(js.contains("export const Rejected = { tag: \"Rejected\" };"));
    assert!(dts.contains("export type Outcome ="));
    assert!(dts.contains("| { tag: \"Accepted\" }"));
    assert!(dts.contains("| { tag: \"Rejected\" }"));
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
        "(export (type Outcome Accepted Rejected))\n(match Accepted (Accepted 1))\n",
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
        "(type First Shared)\n(export (type Second Shared))\n",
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
        "(type LocalSome Some)\n(match Some (Some 1))\n",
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
        "(type Packet First)\n(type Packet Second)\n",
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
        "(macro declare-outcome () `(export (type MacroOutcome Ready Failed)))\n(declare-outcome)\n(match Ready (Ready 1) (Failed 0))\n",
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
        "(export (type Response Success Failure))\n(match Success (Success 1) (Failure 0))\n",
    )
    .unwrap();

    let built = lykn_cli::dist::build_dist(temp.path()).expect("dist package builds");
    assert_eq!(built.len(), 1);
    let staged = temp.path().join("target/lykn/dist/native-types/mod.js");
    let js = fs::read_to_string(staged).unwrap();
    assert!(js.contains("export const Success = { tag: \"Success\" };"));
    assert!(js.contains("export const Failure = { tag: \"Failure\" };"));
    let dts =
        fs::read_to_string(temp.path().join("target/lykn/dist/native-types/mod.d.ts")).unwrap();
    let build_dts =
        fs::read_to_string(temp.path().join("target/lykn/build/native-types/mod.d.ts")).unwrap();
    assert_eq!(dts, build_dts);
    assert_eq!(
        dts,
        concat!(
            "export type Response =\n",
            "  | { tag: \"Success\" }\n",
            "  | { tag: \"Failure\" };\n",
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
        "(type Shape (Filled :number amount) Empty)\n\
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
        "(type Shape (Filled :number amount) Empty)\n\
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
