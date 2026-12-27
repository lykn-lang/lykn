//! Exercise both consumers against actual source, including the no-write paths.
use std::fs;
use std::process::{Command, Output};

struct Fixture(tempfile::TempDir);

impl Fixture {
    fn new(source: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("sample.lykn"), source).unwrap();
        Self(dir)
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .current_dir(self.0.path())
            .args(args)
            .arg("sample.lykn")
            .output()
            .unwrap()
    }

    fn ok(&self, args: &[&str]) -> Output {
        let output = self.run(args);
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        output
    }

    fn source(&self) -> String {
        fs::read_to_string(self.0.path().join("sample.lykn")).unwrap()
    }
}

const FLAG: &str = "--add-missing-returns";

#[test]
fn preview_check_and_write_preserve_arguments_comments_and_existing_contracts() {
    let source = ";; 雪\r\n(func cap\r\n  :args (:number n) ;; keep\r\n  :body (if (> n 0) n 0))\r\n(func old :returns :any :body true)\r\n(func limit 10)\r\n";
    let expected = source
        .replace("  :body", "  :returns :number\r\n  :body")
        .replace("limit 10", "limit :returns :number :body 10");
    let f = Fixture::new(source);
    assert_eq!(f.ok(&["fmt"]).stdout, source.as_bytes());
    assert_eq!(f.ok(&["fmt", FLAG]).stdout, expected.as_bytes());
    assert_eq!(
        f.run(&["fmt", FLAG, "--check", "--write"]).status.code(),
        Some(1)
    );
    assert_eq!(f.source(), source);
    f.ok(&["fmt", FLAG, "--write"]);
    assert_eq!(f.source(), expected);
    f.ok(&["fmt", FLAG, "--check"]);
    assert_eq!(f.ok(&["fmt", FLAG]).stdout, expected.as_bytes());
    f.ok(&["compile"]);
}

#[test]
fn compile_only_suggests_and_leaves_javascript_and_kernel_unchanged() {
    let original = "(func limit :body 10)\n(console:log (limit))";
    let f = Fixture::new(original);
    for flags in [vec![], vec!["--kernel-json"], vec!["--strip-assertions"]] {
        let mut args = vec!["compile"];
        args.extend(flags);
        let plain = f.ok(&args);
        assert!(!plain.stdout.is_empty());
        assert!(plain.stderr.is_empty());
        args.push(FLAG);
        let suggestions = f.ok(&args);
        assert_eq!(plain.stdout, suggestions.stdout);
        assert!(
            String::from_utf8_lossy(&suggestions.stderr)
                .contains("sample.lykn:1:13: limit: add :returns :number")
        );
    }
    let out = f.ok(&["compile", FLAG, "-o", "sample.js"]);
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).contains("add :returns :number"));
    assert_eq!(
        fs::read(f.0.path().join("sample.js")).unwrap(),
        f.ok(&["compile"]).stdout
    );
    assert_eq!(f.source(), original);
}

#[test]
fn derives_per_clause_and_only_when_all_paths_prove_the_same_guard() {
    let f = Fixture::new(
        r#"(func increment :args (:number n) :body (+ n 1))
(func label :args (:string key) :body (+ "key=" key))
(func ok :args (:number n) :body (>= n 0))
(func choose :args (:boolean b) :body (cond (b "yes") (:else "no")))
(func by-type
  (:args (:number n) :body n)
  (:args (:string s) :body s))
(func disabled :body false)"#,
    );
    let before = f.ok(&["compile", "--strip-assertions"]);
    f.ok(&["fmt", FLAG, "-w"]);
    let edited = f.source();
    assert_eq!(edited.matches(":returns :number").count(), 2, "{edited}");
    assert_eq!(edited.matches(":returns :boolean").count(), 2, "{edited}");
    assert_eq!(edited.matches(":returns :string").count(), 3, "{edited}");
    assert_eq!(edited.matches(":args").count(), 6);
    assert_eq!(
        f.ok(&["compile", "--strip-assertions"]).stdout,
        before.stdout
    );
    f.ok(&["fmt", FLAG, "--check"]);
    f.ok(&["compile"]);
}

#[test]
fn skips_unknowns_nan_risks_shadowed_operators_and_mixed_branches() {
    let original = r#"(func retries :body (Number "absent"))
(func unknown :args (:any v) :body v)
(func difference :args (:number a :number b) :body (- a b))
(func product :args (:number a) :body (* a 0))
(func mixed :args (:boolean b) :body (if b 1 "one"))
(func call :args (:function f) :body (f))
(func masked :args (:function = :number n) :body (= n 1))
(func opaque :args (:number x) :body (console:log x) x)
(console:log (retries))"#;
    let f = Fixture::new(original);
    assert_eq!(f.ok(&["fmt", FLAG]).stdout, f.ok(&["fmt"]).stdout);
    assert!(!String::from_utf8_lossy(&f.ok(&["compile", FLAG]).stderr).contains("add :returns"));
}

#[test]
fn neither_macro_declarations_nor_quoted_forms_are_edit_sites() {
    let f = Fixture::new("(import-macros \"./missing.lykn\" (custom))\n(func limit 10)");
    assert_eq!(f.ok(&["fmt", FLAG]).stdout, f.ok(&["fmt"]).stdout);
    let quoted = Fixture::new("(bind data '(func sample 1))\n(func limit :body 10)");
    let preview = String::from_utf8(quoted.ok(&["fmt", FLAG]).stdout).unwrap();
    assert!(preview.contains("'(func sample 1)"));
    assert!(preview.contains("(func limit :returns :number :body 10)"));
}

#[test]
fn invalid_argument_lists_are_never_repaired_or_written() {
    let source = "(func possible 1)\n(func bad :args (x) :body x)";
    let f = Fixture::new(source);
    let output = f.run(&["fmt", FLAG, "-w"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("expected type"));
    assert_eq!(f.source(), source);
}

#[test]
fn later_uses_cannot_specialise_a_function_or_supply_missing_evidence() {
    let original = r#"(func pass :args (:any value) :body value)
(func negated :args (:boolean b) :body (not b))
(console:log (pass 3) (negated true))"#;
    let f = Fixture::new(original);
    let expected = original.replace(":body (not b)", ":returns :boolean :body (not b)");
    assert_eq!(f.ok(&["fmt", FLAG]).stdout, expected.as_bytes());
    let g = Fixture::new(&original.replace("(pass 3)", "(pass \"text\")"));
    assert_eq!(
        g.ok(&["fmt", FLAG]).stdout,
        expected.replace("(pass 3)", "(pass \"text\")").as_bytes()
    );
}

#[test]
fn adding_annotations_does_not_change_the_checked_result_or_reject_nan() {
    let f = Fixture::new(
        r#"(func absent :body (Number "absent"))
(func offset :args (:number n) :body (+ n 2))
(func retry :args (:number n) :body (if (< n 0) 0 n))
(console:log (absent) (offset 40) (retry -1) (retry 0) (retry 7))"#,
    );
    fs::write(f.0.path().join("project.json"), "{}").unwrap();
    let run = || f.ok(&["run", "--no-prompt", "--cached-only"]);
    let before = run();
    assert_eq!(
        String::from_utf8_lossy(&before.stdout).trim(),
        "NaN 42 0 0 7"
    );
    f.ok(&["fmt", FLAG, "-w"]);
    let after = run();
    assert_eq!(before.stdout, after.stdout);
    assert_eq!(f.source().matches(":returns :number").count(), 2);
}
