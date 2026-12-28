use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const LONG_FORM: &str = "(  call   first-argument   second-argument   third-argument   fourth-argument   fifth-argument   sixth-argument   seventh-argument   eighth-argument )";
const WIDTH_FORM: &str = "(call one two three four five six seven eight nine ten eleven)";
const PINNED_SOURCE_FILES: [&str; 17] = [
    "account-transitions",
    "church-numerals",
    "closure-objects",
    "collection-folds",
    "factorial-cli",
    "fetch-sequential-and-concurrent",
    "fish-messages",
    "fizzbuzz",
    "geometry-and-units",
    "goal-planning",
    "guessing-game",
    "handler-replacement",
    "in-memory-record-queries",
    "message-channel",
    "message-counter",
    "message-ring",
    "short-circuit-macro",
];

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lykn"))
        .args(args)
        .output()
        .expect("run real lykn CLI")
}

fn run_in(args: &[&str], cwd: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lykn"))
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("run real lykn CLI in fixture directory")
}

fn write_source(dir: &Path, name: &str, source: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, source).expect("write fixture");
    path
}

#[test]
fn formatter_cli_stdout_check_and_repeat_write_preserve_source() {
    let temp = tempfile::tempdir().expect("create formatter fixture");
    let path = write_source(
        temp.path(),
        "ordinary.lykn",
        "(  obj   :name   \"lykn\" )\n",
    );
    let path_arg = path.to_str().expect("fixture path is UTF-8");

    let preview = run(&["fmt", path_arg]);
    assert!(
        preview.status.success(),
        "{}",
        String::from_utf8_lossy(&preview.stderr)
    );
    assert_eq!(preview.stdout, b"(obj :name \"lykn\")\n");
    assert_eq!(fs::read(&path).unwrap(), b"(  obj   :name   \"lykn\" )\n");

    let unformatted = run(&["fmt", "--check", path_arg]);
    assert_eq!(unformatted.status.code(), Some(1));
    assert_eq!(fs::read(&path).unwrap(), b"(  obj   :name   \"lykn\" )\n");

    let combined = run(&["fmt", "--write", "--check", path_arg]);
    assert_eq!(combined.status.code(), Some(1));
    assert_eq!(fs::read(&path).unwrap(), b"(  obj   :name   \"lykn\" )\n");

    assert!(run(&["fmt", "--write", path_arg]).status.success());
    let once = fs::read(&path).unwrap();
    assert_eq!(once, b"(obj :name \"lykn\")\n");
    assert!(run(&["fmt", "--write", path_arg]).status.success());
    assert_eq!(fs::read(&path).unwrap(), once);
    assert!(run(&["fmt", "--check", path_arg]).status.success());
}

#[test]
fn formatter_preserves_both_exact_function_heads_at_a_fixed_point() {
    let temp = tempfile::tempdir().unwrap();
    let path = write_source(
        temp.path(),
        "signatures.lykn",
        "( bind  (:-> (:number) :number) f (fn (:number n) n))\n(bind (:function (:number) :number) g f)\n",
    );
    let arg = path.to_str().unwrap();
    assert!(run(&["fmt", "--write", arg]).status.success());
    let once = fs::read_to_string(&path).unwrap();
    assert!(once.contains("(:-> (:number) :number)"));
    assert!(once.contains("(:function (:number) :number)"));
    assert!(run(&["fmt", "--write", arg]).status.success());
    assert_eq!(fs::read_to_string(&path).unwrap(), once);
    assert!(run(&["fmt", "--check", arg]).status.success());
}

#[test]
fn formatter_cli_multi_file_and_unsupported_marker_are_safe() {
    let temp = tempfile::tempdir().expect("create formatter fixture");
    let first = write_source(temp.path(), "first.lykn", "(  first   value )\n");
    let second = write_source(temp.path(), "second.lykn", "(  second   value )\n");
    let first_arg = first.to_str().unwrap();
    let second_arg = second.to_str().unwrap();
    let multi = run(&["fmt", "--write", first_arg, second_arg]);
    assert!(
        multi.status.success(),
        "{}",
        String::from_utf8_lossy(&multi.stderr)
    );
    assert_eq!(fs::read(&first).unwrap(), b"(first value)\n");
    assert_eq!(fs::read(&second).unwrap(), b"(second value)\n");

    let block = write_source(temp.path(), "block.lykn", "# | block |#\n(bind valid 1)\n");
    let original = fs::read(&block).unwrap();
    let block_arg = block.to_str().unwrap();
    let failed = run(&["fmt", "--write", block_arg]);
    assert!(!failed.status.success());
    assert!(String::from_utf8_lossy(&failed.stderr).contains("#; or #|"));
    assert_eq!(fs::read(&block).unwrap(), original);

    let datum = write_source(temp.path(), "datum.lykn", "#; (ignored) value\n");
    let original = fs::read(&datum).unwrap();
    let failed = run(&["fmt", "--write", datum.to_str().unwrap()]);
    assert!(!failed.status.success());
    assert_eq!(fs::read(&datum).unwrap(), original);
}

