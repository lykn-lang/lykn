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

#[test]
fn composite_results_preview_write_repeat_and_execute() {
    let source = r#";; Keep the authored key and both branches.
(type (Option T) :constructors ((Some :T value) None))
(type (Box A) :constructors ((Put :A value)))
(type Signal :constructors (Ready))
(func lookup-limit :args (:string key)
  :body (if (= key "fast") (Option:Some 0) Option:None))
(func nested :args (:number n) :body (Box:Put (Option:Some n)))
(func signal :args () :body Signal:Ready)
(func factory :args () :body (fn (:number n) (+ n 1)))
(console:log (JSON:stringify (lookup-limit "fast"))
  (JSON:stringify (lookup-limit "slow")) (JSON:stringify (nested 42))
  (JSON:stringify (signal)) ((factory) 41))
"#;
    let f = Fixture::new(source);
    fs::write(f.0.path().join("project.json"), "{}").unwrap();
    let plain = f.ok(&["compile"]);
    let report = f.ok(&["compile", FLAG]);
    assert_eq!(plain.stdout, report.stdout);
    let stderr = String::from_utf8(report.stderr).unwrap();
    for ty in [
        "(:Option :number)",
        "(:Box (:Option :number))",
        ":Signal",
        "(:-> (:number) :number)",
    ] {
        assert!(stderr.contains(ty), "{stderr}");
    }
    let before = f.ok(&["run", "--no-prompt", "--cached-only"]).stdout;
    let stripped = f.ok(&["compile", "--strip-assertions"]).stdout;
    let preview = f.ok(&["fmt", FLAG]).stdout;
    assert_eq!(
        f.run(&["fmt", FLAG, "--check", "--write"]).status.code(),
        Some(1)
    );
    assert_eq!(f.source(), source);
    f.ok(&["fmt", FLAG, "--write"]);
    let saved = f.source();
    assert_eq!(saved.as_bytes(), preview);
    assert!(saved.contains(";; Keep the authored key"));
    assert!(saved.contains(":args (:string key)"));
    assert_eq!(saved.matches(":returns").count(), 4, "{saved}");
    f.ok(&["fmt", FLAG, "--check"]);
    f.ok(&["fmt", FLAG, "--write"]);
    assert_eq!(f.source(), saved);
    assert_eq!(
        f.ok(&["run", "--no-prompt", "--cached-only"]).stdout,
        before
    );
    assert_eq!(f.ok(&["compile", "--strip-assertions"]).stdout, stripped);
}

#[test]
fn local_scopes_and_negative_evidence() {
    let source = r#"
(type (Option T) :constructors ((Some :T value) None))
(type (Other T) :constructors ((Some :T value) None))
(func local :args (:number n) :body (let (a (+ n 1) b a) b))
(func sequence :args (:boolean flag) :body (do (bind n 42) (if flag n 1)))
(func shadow :args (:number n) :body (let (n "text") n))
(func risk :args (:number n) :body (Option:Some (* n 0)))
(func difference :args (:number n) :body (Option:Some (- n n)))
(func mixed :args (:boolean b) :body (if b (Option:Some 1) (Other:Some 1)))
(func mixed-slot :args (:boolean b) :body (if b (Option:Some 1) (Option:Some "x")))
(func broad :args (:any x) :body x)
(func effect :args () :body (console:log 1) 42)
(func mutation :args (:object n) :body (set! n:value 1) 42)
(func call :args () :body (unknown))
(func opaque-test :args () :body (if (unknown) 1 2))
(func missing :args (:boolean b) :body (if b 1))
(func quoted :args () :body '(func fake 1))
(func shorthand :body (fn (:number n) (+ n 1)))
(func explicit :args () :returns :any :body 1)
(func arrow :args () :returns (:-> (:number) :number) :body (fn (:number n) n))
(func alias :args () :returns (:function (:number) :number) :body (fn (:number n) n))
"#;
    let f = Fixture::new(source);
    let preview = String::from_utf8(f.ok(&["fmt", FLAG]).stdout).unwrap();
    assert_eq!(preview.matches(":returns :number").count(), 2, "{preview}");
    assert!(preview.contains(":returns :string"), "{preview}");
    assert_eq!(preview.matches(":returns").count(), 6, "{preview}");
    assert!(preview.contains(":returns (:function (:number) :number)"));
    assert!(preview.contains("(func shorthand :body"));
}

#[test]
fn genuine_callable_escape_drops_only_the_unusable_proposal() {
    let source = r#"(func adder :args (:number by) :body (fn (:number n) by))
(func safe :body 42)
(bind factory adder)
(bind add-two (factory 2))
(console:log (add-two 40) (safe))
"#;
    let f = Fixture::new(source);
    let preview = String::from_utf8(f.ok(&["fmt", FLAG]).stdout).unwrap();
    assert!(
        preview.contains("(func adder :args (:number by) :body"),
        "{preview}"
    );
    assert!(
        preview.contains("(func safe :returns :number :body 42)"),
        "{preview}"
    );
    f.ok(&["fmt", FLAG, "--write"]);
    f.ok(&["fmt", FLAG, "--check"]);
    assert_eq!(f.source(), preview);
}

#[test]
fn applied_conditions_use_portable_direct_operands() {
    let source = r#"(type (Option T) :constructors ((Some :T value) None))
(type Signal :constructors (Ready))
(func direct :args (:number n) :body (if (= n 41) (Option:Some n) (Option:Some 42)))
(func computed :args (:number n) :body (if (= (+ n 1) 42) (Option:Some n) (Option:Some 42)))
(func negated :args (:boolean b) :body (if (not b) (Option:Some 1) (Option:Some 2)))
(func scalar :args (:number n) :body (= (+ n 1) 42))
(func nominal :body Signal:Ready)
"#;
    let f = Fixture::new(source);
    let preview = String::from_utf8(f.ok(&["fmt", FLAG]).stdout).unwrap();
    let report = String::from_utf8(f.ok(&["compile", FLAG]).stderr).unwrap();
    assert!(
        report.contains("direct: add :returns (:Option :number)"),
        "{report}"
    );
    assert!(!report.contains("computed: add"), "{report}");
    assert!(!report.contains("negated: add"), "{report}");
    assert!(report.contains("scalar: add :returns :boolean"), "{report}");
    assert!(
        preview.contains("nominal :returns :Signal :body"),
        "{preview}"
    );
}

#[test]
fn infinities_do_not_create_contracts() {
    let source = r#"(type (Option T) :constructors ((Some :T value) None))
(func zero :args (:number n) :body (Option:Some (* n 0)))
(func difference :args (:number n) :body (Option:Some (- n n)))
(console:log (Number:isNaN (get (zero Infinity) "value"))
  (Number:isNaN (get (zero (- 0 Infinity)) "value"))
  (Number:isNaN (get (difference Infinity) "value")))
"#;
    let f = Fixture::new(source);
    fs::write(f.0.path().join("project.json"), "{}").unwrap();
    let before = f.ok(&["run", "--no-prompt", "--cached-only"]).stdout;
    assert_eq!(String::from_utf8_lossy(&before).trim(), "true true true");
    assert!(!String::from_utf8_lossy(&f.ok(&["compile", FLAG]).stderr).contains("add :returns"));
    f.ok(&["fmt", FLAG, "--write"]);
    assert_eq!(
        f.ok(&["run", "--no-prompt", "--cached-only"]).stdout,
        before
    );
}
