use std::process::Command;

use lykn_lang::{analysis, classifier, codegen, emitter, reader, resolver};

fn compile(source: &str, strip_assertions: bool) -> String {
    let forms = reader::read(source).expect("fixture reads");
    let resolved = resolver::resolve(&forms);
    let classified = classifier::classify(&resolved).expect("fixture classifies");
    let unit = analysis::analyze(classified).expect("fixture analyzes");
    let kernel = emitter::emit(&unit, strip_assertions).expect("fixture emits");
    codegen::emit_module_js(&kernel).expect("fixture generates JavaScript")
}

fn run(js: &str) -> std::process::Output {
    Command::new("deno")
        .args(["eval", "--config", "project.json", "--ext=js", js])
        .current_dir(env!("CARGO_MANIFEST_DIR").to_owned() + "/../..")
        .output()
        .expect("Deno is required for callback runtime evidence")
}

#[test]
fn object_returning_callback_expressions_keep_their_values_checked_and_stripped() {
    let source = r#"
        (bind empty (fn () (obj)))
        (bind one (fn () (obj :value 7)))
        (bind two (fn () (obj :left 7 :right 9)))
        (bind typed (fn (:number value) (obj :value value)))
        (bind member (fn () (get (obj :value 7) "value")))
        (bind make-nested
          (fn (:any value)
            (fn () (obj :picked (obj :value value)))))
        (bind nested (make-nested 8))
        (bind async-value
          (await ((async (fn () (obj :value 11))))))
        (bind make-async-nested
          (async (fn (:any value) (fn () (obj :value value)))))
        (bind async-nested (await (make-async-nested 12)))
        (console:log
          (JSON:stringify
            (obj
              :empty (empty)
              :one (one)
              :two (two)
              :typed (typed 13)
              :member (member)
              :nested (nested)
              :async async-value
              :async-nested (async-nested))))
    "#;
    for strip_assertions in [false, true] {
        let js = compile(source, strip_assertions);
        let output = run(&js);
        assert!(
            output.status.success(),
            "strip_assertions={strip_assertions}\nJS:\n{js}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8(output.stdout)
                .expect("Deno stdout is UTF-8")
                .trim(),
            r#"{"empty":{},"one":{"value":7},"two":{"left":7,"right":9},"typed":{"value":13},"member":7,"nested":{"picked":{"value":8}},"async":{"value":11},"asyncNested":{"value":12}}"#
        );
        assert!(output.stderr.is_empty());
    }
}