#[test]
fn formatter_cli_accepts_markers_inside_strings_and_comments_and_rejects_bad_source() {
    let temp = tempfile::tempdir().expect("create formatter fixture");
    let valid = write_source(
        temp.path(),
        "false-positives.lykn",
        "(  value \"#; and #| text\" )\n; #; and #| are comment text\n",
    );
    let preview = run(&["fmt", valid.to_str().unwrap()]);
    assert!(
        preview.status.success(),
        "{}",
        String::from_utf8_lossy(&preview.stderr)
    );
    assert_eq!(
        preview.stdout,
        b"(value \"#; and #| text\")\n; #; and #| are comment text\n"
    );

    let long = write_source(temp.path(), "long.lykn", &format!("{LONG_FORM}\n"));
    let preview = run(&["fmt", long.to_str().unwrap()]);
    assert!(preview.status.success());
    let rendered = String::from_utf8(preview.stdout).unwrap();
    assert!(
        rendered.matches('\n').count() > 1,
        "long list should reflow: {rendered}"
    );
    assert!(rendered.contains("eighth-argument"));

    let malformed = write_source(temp.path(), "malformed.lykn", "( incomplete\n");
    let original = fs::read(&malformed).unwrap();
    let failed = run(&["fmt", "--write", malformed.to_str().unwrap()]);
    assert!(!failed.status.success());
    assert_eq!(fs::read(&malformed).unwrap(), original);
}

#[test]
fn formatter_cli_does_not_mix_newline_styles_when_reflowing() {
    let temp = tempfile::tempdir().expect("create formatter fixture");
    let source = format!("{LONG_FORM}\r\n(  short   value )\r\n");
    let path = write_source(temp.path(), "crlf.lykn", &source);
    let path_arg = path.to_str().unwrap();

    let preview = run(&["fmt", path_arg]);
    assert!(preview.status.success());
    let expected = format!("{LONG_FORM}\r\n(short value)\r\n");
    assert_eq!(preview.stdout, expected.as_bytes());
    assert!(
        preview
            .stdout
            .windows(2)
            .filter(|pair| pair[1] == b'\n')
            .all(|pair| pair[0] == b'\r')
    );

    let write = run(&["fmt", "--write", path_arg]);
    assert!(write.status.success());
    assert_eq!(fs::read(&path).unwrap(), expected.as_bytes());
    assert!(run(&["fmt", "--write", path_arg]).status.success());
    assert_eq!(fs::read(&path).unwrap(), expected.as_bytes());
    assert!(run(&["fmt", "--check", path_arg]).status.success());
}

#[test]
fn formatter_cli_retains_existing_mixed_line_terminators() {
    let temp = tempfile::tempdir().expect("create formatter fixture");
    let source = format!("{LONG_FORM}\r\n(  first   value )\n(  second   value )\n");
    let path = write_source(temp.path(), "mixed-eol.lykn", &source);
    let path_arg = path.to_str().unwrap();

    let preview = run(&["fmt", path_arg]);
    assert!(preview.status.success());
    let expected = format!("{LONG_FORM}\r\n(first value)\n(second value)\n");
    assert_eq!(preview.stdout, expected.as_bytes());
    assert_eq!(
        preview
            .stdout
            .windows(2)
            .filter(|pair| pair == &&b"\r\n"[..])
            .count(),
        1
    );
    assert_eq!(
        preview.stdout.iter().filter(|byte| **byte == b'\n').count(),
        3
    );
    assert!(run(&["fmt", "--write", path_arg]).status.success());
    assert_eq!(fs::read(&path).unwrap(), expected.as_bytes());
    assert!(run(&["fmt", "--check", path_arg]).status.success());
}

