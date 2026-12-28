//! End-to-end local producer and consumer checks.
use serde_json::json;
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

const LEAF: &str = "(type (Receipt T) :constructors ((Issued :T value) Pending))
(type (Pair L R) :constructors ((Both :L left :R right)))
(type (Wrapper T) :constructors ((Wrap (:Receipt :T) item)))
(type Partner :constructors ((Kept :number amount)))
(exports (type Receipt) (type Pair) (type Wrapper) (type Partner))";
const BARREL: &str = "(import \"./a.js\" ((alias Receipt Bill) Pair Wrapper Partner)) (exports Bill Pair Wrapper Partner)";
const MAIN: &str = "(import \"./a.js\" (Receipt))
(import \"./bill.js\" (Bill Pair Wrapper Partner))
(import \"./b.js\" ((alias Receipt Other)))
(import \"./a.js?copy=1\" ((alias Receipt Query)))
(func read-bill :args ((:Bill :string) item) :returns :string :body
  (match item ((Bill:Issued payload) payload) (Bill:Pending \"pending\")))
(bind (:Receipt :string) direct (Receipt:Issued \"direct\"))
(bind (:Bill :string) renamed direct)
(bind (:Pair :number :string) pair (Pair:Both 7 \"tea\"))
(bind (:Wrapper :string) wrapped (Wrapper:Wrap direct))
(bind (:Other :string) other (Other:Issued \"other\"))
(bind (:Query :string) query (Query:Issued \"query\"))
(bind (:Receipt :number) empty Receipt:Pending)
(bind (:Bill :string) also-empty Bill:Pending)
(console:log (read-bill renamed) pair:left pair:right other:value query:value
  (= empty also-empty) (Object:is-frozen direct) wrapped:item:value)";

fn cli(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lykn"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

fn succeeds(dir: &Path, args: &[&str]) {
    let result = cli(dir, args);
    assert!(result.status.success(), "{args:?}: {result:?}");
}

#[test]
fn generated_constructor_clauses_preserve_keyword_nodes() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    fs::write(
        dir.join("generated.lykn"),
        r#"
(macro define-label (annotation)
  `(type Label :constructors ((Text ,annotation value) (Literal :string value) Empty)))
(define-label :string)
(macro define-spliced (fields) `(type Spliced :constructors (,@fields Empty)))
(define-spliced ((Number :number value) (Text :string value)))
(bind item (Label:Text "macro"))
(bind literal (Label:Literal "literal"))
(bind number (Spliced:Number 7))
(console:log (match item ((Label:Text value) value) ((Label:Literal value) value) (Label:Empty "empty")) literal:value number:value)
"#,
    )
    .unwrap();
    succeeds(dir, &["check", "generated.lykn"]);
    succeeds(dir, &["compile", "generated.lykn", "-o", "generated.js"]);
    let run = Command::new("deno")
        .current_dir(dir)
        .args([
            "run",
            "--no-config",
            "--cached-only",
            "--no-remote",
            "--no-npm",
            "generated.js",
        ])
        .output()
        .unwrap();
    assert!(run.status.success(), "{run:?}");
    assert_eq!(String::from_utf8_lossy(&run.stdout), "macro literal 7\n");
    fs::write(
        dir.join("bad.lykn"),
        "(macro bad () `(type Bad First Second)) (bad)",
    )
    .unwrap();
    let bad = cli(dir, &["check", "bad.lykn"]);
    assert!(
        !bad.status.success() && String::from_utf8_lossy(&bad.stderr).contains(":constructors"),
        "{bad:?}"
    );
}

fn setup(dir: &Path, stripped: bool) {
    for (name, source) in [
        ("a.lykn", LEAF),
        ("b.lykn", LEAF),
        ("bill.lykn", BARREL),
        ("main.lykn", MAIN),
    ] {
        fs::write(dir.join(name), source).unwrap();
    }
    let mode = if stripped { "stripped" } else { "checked" };
    let frozen = json!({"kind":"frozen-outer","owner":"Receipt"});
    let mutable = json!({"kind":"mutable"});
    let manifest = json!({"modules":[
        {"source":"a.lykn","output":"a.js","profile":frozen,"assertions":mode},
        {"source":"a.lykn","output":"a.js?copy=1","profile":frozen,"assertions":mode},
        {"source":"b.lykn","output":"b.js","profile":frozen,"assertions":mode},
        {"source":"bill.lykn","output":"bill.js","profile":mutable,"assertions":mode}
    ]});
    fs::write(dir.join("modules.json"), manifest.to_string()).unwrap();
    succeeds(
        dir,
        &[
            "compile",
            "--producer-modules",
            "modules.json",
            "a.lykn",
            "-o",
            "a.js",
        ],
    );
    succeeds(
        dir,
        &[
            "compile",
            "--producer-modules",
            "modules.json",
            "b.lykn",
            "-o",
            "b.js",
        ],
    );
    succeeds(
        dir,
        &[
            "compile",
            "--producer-modules",
            "modules.json",
            "bill.lykn",
            "-o",
            "bill.js",
        ],
    );
}

#[test]
fn imported_constructor_callbacks_preserve_installation_identity() {
    let provider = "(type Reason :constructors ((Bad :number value)))\n\
        (type Config :constructors ((Invalid :Reason reason) (Missing :string path)))\n\
        (exports (type Reason) (type Config))";
    let good = r#"
      (import "./a.js" ((alias Reason Cause) (alias Config Settings)))
      (import "./b.js" ((alias Reason OtherCause) (alias Config OtherSettings)))
      (type (Result T E) :constructors ((Ok :T value) (Err :E error)))
      (func (map-error A E F)
        :args ((:Result :A :E) result (:function (:E) :F) convert)
        :returns (:Result :A :F)
        :body (match result
          ((Result:Ok value) (Result:Ok value))
          ((Result:Err error) (Result:Err (convert error)))))
      (bind (:function (:Cause) :Settings) wrap Settings:Invalid)
      (bind cause (Cause:Bad 12))
      (bind (:Result :number :Cause) input (Result:Err cause))
      (bind (:Result :number :Settings) output (map-error input wrap))
      (console:log (= output:error:reason cause) output:error:reason:value)
    "#;
    for mode in ["checked", "stripped"] {
        let scratch = tempfile::tempdir().unwrap();
        let dir = scratch.path();
        for (name, source) in [
            ("a.lykn", provider),
            ("b.lykn", provider),
            ("good.lykn", good),
        ] {
            fs::write(dir.join(name), source).unwrap();
        }
        fs::write(
            dir.join("bad.lykn"),
            good.replace(
                ":Cause) :Settings) wrap Settings:Invalid",
                ":Cause) :Settings) wrap OtherSettings:Invalid",
            ),
        )
        .unwrap();
        fs::write(
            dir.join("modules.json"),
            json!({"modules":[
                {"source":"a.lykn","output":"a.js","assertions":mode},
                {"source":"b.lykn","output":"b.js","assertions":mode}
            ]})
            .to_string(),
        )
        .unwrap();
        for (source, output) in [("a.lykn", "a.js"), ("b.lykn", "b.js")] {
            succeeds(
                dir,
                &[
                    "compile",
                    "--producer-modules",
                    "modules.json",
                    source,
                    "-o",
                    output,
                ],
            );
        }
        succeeds(
            dir,
            &["check", "--resolved-modules", "modules.json", "good.lykn"],
        );
        let mut args = vec![
            "compile",
            "--resolved-modules",
            "modules.json",
            "good.lykn",
            "-o",
            "good.js",
        ];
        if mode == "stripped" {
            args.push("--strip-assertions");
        }
        succeeds(dir, &args);
        let bad = cli(
            dir,
            &["check", "--resolved-modules", "modules.json", "bad.lykn"],
        );
        assert!(!bad.status.success(), "{bad:?}");
        let run = Command::new("deno")
            .current_dir(dir)
            .args([
                "run",
                "--no-config",
                "--cached-only",
                "--no-remote",
                "--no-npm",
                "good.js",
            ])
            .output()
            .unwrap();
        assert!(run.status.success(), "{run:?}");
        assert_eq!(String::from_utf8_lossy(&run.stdout), "true 12\n");
    }
}

#[test]
fn fixed_nominal_fields_require_the_same_fresh_installation() {
    let provider = "(type Badge :constructors ((Named :string text)))\n\
        (type (Envelope T) :constructors ((Stamped :Badge badge)))\n\
        (exports (type Badge) (type Envelope))";
    let good = r#"(import "./a.js" ((alias Badge Seal) Envelope))
        (import "./b.js" ((alias Badge Twin)))
        (bind :Seal badge (Seal:Named "approved"))
        (bind (:Envelope :number) stamped (Envelope:Stamped badge))
        (console:log (= stamped:badge badge) stamped:badge:text)"#;
    let wrong = good.replace(":Seal badge (Seal:Named", ":Twin badge (Twin:Named");
    for mode in ["checked", "stripped"] {
        let scratch = tempfile::tempdir().unwrap();
        let dir = scratch.path();
        fs::write(dir.join("a.lykn"), provider).unwrap();
        fs::write(dir.join("b.lykn"), provider).unwrap();
        fs::write(dir.join("good.lykn"), good).unwrap();
        fs::write(dir.join("wrong.lykn"), &wrong).unwrap();
        let manifest = json!({"modules": [
            {"source":"a.lykn","output":"a.js","assertions":mode},
            {"source":"b.lykn","output":"b.js","assertions":mode}
        ]});
        fs::write(dir.join("modules.json"), manifest.to_string()).unwrap();
        for (source, output) in [("a.lykn", "a.js"), ("b.lykn", "b.js")] {
            succeeds(
                dir,
                &[
                    "compile",
                    "--producer-modules",
                    "modules.json",
                    source,
                    "-o",
                    output,
                ],
            );
        }
        succeeds(
            dir,
            &["check", "--resolved-modules", "modules.json", "good.lykn"],
        );
        let mut args = vec![
            "compile",
            "--resolved-modules",
            "modules.json",
            "good.lykn",
            "-o",
            "good.js",
        ];
        if mode == "stripped" {
            args.push("--strip-assertions");
        }
        succeeds(dir, &args);
        let run = Command::new("deno")
            .current_dir(dir)
            .args([
                "run",
                "--no-config",
                "--cached-only",
                "--no-remote",
                "--no-npm",
                "good.js",
            ])
            .output()
            .unwrap();
        assert!(run.status.success(), "{run:?}");
        assert_eq!(String::from_utf8_lossy(&run.stdout), "true approved\n");
        let mut reject_args = vec![
            "compile",
            "--resolved-modules",
            "modules.json",
            "wrong.lykn",
            "-o",
            "wrong.js",
        ];
        if mode == "stripped" {
            reject_args.push("--strip-assertions");
        }
        let rejected = cli(dir, &reject_args);
        assert!(!rejected.status.success(), "{rejected:?}");
        assert!(
            String::from_utf8_lossy(&rejected.stderr).contains("Twin does not match expected Seal")
        );
        assert!(!dir.join("wrong.js").exists());
    }
}

#[test]
fn staged_aliases_slots_and_installations_execute() {
    for stripped in [false, true] {
        let scratch = tempfile::tempdir().unwrap();
        let dir = scratch.path();
        setup(dir, stripped);
        succeeds(
            dir,
            &["check", "--resolved-modules", "modules.json", "main.lykn"],
        );
        let mut args = vec![
            "compile",
            "--resolved-modules",
            "modules.json",
            "main.lykn",
            "-o",
            "main.js",
        ];
        if stripped {
            args.push("--strip-assertions");
        }
        succeeds(dir, &args);
        let run = Command::new("deno")
            .current_dir(dir)
            .args([
                "run",
                "--no-config",
                "--cached-only",
                "--no-remote",
                "--no-npm",
                "main.js",
            ])
            .output()
            .unwrap();
        assert!(run.status.success(), "{run:?}");
        assert_eq!(
            String::from_utf8_lossy(&run.stdout),
            "direct 7 tea other query true true direct\n"
        );
    }
}

#[test]
fn rejects_wrong_applications_and_unproved_values_in_both_modes() {
    for stripped in [false, true] {
        let scratch = tempfile::tempdir().unwrap();
        let dir = scratch.path();
        setup(dir, stripped);
        for (source, diagnostic) in [
            ("(bind (:Bill :string) x (Bill:Issued 7))", "does not match"),
            (
                "(bind (:Bill :number) x (Bill:Issued 7)) (bind (:Bill :string) y x)",
                "does not match",
            ),
            (
                "(bind (:Other :string) x (Other:Issued \"x\")) (bind (:Bill :string) y x)",
                "does not match",
            ),
            (
                "(bind (:Pair :number :string) x (Pair:Both \"x\" 7))",
                "does not match",
            ),
            (
                "(bind (:Wrapper :string) x (Wrapper:Wrap (Receipt:Issued 7)))",
                "does not match",
            ),
            (
                "(bind (:Bill :string :number) x Bill:Pending)",
                "expects 1 arguments",
            ),
        ] {
            let text = format!(
                "(import \"./a.js\" (Receipt)) (import \"./bill.js\" (Bill Pair Wrapper)) (import \"./b.js\" ((alias Receipt Other))) {source}"
            );
            fs::write(dir.join("main.lykn"), text).unwrap();
            let mut args = vec![
                "compile",
                "--resolved-modules",
                "modules.json",
                "main.lykn",
                "-o",
                "main.js",
            ];
            if stripped {
                args.push("--strip-assertions");
            }
            let result = cli(dir, &args);
            let error = String::from_utf8_lossy(&result.stderr);
            assert!(
                !result.status.success() && error.contains(diagnostic),
                "{source}: {result:?}"
            );
            assert!(!dir.join("main.js").exists());
        }
    }
}

#[test]
fn rejects_stale_unused_products_and_protects_both_output_files() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    setup(dir, false);
    fs::write(dir.join("main.lykn"), "(import \"./a.js\" (Receipt)) (import \"./bill.js\" (Bill)) (bind (:Bill :string) x (Bill:Issued \"x\"))").unwrap();
    let original = fs::read(dir.join("a.d.ts")).unwrap();
    let result = cli(
        dir,
        &[
            "compile",
            "--resolved-modules",
            "modules.json",
            "main.lykn",
            "-o",
            "a.mjs",
        ],
    );
    assert!(!result.status.success(), "{result:?}");
    assert_eq!(fs::read(dir.join("a.d.ts")).unwrap(), original);
    assert!(!dir.join("a.mjs").exists());
    fs::write(dir.join("a.js"), "throw new Error('must not execute')").unwrap();
    let result = cli(
        dir,
        &["check", "--resolved-modules", "modules.json", "main.lykn"],
    );
    assert!(
        !result.status.success()
            && String::from_utf8_lossy(&result.stderr).contains("stale producer"),
        "{result:?}"
    );
    assert!(result.stdout.is_empty());
}

#[test]
fn rejects_hidden_module_forms_even_with_valid_imports() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    setup(dir, false);
    for hidden in [
        "(kernel:import \"./a.js\" (Receipt))",
        "(do (import \"./a.js\" (Receipt)))",
        "(kernel:export Receipt)",
        "(import-macros \"./a.js\" (Receipt))",
    ] {
        fs::write(
            dir.join("main.lykn"),
            format!("(import \"./a.js\" (Receipt)) {hidden}"),
        )
        .unwrap();
        let result = cli(
            dir,
            &["check", "--resolved-modules", "modules.json", "main.lykn"],
        );
        assert!(
            !result.status.success()
                && String::from_utf8_lossy(&result.stderr).contains("static module forms"),
            "{result:?}"
        );
    }
}

#[test]
fn checks_side_effect_edges_and_resolves_from_output_location() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    fs::create_dir(dir.join("out")).unwrap();
    fs::write(dir.join("a.lykn"), LEAF).unwrap();
    fs::write(dir.join("b.lykn"), LEAF).unwrap();
    fs::write(dir.join("main.lykn"), "(import \"./a.js\" (Receipt)) (import \"./b.js\") (bind (:Receipt :string) x (Receipt:Issued \"ok\")) (console:log x:value)").unwrap();
    let manifest = json!({"modules":[
        {"source":"a.lykn","output":"out/a.js","profile":{"kind":"frozen-outer","owner":"Receipt"},"assertions":"checked"},
        {"source":"b.lykn","output":"out/b.js","profile":{"kind":"mutable"},"assertions":"checked"}
    ]});
    fs::write(dir.join("modules.json"), manifest.to_string()).unwrap();
    succeeds(
        dir,
        &[
            "compile",
            "--producer-modules",
            "modules.json",
            "a.lykn",
            "-o",
            "out/a.js",
        ],
    );
    succeeds(
        dir,
        &[
            "compile",
            "--producer-modules",
            "modules.json",
            "b.lykn",
            "-o",
            "out/b.js",
        ],
    );
    let missing = cli(
        dir,
        &["check", "--resolved-modules", "modules.json", "main.lykn"],
    );
    assert!(!missing.status.success(), "{missing:?}");
    succeeds(
        dir,
        &[
            "compile",
            "--resolved-modules",
            "modules.json",
            "main.lykn",
            "-o",
            "out/main.js",
        ],
    );
    fs::write(
        dir.join("out/b.js"),
        "throw new Error('unused dependency executed')",
    )
    .unwrap();
    let stale = cli(
        dir,
        &[
            "compile",
            "--resolved-modules",
            "modules.json",
            "main.lykn",
            "-o",
            "out/other.js",
        ],
    );
    assert!(
        !stale.status.success()
            && String::from_utf8_lossy(&stale.stderr).contains("stale producer"),
        "{stale:?}"
    );
    assert!(!dir.join("out/other.js").exists());
    assert!(stale.stdout.is_empty());
}

#[test]
fn rejects_shared_declaration_destinations_and_changed_source() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    setup(dir, false);
    fs::write(
        dir.join("main.lykn"),
        "(import \"./bill.js\" (Bill)) (bind (:Bill :string) x (Bill:Issued \"ok\"))",
    )
    .unwrap();
    fs::write(
        dir.join("a.lykn"),
        format!("{LEAF}\n(type Extra :constructors (ExtraCase))"),
    )
    .unwrap();
    let stale = cli(
        dir,
        &["check", "--resolved-modules", "modules.json", "main.lykn"],
    );
    assert!(
        !stale.status.success()
            && String::from_utf8_lossy(&stale.stderr).contains("stale producer"),
        "{stale:?}"
    );
    let manifest = json!({"modules":[
        {"source":"b.lykn","output":"same.js","profile":{"kind":"mutable"},"assertions":"checked"},
        {"source":"b.lykn","output":"same.mjs","profile":{"kind":"mutable"},"assertions":"checked"}
    ]});
    fs::write(dir.join("collision.json"), manifest.to_string()).unwrap();
    let collision = cli(
        dir,
        &[
            "compile",
            "--producer-modules",
            "collision.json",
            "b.lykn",
            "-o",
            "same.js",
        ],
    );
    assert!(
        !collision.status.success()
            && String::from_utf8_lossy(&collision.stderr).contains("share a declaration"),
        "{collision:?}"
    );
    assert!(!dir.join("same.js").exists());
}
