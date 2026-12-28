use lykn_lang::{analysis, classifier, codegen, emitter, reader, resolver};
use std::process::Command;

const DECLARATIONS: &str = r#"
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))
(type RetryError :constructors ((Negative :number value) (Excessive :number value :number maximum)))
(type ConfigError :constructors ((Missing :string path) (InvalidRetries :RetryError reason)))
(type Other :constructors ((Invalid :RetryError reason)))
(type Flag :constructors (Empty))
(func (map-error A E F)
  :args ((:Result :A :E) result (:function (:E) :F) convert)
  :returns (:Result :A :F)
  :body (match result
    ((Result:Ok value) (Result:Ok value))
    ((Result:Err problem) (Result:Err (convert problem)))))
"#;

fn analyze(source: &str) -> Result<analysis::AnalyzedUnit, String> {
    let parsed = reader::read(source).map_err(|e| e.to_string())?;
    let forms = classifier::classify_with_options(
        &resolver::resolve(&parsed),
        classifier::ClassifierOptions {
            strict: true,
            kernel_only: false,
        },
    )
    .map_err(|e| format!("{e:?}"))?;
    analysis::analyze_strict_source(forms).map_err(|e| e.to_string())
}

#[test]
fn declared_callbacks_preserve_cause_and_value_on_both_branches() {
    for reference in ["ConfigError:InvalidRetries", "wrap"] {
        for input in [
            "(Result:Ok 0)",
            "(Result:Err (RetryError:Negative -1))",
            "(Result:Err (RetryError:Excessive 12 10))",
        ] {
            let source = format!(
                r#"{DECLARATIONS}
              (bind (:function (:RetryError) :ConfigError) wrap ConfigError:InvalidRetries)
              (bind alias wrap)
              (bind (:Result :number :RetryError) input {input})
              (bind (:Result :number :ConfigError) output (map-error input {reference}))
              (console:log (JSON:stringify output))"#
            );
            let unit = analyze(&source).expect("checked callback");
            for stripped in [false, true] {
                let js = codegen::emit_module_js(&emitter::emit(&unit, stripped).unwrap()).unwrap();
                let run = Command::new("deno")
                    .args(["eval", "--no-config", &js])
                    .output()
                    .unwrap();
                assert!(run.status.success(), "{run:?}");
                let expected = if input.contains("Ok") {
                    r#"{"tag":"Ok","value":0}"#
                } else if input.contains("Negative") {
                    r#"{"tag":"Err","error":{"tag":"InvalidRetries","reason":{"tag":"Negative","value":-1}}}"#
                } else {
                    r#"{"tag":"Err","error":{"tag":"InvalidRetries","reason":{"tag":"Excessive","value":12,"maximum":10}}}"#
                };
                assert_eq!(String::from_utf8_lossy(&run.stdout).trim(), expected);
            }
        }
    }
}

#[test]
fn rejects_conflicting_constructor_signatures_at_the_reference() {
    for body in [
        "(bind (:function (:string) :ConfigError) x ConfigError:InvalidRetries)",
        "(bind (:function (:RetryError) :Other) x ConfigError:InvalidRetries)",
        "(bind (:function (:number) :RetryError) x RetryError:Excessive)",
        "(bind (:function () :Flag) x Flag:Empty)",
        "(bind (:function (:RetryError) :ConfigError) x (obj :tag \"InvalidRetries\"))",
        "(bind (:function (:RetryError) :ConfigError) x ConfigError:Missing)",
        "(bind :function ref ConfigError:InvalidRetries)
         (bind (:function (:RetryError) :ConfigError) x ref)",
        "(bind :any ref ConfigError:InvalidRetries)
         (bind (:function (:string) :ConfigError) x ref)",
        "(bind (:Result :number :RetryError) x (Result:Ok 0))
         (bind (:Result :number :ConfigError) y (map-error x ConfigError:Missing))",
    ] {
        let source = format!("{DECLARATIONS}\n{body}");
        assert!(analyze(&source).is_err(), "{body}");
    }
}

#[test]
fn explicit_generic_constructor_instance_is_fixed_at_the_reference() {
    let source = r#"
      (type (Pocket T) :constructors ((Packed :T value) Empty))
      (bind (:function (:number) (:Pocket :number)) make Pocket:Packed)
      (bind alias make)
      (bind (:Pocket :number) result (alias 7))
      (console:log result:value)
    "#;
    let unit = analyze(source).expect("explicit application");
    let js = codegen::emit_module_js(&emitter::emit(&unit, true).unwrap()).unwrap();
    let run = Command::new("deno")
        .args(["eval", "--no-config", &js])
        .output()
        .unwrap();
    assert!(run.status.success(), "{run:?}");
    assert_eq!(String::from_utf8_lossy(&run.stdout).trim(), "7");
    assert!(
        analyze(&source.replace("(:Pocket :number)) make", "(:Pocket :string)) make")).is_err()
    );
    assert!(
        analyze(
            "(type (Pocket T) :constructors ((Packed :T value))) (bind make Pocket:Packed) (make 7)"
        )
        .is_err()
    );
}