#[test]
fn formatter_cli_width_option_controls_reflow_and_display_columns() {
    let temp = tempfile::tempdir().expect("create formatter fixture");
    let help = run(&["fmt", "--help"]);
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("--line-width <N>"));
    let path = write_source(temp.path(), "width.lykn", &format!("{WIDTH_FORM}\n"));
    let path_arg = path.to_str().unwrap();

    for width in ["60", "88", "100"] {
        let output = run(&["fmt", "--line-width", width, path_arg]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let rendered = String::from_utf8(output.stdout).unwrap();
        if width == "60" {
            assert!(rendered.matches('\n').count() > 1, "{rendered}");
        } else {
            assert_eq!(rendered, format!("{WIDTH_FORM}\n"));
        }
    }

    let indented = write_source(temp.path(), "indent.lykn", "  (a b c)\n");
    let indented_arg = indented.to_str().unwrap();
    assert_eq!(
        run(&["fmt", "--line-width", "9", indented_arg]).stdout,
        b"  (a b c)\n"
    );
    assert!(
        String::from_utf8(run(&["fmt", "--line-width", "8", indented_arg]).stdout)
            .unwrap()
            .contains('\n')
    );

    let tabbed = write_source(temp.path(), "tab.lykn", "\t(a b)\n");
    assert_eq!(
        run(&["fmt", "--line-width", "13", tabbed.to_str().unwrap()]).stdout,
        b"\t(a b)\n"
    );
    assert!(
        String::from_utf8(run(&["fmt", "--line-width", "12", tabbed.to_str().unwrap()]).stdout)
            .unwrap()
            .contains('\n')
    );

    let unicode = write_source(temp.path(), "unicode.lykn", "(界 e\u{0301})\n");
    assert_eq!(
        run(&["fmt", "--line-width", "6", unicode.to_str().unwrap()]).stdout,
        "(界 e\u{0301})\n".as_bytes()
    );
    assert!(
        String::from_utf8(run(&["fmt", "--line-width", "5", unicode.to_str().unwrap()]).stdout)
            .unwrap()
            .contains('\n')
    );

    let emoji = write_source(temp.path(), "emoji.lykn", "(\"👩‍💻\" a)\n");
    assert_eq!(
        run(&["fmt", "--line-width", "8", emoji.to_str().unwrap()]).stdout,
        "(\"👩‍💻\" a)\n".as_bytes()
    );
}

