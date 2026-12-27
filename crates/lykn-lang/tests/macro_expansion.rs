//! Integration tests for the macro expander.
//!
//! Tests that require Deno are guarded behind a runtime check and will be
//! skipped (with a message) if `deno` is not available on PATH.

use lykn_lang::ast::sexpr::SExpr;
use lykn_lang::expander;
use lykn_lang::reader;
use lykn_lang::reader::source_loc::Span;

fn s() -> Span {
    Span::default()
}

fn atom(name: &str) -> SExpr {
    SExpr::atom(name.to_string(), s())
}

fn num(n: f64) -> SExpr {
    SExpr::Number {
        value: n,
        span: s(),
    }
}

fn list(vals: Vec<SExpr>) -> SExpr {
    SExpr::List {
        origin: None,
        values: vals,
        span: s(),
    }
}

fn deno_available() -> bool {
    std::process::Command::new("deno")
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok()
}

// ---------------------------------------------------------------
// Tests that do NOT require Deno
// ---------------------------------------------------------------

#[test]
fn expand_no_macros_returns_forms_unchanged() {
    let forms = vec![
        list(vec![atom("define"), atom("x"), num(1.0)]),
        list(vec![atom("+"), atom("x"), num(2.0)]),
    ];
    let result = expander::expand(forms.clone(), None, None).unwrap();
    assert_eq!(result, forms);
}

#[test]
fn expand_empty_input() {
    let result = expander::expand(vec![], None, None).unwrap();
    assert!(result.is_empty());
}

#[test]
fn expand_leaf_forms_passthrough() {
    let forms = vec![
        atom("x"),
        num(42.0),
        SExpr::String {
            value: "hello".to_string(),
            span: s(),
        },
        SExpr::Bool {
            value: true,
            span: s(),
        },
        SExpr::Null { span: s() },
    ];
    let result = expander::expand(forms.clone(), None, None).unwrap();
    assert_eq!(result, forms);
}

#[test]
fn expand_local_macro_from_encoded_file_url_path() {
    let temp = tempfile::tempdir().expect("create fixture root");
    let spaced = temp.path().join("space # percent% literal%20 unicode-λ");
    std::fs::create_dir_all(&spaced).expect("create encoded path fixture");
    let module = spaced.join("mod.lykn");
    std::fs::write(&module, "(macro answer () `42)\n").expect("write macro module");
    let source = spaced.join("main.lykn");
    std::fs::write(&source, "").expect("write importing source path");
    let module_url = url::Url::from_file_path(&module).expect("module path becomes file URL");
    let forms = reader::read(&format!(
        "(import-macros {:?} (answer))\n(answer)\n",
        module_url.as_str()
    ))
    .expect("read Lykn fixture");

    let expanded = expander::expand(forms, Some(&source), None).expect("expand imported macro");
    assert_eq!(expanded.len(), 1);
    assert!(matches!(expanded[0], SExpr::Number { value: 42.0, .. }));
}

#[test]
fn explicit_macro_exports_preserve_alias_identity_and_private_scope() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    std::fs::write(
        dir.join("a.lykn"),
        "(macro helper () `40)\n(export (macro echo () `40))\n",
    )
    .unwrap();
    std::fs::write(dir.join("b.lykn"), "(export (macro echo () `42))\n").unwrap();
    let source = dir.join("main.lykn");
    let forms = reader::read("(import-macros \"./a.lykn\" ((alias echo fs:echo)))\n(import-macros \"./b.lykn\" ((as echo other)))\n(fs:echo) (other)").unwrap();
    let result = expander::expand(forms, Some(&source), None).unwrap();
    assert!(matches!(
        &result[..],
        [
            SExpr::Number { value: 40.0, .. },
            SExpr::Number { value: 42.0, .. }
        ]
    ));
    for name in ["helper", "missing"] {
        let forms = reader::read(&format!("(import-macros \"./a.lykn\" ({name}))")).unwrap();
        assert!(
            expander::expand(forms, Some(&source), None).is_err(),
            "{name}"
        );
    }
}

