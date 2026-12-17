use lykn_lang::{analysis, classifier, emitter, reader};
use serde_json::Value;

fn emitted(source: &str) -> Value {
    let syntax = reader::read(source).expect("source parses");
    let forms = classifier::classify(&syntax).expect("source classifies");
    let unit = analysis::analyze(forms).expect("source analyzes");
    serde_json::from_str(&emitter::emit_json(&unit, false).expect("source emits"))
        .expect("emitted kernel is JSON")
}

#[test]
fn native_multi_set_matches_repeated_set_operations() {
    let grouped = emitted(
        "(bind box (obj :x 0 :y 0))\n(multi-set! ((box:x 1) (box:x (+ box:x 2)) (box:y box:x)))",
    );
    let repeated = emitted(
        "(bind box (obj :x 0 :y 0))\n(set! box:x 1)\n(set! box:x (+ box:x 2))\n(set! box:y box:x)",
    );
    assert_eq!(grouped, repeated);
}

#[test]
fn native_multi_swap_matches_repeated_swap_including_complex_target() {
    let grouped =
        emitted("(bind c (cell 1))\n(multi-swap! ((c add 2) ((get-cell) combine (next-arg))))");
    let repeated =
        emitted("(bind c (cell 1))\n(swap! c add 2)\n(swap! (get-cell) combine (next-arg))");
    assert_eq!(grouped, repeated);
}

#[test]
fn native_grouped_forms_are_rejected_in_consumed_positions() {
    let syntax = reader::read("(bind box (obj :x 0))\n(bind result (multi-set! ((box:x 1))))")
        .expect("source parses");
    let diagnostics = classifier::validate_no_else_if_expressions(&syntax);
    assert!(
        diagnostics
            .iter()
            .any(|error| error.message.contains("statement form"))
    );
}
