use lykn_lang::{analysis, classifier, codegen, emitter, reader, resolver};

const OWNER: &str = r#"
(type (Decision E A) :constructors ((Yes :A value) (No :E reason))
  :implements ((>>= join-decision)))
(func (join-decision E A B)
  :args ((:Decision :E :A) decision (:function (:A) (:Decision :E :B)) next)
  :returns (:Decision :E :B)
  :body (match decision
    ((Decision:Yes value) (next value))
    ((Decision:No reason) (Decision:No reason))))
"#;

fn analyze(source: &str) -> Result<analysis::AnalyzedUnit, String> {
    let parsed = reader::read(source).map_err(|e| e.to_string())?;
    let resolved = resolver::resolve(&parsed);
    let forms = classifier::classify_with_options(
        &resolved,
        classifier::ClassifierOptions {
            strict: true,
            kernel_only: false,
        },
    )
    .map_err(|e| format!("{e:?}"))?;
    analysis::analyze_strict_source(forms).map_err(|e| e.to_string())
}

fn javascript(source: &str, stripped: bool) -> String {
    let unit = analyze(source).expect("source checks");
    let kernel = emitter::emit(&unit, stripped).expect("source emits");
    codegen::emit_module_js(&kernel).expect("JavaScript generates")
}

#[test]
fn forward_mapping_and_hygienic_alias() {
    let source = format!(
        r#"
(import "@lykn/fp" ((alias >>= flat-map) (alias >=> pipe)))
{OWNER}
(bind (:function (:number) (:Decision :string :boolean)) step
  (fn (:number n) (if (= n 0) (Decision:No "early") (Decision:Yes true))))
(bind (:function (:number) (:Decision :string :number)) start
  (fn (:number n) (Decision:Yes n)))
(bind kept flat-map)
(let (join-decision (fn (:number n) (+ n 1)))
  (bind (:Decision :string :boolean) result (kept (start 1) step))
  (console:log (match result ((Decision:Yes x) x) ((Decision:No e) e))))
(bind (:function (:number) (:Decision :string :boolean)) saved (pipe start step))
(console:log (saved 0) (saved 2))
"#
    );
    for stripped in [false, true] {
        let js = javascript(&source, stripped);
        assert!(!js.contains("@lykn/fp"));
        assert!(js.contains("fp_implementation"));
    }
}

#[test]
fn rejects_unproved_and_nonuniform_mappings() {
    for source in [
        "(type (Box A) :constructors ((Wrap :A x)) :implements ((>>= absent)))",
        "(type (Box A) :constructors ((Wrap :A x)) :implements ((>>= f) (>>= f)))",
        "(type (Box A) :constructors ((Wrap :A x)) :implements ((other f)))",
        "(type (Box A) :constructors ((Wrap :A x)) :implements #a((>>= f)))",
        "(type (Box A) :constructors ((Wrap :A x)) :implements (#a(>>= f)))",
        "(type (Box E A) :constructors ((Wrap :A x)) :implements ((>>= f)))
         (func (f E A B F) :args ((:Box :E :A) x (:function (:A) (:Box :F :B)) next)
           :returns (:Box :F :B) :body (throw \"no\"))",
    ] {
        assert!(analyze(source).is_err(), "{source}");
    }
}

#[test]
fn selected_calls_refuse_in_check_and_preserve_unbound_shifts() {
    let bad = format!(r#"(import "@lykn/fp" (>>=)) {OWNER} (>>= 4 2)"#);
    assert!(analyze(&bad).is_err());
    let js = javascript("(console:log (>>> 8 1))", false);
    assert!(js.contains(">>>"));
    assert!(!js.contains("@lykn/fp"));
    let bad = format!(
        r#"(import "@lykn/fp" (>>= >=>)) {OWNER}
      (bind (:function (:number) (:Decision :number :boolean)) first
        (fn (:number n) (Decision:Yes true)))
      (bind (:function (:boolean) (:Decision :string :number)) second
        (fn (:boolean b) (Decision:Yes 1)))
      (bind saved (>=> first second))"#
    );
    assert!(analyze(&bad).is_err());
}

#[test]
fn rejects_reserved_import_forms_and_bare_values() {
    for source in [
        r#"(import "@lykn/fp")"#,
        r#"(import "@lykn/fp" Default (>>=))"#,
        r#"(import "@lykn/fp" (unknown))"#,
        r#"(import "@lykn/fp" ((alias >>> go-fast) (alias >>> goFast)))"#,
        r#"(import "@lykn/fp" (>>>)) (console:log >>>)"#,
    ] {
        assert!(analyze(source).is_err(), "{source}");
    }
}

#[test]
fn intrinsic_imports_are_erased_from_dependency_discovery() {
    let source = r#"(import "@lykn/fp" (>>>)) (import "./ordinary.js" (ordinary))"#;
    assert_eq!(
        lykn_lang::analysis::source_imports(source).unwrap(),
        ["./ordinary.js"]
    );
    assert!(lykn_lang::analysis::source_imports(r#"(import "@lykn/fp" Default)"#).is_err());
}

#[test]
fn dynamic_stages_and_duplicate_targets_are_unproved() {
    assert!(
        analyze(
            r#"
      (import "@lykn/fp" (>>>))
      (bind saved (>>> (fn (:any x) 1) (fn (:number n) n)))
    "#
        )
        .is_err()
    );
    let duplicate = format!(
        r#"{OWNER}
      (func (join-decision E A B)
        :args ((:Decision :E :A) x (:function (:A) (:Decision :E :B)) next)
        :returns (:Decision :E :B) :body (throw "bad"))
    "#
    );
    assert!(analyze(&duplicate).is_err());
}

#[test]
fn forward_composition_captures_stage_expressions_once() {
    let js = javascript(
        r#"
(import "@lykn/fp" (>>>))
(bind saved (>>> (do (console:log "first") (fn (:number n) (+ n 1)))
                 (do (console:log "second") (fn (:number n) (* n 2)))))
(console:log (saved 2) (saved 4))
"#,
        false,
    );
    let output = std::process::Command::new("deno")
        .args(["eval", "--no-config", "--ext=js", &js])
        .output()
        .expect("Deno available");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "first\nsecond\n6 10"
    );
}