#[test]
fn formatter_cli_uses_nearest_project_width_and_cli_override() {
    let temp = tempfile::tempdir().expect("create formatter project");
    let root = temp.path();
    fs::write(root.join("project.json"), r#"{"fmt":{"lineWidth":100}}"#).unwrap();
    let nested = root.join("packages/app/src");
    fs::create_dir_all(&nested).unwrap();
    fs::write(
        root.join("packages/app/project.json"),
        r#"{"fmt":{"lineWidth":60}}"#,
    )
    .unwrap();
    fs::write(
        root.join("packages/app/project.local.json"),
        r#"{"fmt":{"lineWidth":1}}"#,
    )
    .unwrap();
    let path = write_source(&nested, "input.lykn", &format!("{WIDTH_FORM}\n"));
    let path_arg = path.to_str().unwrap();

    let nearest = run_in(&["fmt", path_arg], &nested);
    assert!(nearest.status.success());
    assert!(
        String::from_utf8(nearest.stdout)
            .unwrap()
            .matches('\n')
            .count()
            > 1
    );

    let override_width = run_in(&["fmt", "--line-width", "100", path_arg], &nested);
    assert!(override_width.status.success());
    assert_eq!(override_width.stdout, format!("{WIDTH_FORM}\n").as_bytes());
}

#[test]
fn formatter_cli_rejects_invalid_width_settings_before_write() {
    let temp = tempfile::tempdir().expect("create formatter project");
    let input = write_source(temp.path(), "guard.lykn", "(  keep   spaces )\n");
    let original = fs::read(&input).unwrap();
    let path_arg = input.to_str().unwrap();

    for (index, config) in [
        "{",
        r#"{"fmt":null}"#,
        r#"{"fmt":{"lineWidth":null}}"#,
        r#"{"fmt":{"lineWidth":0}}"#,
        r#"{"fmt":{"lineWidth":-1}}"#,
        r#"{"fmt":{"lineWidth":1.5}}"#,
        r#"{"fmt":{"lineWidth":"80"}}"#,
        r#"{"fmt":{"lineWidth":18446744073709551616}}"#,
    ]
    .into_iter()
    .enumerate()
    {
        fs::write(temp.path().join("project.json"), config).unwrap();
        let failed = run_in(&["fmt", "--write", path_arg], temp.path());
        assert!(
            !failed.status.success(),
            "config case {index} unexpectedly passed"
        );
        assert_eq!(
            fs::read(&input).unwrap(),
            original,
            "config case {index} wrote input"
        );
    }

    let cli_override = run_in(
        &["fmt", "--line-width", "88", "--write", path_arg],
        temp.path(),
    );
    assert!(
        cli_override.status.success(),
        "CLI override must bypass invalid config"
    );
    assert_ne!(fs::read(&input).unwrap(), original);

    fs::write(&input, &original).unwrap();
    let invalid_flag = run_in(
        &["fmt", "--line-width", "0", "--write", path_arg],
        temp.path(),
    );
    assert!(!invalid_flag.status.success());
    assert_eq!(fs::read(&input).unwrap(), original);
}

#[test]
fn formatter_cli_reformats_issue_and_inline_async_heads() {
    let temp = tempfile::tempdir().expect("create formatter fixture");
    let issue = write_source(
        temp.path(),
        "issue.lykn",
        "(func\n  json-response\n  :args\n    (:any data :number status)\n  :returns\n    :any\n  :body\n    (return data))\n",
    );
    let result = run(&["fmt", issue.to_str().unwrap()]);
    assert!(result.status.success());
    assert_eq!(
        result.stdout,
        b"(func json-response\n  :args (:any data :number status)\n  :returns :any\n  :body (return data))\n"
    );

    let asynchronous = write_source(
        temp.path(),
        "async.lykn",
        "(async (func load :args (:string url) :returns :string :body (read url)))\n",
    );
    let result = run(&["fmt", asynchronous.to_str().unwrap()]);
    assert!(result.status.success());
    assert_eq!(
        result.stdout,
        b"(async\n  (func load\n    :args (:string url)\n    :returns :string\n    :body (read url)))\n"
    );
}

#[test]
fn formatter_cli_aligns_multiline_data_with_the_binding_name() {
    let temp = tempfile::tempdir().expect("create formatter fixture");
    let source = r#"(bind quotes #a(
  "A proper Lisp."
  "café"
  #16rFF))
(bind :object settings #o(
  (host "localhost")
  (port 8080)))
(bind short #a(1 2))
(bind scalar 42)
(bind
  group-a #a(1 2)
  group-b #o((ok true)))
"#;
    let expected = r#"(bind quotes
      #a("A proper Lisp."
         "café"
         #16rFF))
(bind :object settings
              #o((host "localhost")
                 (port 8080)))
(bind short #a(1 2))
(bind scalar 42)
(bind
  group-a #a(1 2)
  group-b #o((ok true)))
"#;
    let path = write_source(temp.path(), "bindings.lykn", source);
    let path = path.to_str().unwrap();
    let result = run(&["fmt", "--line-width", "88", "--write", path]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(fs::read_to_string(path).unwrap(), expected);
    assert!(
        run(&["fmt", "--line-width", "88", "--check", path])
            .status
            .success()
    );
}

#[test]
fn formatter_cli_wraps_data_bindings_inside_a_parent() {
    let temp = tempfile::tempdir().expect("create formatter fixture");
    let source = "(outer\n  (bind data (obj :host \"localhost\" :port 8080 :debug true))\n  (bind numbers (array 11111 22222 33333 44444 55555 66666))\n)\n";
    let expected = "(outer\n  (bind data\n        (obj :host \"localhost\"\n             :port 8080\n             :debug true))\n  (bind numbers\n        (array 11111\n               22222\n               33333\n               44444\n               55555\n               66666))\n)\n";
    let path = write_source(temp.path(), "nested-bindings.lykn", source);
    let path = path.to_str().unwrap();
    let result = run(&["fmt", "--line-width", "32", "--write", path]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(fs::read_to_string(path).unwrap(), expected);
    assert!(
        run(&["fmt", "--line-width", "32", "--check", path])
            .status
            .success()
    );
}

#[test]
fn formatter_cli_keeps_pairs_and_closers_attached_at_narrow_widths() {
    let temp = tempfile::tempdir().expect("create formatter fixture");
    let object = write_source(
        temp.path(),
        "object.lykn",
        "(obj :name \"Ada\" :age 42 :active true :country \"Finland\")\n",
    );
    let object_output = run(&["fmt", "--line-width", "24", object.to_str().unwrap()]);
    assert!(object_output.status.success());
    assert_eq!(
        object_output.stdout,
        b"(obj\n  :name \"Ada\"\n  :age 42\n  :active true\n  :country \"Finland\")\n"
    );

    let args = write_source(
        temp.path(),
        "args.lykn",
        "(func pair-test :args (:string first :number count :boolean enabled) :returns :any :body (build first count enabled))\n",
    );
    let args_output = run(&["fmt", "--line-width", "32", args.to_str().unwrap()]);
    assert!(args_output.status.success());
    let args_rendered = String::from_utf8(args_output.stdout).unwrap();
    assert!(args_rendered.contains(":string first"), "{args_rendered}");
    assert!(args_rendered.contains(":number count"), "{args_rendered}");
    assert!(
        args_rendered.contains(":boolean enabled"),
        "{args_rendered}"
    );

    let nested = write_source(
        temp.path(),
        "nested.lykn",
        "(outer\n  (inner first-argument second-argument third-argument fourth-argument fifth-argument sixth-argument)\n)\n",
    );
    let nested_output = run(&["fmt", "--line-width", "28", nested.to_str().unwrap()]);
    assert!(nested_output.status.success());
    let nested_rendered = String::from_utf8(nested_output.stdout).unwrap();
    assert!(
        nested_rendered.ends_with("\n)\n"),
        "the authored parent boundary should remain separate: {nested_rendered}"
    );
    assert!(
        run(&[
            "fmt",
            "--line-width",
            "28",
            "--write",
            nested.to_str().unwrap()
        ])
        .status
        .success()
    );
    let once = fs::read(&nested).unwrap();
    assert!(
        run(&[
            "fmt",
            "--line-width",
            "28",
            "--write",
            nested.to_str().unwrap()
        ])
        .status
        .success()
    );
    assert_eq!(fs::read(&nested).unwrap(), once);

    let literal = write_source(
        temp.path(),
        "literal.lykn",
        "(call \"This is an indivisible literal that exceeds the narrow width\")\n",
    );
    let literal_output = run(&["fmt", "--line-width", "20", literal.to_str().unwrap()]);
    assert!(literal_output.status.success());
    assert_eq!(
        literal_output.stdout,
        b"(call\n  \"This is an indivisible literal that exceeds the narrow width\")\n"
    );
}

#[test]
fn formatter_cli_handles_short_functions_and_overwide_pairs() {
    let temp = tempfile::tempdir().expect("create formatter fixture");
    let singleton = write_source(temp.path(), "singleton.lykn", "(func)\n");
    let singleton_output = run(&["fmt", singleton.to_str().unwrap()]);
    assert!(
        singleton_output.status.success(),
        "{}",
        String::from_utf8_lossy(&singleton_output.stderr)
    );
    assert_eq!(singleton_output.stdout, b"(func)\n");

    let short = write_source(
        temp.path(),
        "short-func.lykn",
        "(func greet :body (return \"hi\"))\n",
    );
    let short_output = run(&["fmt", short.to_str().unwrap()]);
    assert!(short_output.status.success());
    assert_eq!(short_output.stdout, b"(func greet :body (return \"hi\"))\n");

    let pairs = write_source(
        temp.path(),
        "pairs.lykn",
        "(obj :description \"This literal cannot fit beside its key\" :next 2)\n",
    );
    let pair_output = run(&["fmt", "--line-width", "24", pairs.to_str().unwrap()]);
    assert!(
        pair_output.status.success(),
        "{}",
        String::from_utf8_lossy(&pair_output.stderr)
    );
    assert_eq!(
        pair_output.stdout,
        b"(obj\n  :description\n  \"This literal cannot fit beside its key\"\n  :next 2)\n"
    );
}

#[test]
fn formatter_cli_preserves_parent_boundaries_and_reflows_from_real_columns() {
    let temp = tempfile::tempdir().expect("create formatter fixture");

    let close = write_source(temp.path(), "close.lykn", "(outer (inner aa bb))\n");
    let close_output = run(&["fmt", "--line-width", "15", close.to_str().unwrap()]);
    assert!(close_output.status.success());
    let close_text = String::from_utf8(close_output.stdout).unwrap();
    assert!(
        close_text.lines().all(|line| line.chars().count() <= 15),
        "a parent closer must be included in width accounting: {close_text:?}"
    );

    let parent = write_source(
        temp.path(),
        "parent.lykn",
        "(outer\n  (inner short-item)\n  (call first-argument second-argument third-argument fourth-argument fifth-argument sixth-argument seventh-argument eighth-argument)\n)\n",
    );
    let parent_output = run(&["fmt", "--line-width", "48", parent.to_str().unwrap()]);
    assert!(parent_output.status.success());
    let parent_rendered = String::from_utf8(parent_output.stdout).unwrap();
    assert!(parent_rendered.ends_with("\n)\n"), "{parent_rendered}");
    assert!(
        run(&[
            "fmt",
            "--line-width",
            "48",
            "--write",
            parent.to_str().unwrap()
        ])
        .status
        .success()
    );
    let once = fs::read(&parent).unwrap();
    assert!(
        run(&[
            "fmt",
            "--line-width",
            "48",
            "--write",
            parent.to_str().unwrap()
        ])
        .status
        .success()
    );
    assert_eq!(fs::read(&parent).unwrap(), once);

    let object = write_source(
        temp.path(),
        "nested-object.lykn",
        "(obj :outer (obj :name \"weather\" :department \"meteorology\" :active true) :value 2)\n",
    );
    let object_output = run(&["fmt", "--line-width", "48", object.to_str().unwrap()]);
    assert!(object_output.status.success());
    let object_rendered = String::from_utf8(object_output.stdout).unwrap();
    assert!(
        object_rendered.contains("\n  (obj\n    :name"),
        "{object_rendered}"
    );
    assert!(
        !object_rendered.contains("\n           :name"),
        "{object_rendered}"
    );

    let function = write_source(
        temp.path(),
        "function-body.lykn",
        "(func f :body (call first-argument second-argument third-argument fourth-argument fifth-argument))\n",
    );
    let function_output = run(&["fmt", "--line-width", "40", function.to_str().unwrap()]);
    assert!(function_output.status.success());
    let function_rendered = String::from_utf8(function_output.stdout).unwrap();
    assert!(
        function_rendered.contains("  :body\n    (call\n      first-argument"),
        "{function_rendered}"
    );

    let nested_func = write_source(
        temp.path(),
        "nested-func.lykn",
        "(outer\n  (func\n    nested-func\n    :args\n      (:string s)\n    :returns\n      :string\n    :body\n      (return s))\n  (short value))\n",
    );
    let nested_func_output = run(&["fmt", nested_func.to_str().unwrap()]);
    assert!(nested_func_output.status.success());
    let nested_func_rendered = String::from_utf8(nested_func_output.stdout).unwrap();
    assert!(
        nested_func_rendered.contains("(func nested-func\n    :args (:string s)"),
        "{nested_func_rendered}"
    );

    let fitting_parent = write_source(
        temp.path(),
        "fitting-parent.lykn",
        "(outer\n  (func\n    f\n    :body (return 1))\n)\n",
    );
    let fitting_parent_output = run(&["fmt", fitting_parent.to_str().unwrap()]);
    assert!(fitting_parent_output.status.success());
    let fitting_parent_rendered = String::from_utf8(fitting_parent_output.stdout).unwrap();
    assert!(
        fitting_parent_rendered.starts_with("(outer\n  (func f\n"),
        "nested function correction should keep the authored parent break: {fitting_parent_rendered}"
    );
    assert!(fitting_parent_rendered.ends_with("\n)\n"));

    let short_function = write_source(
        temp.path(),
        "closer-func.lykn",
        "(func f :body (foo a b))\n",
    );
    let short_function_output = run(&[
        "fmt",
        "--line-width",
        "17",
        short_function.to_str().unwrap(),
    ]);
    assert!(short_function_output.status.success());
    assert!(
        String::from_utf8(short_function_output.stdout)
            .unwrap()
            .lines()
            .all(|line| line.chars().count() <= 17)
    );

    let short_async = write_source(
        temp.path(),
        "closer-async.lykn",
        "(async (func f :body (foo a b)))\n",
    );
    let short_async_output = run(&["fmt", "--line-width", "17", short_async.to_str().unwrap()]);
    assert!(short_async_output.status.success());
    let async_rendered = String::from_utf8(short_async_output.stdout).unwrap();
    assert!(
        async_rendered
            .lines()
            .all(|line| line.chars().count() <= 17),
        "async and function closers must be included in the width decision: {async_rendered}"
    );
}

#[test]
fn formatter_cli_check_accepts_all_pinned_default_width_sources() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("source repository root");
    let paths = PINNED_SOURCE_FILES
        .iter()
        .map(|name| format!("examples/surface/{name}.lykn"))
        .collect::<Vec<_>>();
    let mut command = Command::new(env!("CARGO_BIN_EXE_lykn"));
    command
        .arg("fmt")
        .arg("--check")
        .args(&paths)
        .current_dir(root);
    let result = command
        .output()
        .expect("run real formatter against pinned sources");
    assert!(
        result.status.success(),
        "pinned source check failed:\n{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn formatter_cli_is_a_fixed_point_for_all_pinned_sources_at_60_columns() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("source repository root");
    let temp = tempfile::tempdir().expect("create narrow-width fixture");

    for name in PINNED_SOURCE_FILES {
        let source = root.join(format!("examples/surface/{name}.lykn"));
        let first = Command::new(env!("CARGO_BIN_EXE_lykn"))
            .arg("fmt")
            .arg("--line-width")
            .arg("60")
            .arg(&source)
            .current_dir(&root)
            .output()
            .expect("run real formatter for first narrow pass");
        assert!(
            first.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&first.stderr)
        );

        let once_path = temp.path().join(format!("{name}.lykn"));
        fs::write(&once_path, &first.stdout).expect("write first formatter output");
        let second = Command::new(env!("CARGO_BIN_EXE_lykn"))
            .arg("fmt")
            .arg("--line-width")
            .arg("60")
            .arg(&once_path)
            .current_dir(&root)
            .output()
            .expect("run real formatter for second narrow pass");
        assert!(
            second.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&second.stderr)
        );
        assert_eq!(
            first.stdout, second.stdout,
            "{name} changed between 60-column formatting passes"
        );
    }
}

#[test]
fn formatter_cli_lays_out_grouped_mutations_at_default_and_narrow_widths() {
    let temp = tempfile::tempdir().expect("create grouped-mutation formatter fixture");
    let compact =
        "(multi-set! ((box:x 1) (box:y 2)))\n(multi-swap! ((counter inc 1) (index advance 2)))\n";
    let compact_path = write_source(temp.path(), "compact.lykn", compact);
    let compact_default = run(&["fmt", compact_path.to_str().unwrap()]);
    assert!(compact_default.status.success());
    assert_eq!(compact_default.stdout, compact.as_bytes());
    let compact_narrow = run(&["fmt", "--line-width", "30", compact_path.to_str().unwrap()]);
    assert!(compact_narrow.status.success());
    assert_eq!(
        compact_narrow.stdout,
        b"(multi-set!\n  ((box:x 1)\n   (box:y 2)))\n(multi-swap!\n  ((counter inc 1)\n   (index advance 2)))\n"
    );

    let source = r#"(multi-set! ((box:title (template "Title: " (render-title document section))) (box:body (render-body document section))))
(multi-swap! ((index (advance-index index consumed offset) extra-seed) (blocks (fn (:array items) (conj items (make-block document section))))))
(bind callback (fn () (multi-set! ((box:x (compute-x document)) (box:y (compute-y document))))))
"#;
    let path = write_source(temp.path(), "grouped.lykn", source);
    let path_arg = path.to_str().unwrap();

    let default = run(&["fmt", path_arg]);
    assert!(default.status.success());
    assert_eq!(
        default.stdout,
        b"(multi-set!\n  ((box:title (template \"Title: \" (render-title document section)))\n   (box:body (render-body document section))))\n(multi-swap!\n  ((index (advance-index index consumed offset) extra-seed)\n   (blocks (fn (:array items) (conj items (make-block document section))))))\n(bind\n  callback\n  (fn () (multi-set! ((box:x (compute-x document)) (box:y (compute-y document))))))\n"
    );

    let narrow = run(&["fmt", "--line-width", "45", path_arg]);
    assert!(narrow.status.success());
    assert_eq!(
        narrow.stdout,
        b"(multi-set!\n  ((box:title\n     (template\n       \"Title: \"\n       (render-title document section)))\n   (box:body\n     (render-body document section))))\n(multi-swap!\n  ((index\n     (advance-index index consumed offset)\n     extra-seed)\n   (blocks\n     (fn\n       (:array items)\n       (conj\n         items\n         (make-block document section))))))\n(bind\n  callback\n  (fn\n    ()\n    (multi-set!\n      ((box:x (compute-x document))\n       (box:y (compute-y document))))))\n"
    );
}

#[test]
fn formatter_cli_preserves_grouped_comments_and_unusual_operand_shapes() {
    let temp = tempfile::tempdir().expect("create grouped-mutation preservation fixture");
    let commented = "(multi-set! ((box:x 1) ; inline comment\n             ;; list comment\n             (box:y 2)))\n";
    let path = write_source(temp.path(), "commented.lykn", commented);
    let output = run(&["fmt", "--line-width", "30", path.to_str().unwrap()]);
    assert!(output.status.success());
    assert_eq!(output.stdout, commented.as_bytes());

    for malformed in [
        "(multi-set! ((box:x 1)) extra)\n",
        "(multi-swap! ((cell)))\n",
    ] {
        let path = write_source(temp.path(), "malformed.lykn", malformed);
        let output = run(&["fmt", path.to_str().unwrap()]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, malformed.as_bytes());
    }

    let quoted = "'(multi-set! ((box:x 1) (box:y 2)))\n";
    let path = write_source(temp.path(), "quoted.lykn", quoted);
    let output = run(&["fmt", "--line-width", "20", path.to_str().unwrap()]);
    assert!(output.status.success());
    assert_eq!(output.stdout, quoted.as_bytes());

    let macro_data = "(macro keep () '(multi-set! ((box:x 1) (box:y 2))))\n";
    let path = write_source(temp.path(), "macro-data.lykn", macro_data);
    let output = run(&["fmt", "--line-width", "20", path.to_str().unwrap()]);
    assert!(output.status.success());
    assert_eq!(
        output.stdout,
        b"(macro\n  keep\n  ()\n  '(multi-set! ((box:x 1) (box:y 2))))\n"
    );

    let invalid = "(multi-set! ((box:x 1))\n";
    let path = write_source(temp.path(), "invalid.lykn", invalid);
    let output = run(&["fmt", "--write", path.to_str().unwrap()]);
    assert!(!output.status.success());
    assert_eq!(fs::read(&path).unwrap(), invalid.as_bytes());
}

#[test]
fn formatter_cli_grouped_write_is_idempotent_and_runtime_preserving() {
    let temp = tempfile::tempdir().expect("create grouped-mutation runtime fixture");
    fs::write(temp.path().join("project.json"), "{}\n").unwrap();
    let source = r#"(bind box (obj :x 0 :y 0))
(bind counter (cell 1))
(multi-set! ((box:x (+ box:x 2)) (box:y (+ box:x 4))))
(multi-swap! ((counter (fn (:number n :number amount) (+ n amount)) 2) (counter (fn (:number n :number amount) (+ n amount)) 3)))
(console:log (JSON:stringify #a(box:x box:y (express counter))))
"#;
    let path = write_source(temp.path(), "runtime.lykn", source);
    let path_arg = path.to_str().unwrap();
    let before = run_in(&["run", path_arg], temp.path());
    assert!(
        before.status.success(),
        "{}",
        String::from_utf8_lossy(&before.stderr)
    );

    let original = fs::read(&path).unwrap();
    let check_unformatted = run(&["fmt", "--check", path_arg]);
    assert_eq!(check_unformatted.status.code(), Some(1));
    assert_eq!(fs::read(&path).unwrap(), original);

    let write = run(&["fmt", "--write", path_arg]);
    assert!(
        write.status.success(),
        "{}",
        String::from_utf8_lossy(&write.stderr)
    );
    let once = fs::read(&path).unwrap();
    let after = run_in(&["run", path_arg], temp.path());
    assert!(
        after.status.success(),
        "{}",
        String::from_utf8_lossy(&after.stderr)
    );
    assert_eq!(before.stdout, after.stdout);

    let second_write = run(&["fmt", "--write", path_arg]);
    assert!(second_write.status.success());
    assert_eq!(fs::read(&path).unwrap(), once);
    assert!(run(&["fmt", "--check", path_arg]).status.success());
}
