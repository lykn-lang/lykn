use std::fs;
use std::process::{Command, Output};

use tempfile::TempDir;

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_lykn"))
}

fn execute(command: &mut Command) -> Output {
    command.output().expect("start native CLI process")
}

fn compile_and_run(source: &str, stripped: bool) -> Output {
    let temp = TempDir::new().expect("create mutation fixture");
    let input = temp.path().join("mutation.lykn");
    let output = temp.path().join("mutation.js");
    fs::write(&input, source).expect("write mutation fixture");

    let mut compile = cli();
    compile.current_dir(temp.path()).arg("compile").arg(&input);
    if stripped {
        compile.arg("--strip-assertions");
    }
    compile.arg("-o").arg(&output);
    let compiled = execute(&mut compile);
    assert!(
        compiled.status.success(),
        "native compilation failed: {}",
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

#[test]
fn single_mutation_value_operands_keep_order_effects_and_modes() {
    let cases = [
        (
            "reset",
            r#"(bind trace (array) holder (cell 0))
(reset! holder (do (trace:push "reset-rhs") (if true 7 9)))
(console:log (express holder))
(console:log (trace:join ","))"#,
            "7\nreset-rhs\n",
        ),
        (
            "set",
            r#"(bind trace (array) holder (obj :value 0))
(set! holder:value (let (value (do (trace:push "set-rhs") 7)) (if true value 9)))
(console:log holder:value)
(console:log (trace:join ","))"#,
            "7\nset-rhs\n",
        ),
        (
            "set-symbol",
            r#"(bind trace (array) holder (obj) key (Symbol "slot"))
(set-symbol!
  (do (trace:push "object") holder)
  (do (trace:push "key") key)
  (do (trace:push "value") (if true 7 9)))
(console:log (get holder key))
(console:log (trace:join ","))"#,
            "7\nobject,key,value\n",
        ),
        (
            "set-symbol-conditional-object",
            r#"(bind holder (obj) key (Symbol "slot"))
(set-symbol! (if true holder (obj)) key 7)
(console:log (get holder key))"#,
            "7\n",
        ),
        (
            "swap",
            r#"(bind trace (array) holder (cell 1))
(swap! holder
  (if true
    (fn (:number current :number amount) (+ current amount))
    (fn (:number current :number amount) (- current amount)))
  (do (trace:push "extra") (let (amount 7) amount)))
(console:log (express holder))
(console:log (trace:join ","))"#,
            "8\nextra\n",
        ),
    ];

    for (name, source, expected) in cases {
        for stripped in [false, true] {
            let output = compile_and_run(source, stripped);
            assert!(
                output.status.success(),
                "{name} (stripped={stripped}): {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(String::from_utf8_lossy(&output.stdout), expected, "{name}");
        }
    }
}

#[test]
fn mutation_value_exceptions_propagate_without_reordering_later_forms() {
    let source = r#"(bind trace (array) holder (cell 0))
(func fail :args () :returns :number :body (throw (new Error "rhs failed")))
(try
  (reset! holder (if true (fail) 7))
  (catch problem (trace:push problem:message)))
(console:log (express holder))
(console:log (trace:join ","))"#;

    for stripped in [false, true] {
        let output = compile_and_run(source, stripped);
        assert!(
            output.status.success(),
            "stripped={stripped}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout), "0\nrhs failed\n");
    }
}