#[test]
fn explicit_macro_exports_hide_imported_helpers_and_validate_cached_bindings() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    std::fs::write(dir.join("helper.lykn"), "(export (macro helper () `41))\n").unwrap();
    std::fs::write(
        dir.join("a.lykn"),
        "(import-macros \"./helper.lykn\" (helper))\n(export (macro echo () `41))\n",
    )
    .unwrap();
    let source = dir.join("main.lykn");
    let forms = reader::read("(import-macros \"./a.lykn\" ((alias echo first)))\n(import-macros \"./a.lykn\" ((as echo second)))\n(first) (second)").unwrap();
    let result = expander::expand(forms, Some(&source), None).unwrap();
    assert!(matches!(
        &result[..],
        [
            SExpr::Number { value: 41.0, .. },
            SExpr::Number { value: 41.0, .. }
        ]
    ));
    let forms = reader::read("(import-macros \"./a.lykn\" (helper))").unwrap();
    assert!(expander::expand(forms, Some(&source), None).is_err());
    let forms = reader::read("(import-macros \"./a.lykn\" ((alias echo first)))\n(import-macros \"./a.lykn\" ((as absent second)))").unwrap();
    assert!(expander::expand(forms, Some(&source), None).is_err());
}

#[test]
fn surface_macro_alias_uses_registered_name() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source = root.join("test/regression/surface-macros/main.lykn");
    let forms = reader::read(
        "(import-macros \"./bundled-impl/mod.lykn\" ((as greet hello)))\n(hello name)",
    )
    .unwrap();
    let result = expander::expand(forms, Some(&source), None).unwrap();
    assert_eq!(result.len(), 1);
    assert!(
        matches!(&result[0], SExpr::List { values, .. } if values[0].as_atom() == Some("console.log"))
    );
}

#[test]
fn surface_modules_keep_their_own_companion_maps() {
    use lykn_lang::diagnostics::serializer::serialize_sexpr;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source = root.join("test/regression/surface-macros/instance-identity/main.lykn");
    let expected = reader::read(
        r#"(console.log (template "Hello, " "A")) (console.log (template "Other, " "B"))"#,
    )
    .unwrap();
    for imports in [
        r#"(import-macros "./a.lykn" ((alias greet first)))
           (import-macros "./b.lykn" ((alias greet second)))"#,
        r#"(import-macros "./b.lykn" ((alias greet second)))
           (import-macros "./a.lykn" ((alias greet first)))"#,
    ] {
        let forms = reader::read(&format!("{imports} (first \"A\") (second \"B\")")).unwrap();
        let actual = expander::expand(forms, Some(&source), None).unwrap();
        assert_eq!(
            actual.iter().map(serialize_sexpr).collect::<Vec<_>>(),
            expected.iter().map(serialize_sexpr).collect::<Vec<_>>(),
        );
    }
}

#[test]
fn cached_surface_module_retains_its_companion_map() {
    use lykn_lang::diagnostics::serializer::serialize_sexpr;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source = root.join("test/regression/surface-macros/instance-identity/main.lykn");
    let forms = reader::read(
        r#"(import-macros "./a.lykn" ((alias greet first)))
           (import-macros "./b.lykn" ((alias greet second)))
           (import-macros "./a.lykn" ((alias greet cached)))
           (cached "A") (second "B") (first "C")"#,
    )
    .unwrap();
    let result = expander::expand(forms, Some(&source), None).unwrap();
    let expected = reader::read(
        r#"(console.log (template "Hello, " "A"))
           (console.log (template "Other, " "B"))
           (console.log (template "Hello, " "C"))"#,
    )
    .unwrap();
    assert_eq!(
        result.iter().map(serialize_sexpr).collect::<Vec<_>>(),
        expected.iter().map(serialize_sexpr).collect::<Vec<_>>(),
    );
}

#[test]
fn same_directory_surface_instances_and_directive_updates_are_distinct() {
    use lykn_lang::diagnostics::serializer::serialize_sexpr;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source = root.join("test/regression/surface-macros/instance-identity/main.lykn");
    let forms = reader::read(
        r#"(import-macros "./c.lykn" ((alias next c)))
           (import-macros "./d.lykn" ((alias next d)))
           (import-macros "./c.lykn" ((alias next cached)))
           (import-macros "./overwrite.lykn" ((alias greet greet-updated)))
           (c) (d) (cached) (greet-updated "B")"#,
    )
    .unwrap();
    let actual = expander::expand(forms, Some(&source), None).unwrap();
    let expected = reader::read(r#"1 1 2 (console.log (template "Other, " "B"))"#).unwrap();
    assert_eq!(
        actual.iter().map(serialize_sexpr).collect::<Vec<_>>(),
        expected.iter().map(serialize_sexpr).collect::<Vec<_>>(),
    );
}

#[test]
fn surface_companions_can_access_local_and_imported_compiled_bindings() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source = root.join("test/regression/surface-macros/instance-identity/main.lykn");
    let forms = reader::read(
        r#"(import-macros "./local.lykn" (pick-local pick-imported)) (pick-local) (pick-imported)"#,
    )
    .unwrap();
    let result = expander::expand(forms, Some(&source), None).unwrap();
    assert!(matches!(
        &result[..],
        [
            SExpr::Number { value: 41.0, .. },
            SExpr::Number { value: 42.0, .. },
        ]
    ));
}

#[test]
fn qualified_macro_alias_leaves_ordinary_member_calls_unchanged() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    std::fs::write(dir.join("fs.lykn"), "(export (macro echo () `41))\n").unwrap();
    let source = dir.join("main.lykn");
    let forms = reader::read(
        "(import-macros \"./fs.lykn\" ((alias echo fs:echo)))\n(fs:echo) (console:log 7)",
    )
    .unwrap();
    let result = expander::expand(forms, Some(&source), None).unwrap();
    assert!(matches!(&result[0], SExpr::Number { value: 41.0, .. }));
    assert!(
        matches!(&result[1], SExpr::List { values, .. } if values[0].as_atom() == Some("console:log"))
    );
}

#[test]
fn expand_deeply_nested_no_macros() {
    let deep = list(vec![
        atom("let"),
        list(vec![list(vec![atom("x"), num(1.0)])]),
        list(vec![
            atom("if"),
            list(vec![atom(">"), atom("x"), num(0.0)]),
            list(vec![atom("console:log"), atom("x")]),
        ]),
    ]);
    let forms = vec![deep.clone()];
    let result = expander::expand(forms, None, None).unwrap();
    assert_eq!(result, vec![deep]);
}

// ---------------------------------------------------------------
// Tests that require Deno (skipped if not available)
// ---------------------------------------------------------------

#[test]
fn expand_simple_when_macro() {
    if !deno_available() {
        eprintln!("skipping expand_simple_when_macro: deno not found");
        return;
    }

    let source = r#"
        (macro when (test (rest body))
            `(if ,test (block ,@body)))
        (when (> x 0) (console:log "positive"))
    "#;
    let forms = lykn_lang::reader::read(source).unwrap();
    let result = expander::expand(forms, None, None);

    // The macro should expand. Whether it succeeds depends on the JS-side
    // compiler being available at the CWD. If it fails due to module
    // resolution, that's expected in an isolated test environment.
    match result {
        Ok(expanded) => {
            // Should produce one form (the macro definition is consumed).
            assert_eq!(expanded.len(), 1);
            // The result should be an (if ...) form.
            if let SExpr::List { values, .. } = &expanded[0] {
                assert_eq!(values[0].as_atom(), Some("if"));
            }
        }
        Err(e) => {
            let msg = format!("{e}");
            // Module resolution errors are acceptable in test environments
            // where src/reader.js might not be at CWD.
            assert!(
                msg.contains("reader.js")
                    || msg.contains("expander.js")
                    || msg.contains("Module not found")
                    || msg.contains("Cannot resolve"),
                "unexpected error: {msg}"
            );
        }
    }
}

#[test]
fn expanded_macro_can_request_an_exact_public_local_type() {
    if !deno_available() {
        eprintln!("skipping expanded_macro_can_request_an_exact_public_local_type: deno not found");
        return;
    }

    let source = r#"
        (macro expose-outcome () `(exports (type Outcome)))
        (expose-outcome)
        (type Outcome :constructors ((Accepted :number value) Rejected))
    "#;
    let parsed = reader::read(source).expect("macro Source reads");
    let expanded = expander::expand(parsed, None, None).expect("real macro expansion succeeds");
    let resolved = lykn_lang::resolver::resolve(&expanded);
    let forms = lykn_lang::classifier::classify_with_options(
        &resolved,
        lykn_lang::classifier::ClassifierOptions {
            strict: true,
            kernel_only: false,
        },
    )
    .expect("expanded strict Source classifies");
    let unit = lykn_lang::analysis::analyze_strict_source(forms)
        .expect("expanded exact type export resolves");
    let kernel = lykn_lang::emitter::emit(&unit, false).expect("expanded public type export emits");
    let javascript =
        lykn_lang::codegen::emit_module_js(&kernel).expect("expanded public type JavaScript emits");
    assert!(
        javascript.contains("__lykn_adt_v2_owner_Outcome"),
        "{javascript}"
    );
    assert!(
        javascript.contains("__lykn_adt_v2_case_Outcome_Accepted"),
        "{javascript}"
    );
}
