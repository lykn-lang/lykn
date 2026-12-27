use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use tempfile::TempDir;

const DIAGNOSTIC: &str = ":void is only supported in :returns";

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_lykn"))
}

fn execute(command: &mut Command) -> Output {
    command.output().expect("start Lykn CLI")
}

fn write_source(temp: &TempDir, source: &str) -> PathBuf {
    let path = temp.path().join("input.lykn");
    fs::write(&path, source).expect("write Lykn test source");
    path
}

fn assert_rejected_in_all_compile_modes(source: &str) {
    let temp = TempDir::new().expect("create void annotation fixture");
    let source_path = write_source(&temp, source);

    let check = execute(
        cli()
            .current_dir(temp.path())
            .arg("check")
            .arg(&source_path),
    );
    let check_stderr = String::from_utf8_lossy(&check.stderr);
    assert!(
        !check.status.success(),
        "check accepted {source}: {check_stderr}"
    );
    assert!(
        check_stderr.contains(DIAGNOSTIC),
        "check missed {DIAGNOSTIC}: {check_stderr}"
    );
    assert!(
        !check_stderr.contains("suggestion"),
        "unexpected suggestion: {check_stderr}"
    );

    for strip in [false, true] {
        let output_path = temp
            .path()
            .join(if strip { "stripped.js" } else { "normal.js" });
        let mut command = cli();
        command
            .current_dir(temp.path())
            .arg("compile")
            .arg(&source_path);
        if strip {
            command.arg("--strip-assertions");
        }
        let compile = execute(command.arg("-o").arg(&output_path));
        let stderr = String::from_utf8_lossy(&compile.stderr);
        assert!(
            !compile.status.success(),
            "compile strip={strip} accepted {source}: {stderr}"
        );
        assert!(
            stderr.contains(DIAGNOSTIC),
            "compile strip={strip} missed {DIAGNOSTIC}: {stderr}"
        );
        assert!(
            !output_path.exists(),
            "rejected compile wrote {}",
            output_path.display()
        );
    }
}

#[test]
fn value_annotations_reject_void_in_direct_and_nested_source_roles() {
    let invalid = [
        "(bind foreign (obj :tag \"foreign\")) (bind :void value foreign)",
        "(bind foreign (obj :tag \"foreign\")) (bind first 1 :void second foreign)",
        "(func outer :args () :body (bind :void value foreign))",
        "(func outer :args () :body (let (:void value foreign) value))",
        "(func outer :args () :body (type Result :constructors ((Some :void value) None)))",
        "(func takes :args (:void value) :body value)",
        "(func takes-default :args ((default :void value foreign)) :body value)",
        "(func takes-rest :args ((rest :void values)) :body values)",
        "(func takes-object :args ((object :void value)) :body value)",
        "(func takes-array :args ((array :void value)) :body value)",
        "(func takes-alias :args ((object (alias :void inner (object :number value)))) :body value)",
        "(func takes-array-alias :args ((array (object (alias :void inner (object :number value))))) :body value)",
        "(type Result :constructors ((Some :void value) None))",
        "(genfunc values :args () :yields :void :body (yield 1))",
        "(genfn () :yields :void (yield 1))",
    ];
    for source in invalid {
        assert_rejected_in_all_compile_modes(source);
    }
}

#[test]
fn void_policy_preserves_shape_error_ownership_and_prior_validation_groups() {
    let temp = TempDir::new().expect("create shape precedence fixture");
    let nested = write_source(
        &temp,
        "(func outer :args () :body (bind :void value foreign))",
    );
    let result = execute(cli().current_dir(temp.path()).arg("check").arg(&nested));
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(!result.status.success());
    assert!(
        stderr.contains("1:34: error: :void is only supported in :returns"),
        "{stderr}"
    );
    assert!(
        !stderr.contains("suggestion"),
        "unexpected suggestion: {stderr}"
    );

    let malformed = write_source(&temp, "(func f :args ((bind :void value foreign)) :body 1)");
    let result = execute(cli().current_dir(temp.path()).arg("check").arg(&malformed));
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(!result.status.success());
    assert!(
        stderr.contains("expected 'object', 'array', 'default', or 'rest'"),
        "{stderr}"
    );
    assert!(
        !stderr.contains(DIAGNOSTIC),
        "void policy took ownership of malformed header: {stderr}"
    );

    let competing = write_source(
        &temp,
        "(bind r ((express parts):join \"\")) (func outer :args () :body (bind :void value foreign))",
    );
    let result = execute(cli().current_dir(temp.path()).arg("check").arg(&competing));
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(!result.status.success());
    assert!(
        stderr.contains("method call on a parenthesized expression"),
        "{stderr}"
    );
    assert!(
        !stderr.contains(DIAGNOSTIC),
        "new policy displaced the established group: {stderr}"
    );
}

#[test]
fn macro_expanded_void_header_is_rejected_after_expansion() {
    assert_rejected_in_all_compile_modes(
        "(macro typed-sink (annotation) `(fn (,annotation value) value)) (bind sink (typed-sink :void))",
    );
}

#[test]
fn return_void_and_non_void_lookalikes_remain_valid() {
    let temp = TempDir::new().expect("create positive fixture");
    let source = write_source(
        &temp,
        concat!(
            "(type Void :constructors ((VoidValue :number value) Empty))\n",
            "(func accepts :args (:Void value) :body value)\n",
            "(func completes :args () :returns :void :body (return 42))\n",
            "(bind ignored (void 0))\n",
            "(bind property-data (obj :void 7))\n",
            "(macro typed-sink (annotation) `(fn (,annotation value) value))\n",
            "(func bind :args () :body 7)\n",
            "(bind result (bind :void value))\n",
        ),
    );

    let check = execute(cli().current_dir(temp.path()).arg("check").arg(&source));
    assert!(
        check.status.success(),
        "check stderr: {}",
        String::from_utf8_lossy(&check.stderr)
    );
    assert!(String::from_utf8_lossy(&check.stderr).contains("ok (8 top-level expressions)"));

    for strip in [false, true] {
        let output_path = temp.path().join(if strip {
            "positive-stripped.js"
        } else {
            "positive.js"
        });
        let mut command = cli();
        command.current_dir(temp.path()).arg("compile").arg(&source);
        if strip {
            command.arg("--strip-assertions");
        }
        let result = execute(command.arg("-o").arg(&output_path));
        assert!(
            result.status.success(),
            "compile strip={strip} stderr: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        let js = fs::read_to_string(output_path).expect("read compiled positive output");
        assert!(
            js.contains("return 42"),
            "explicit return disappeared: {js}"
        );
    }
}

#[test]
fn quoted_void_is_admission_data_but_bound_quote_arguments_are_executable() {
    let temp = TempDir::new().expect("create quote boundary fixture");
    let bare_quote = write_source(&temp, "(bind quoted (quote (fn (:void value) value)))");
    let result = execute(cli().current_dir(temp.path()).arg("check").arg(&bare_quote));
    assert!(
        result.status.success(),
        "unbound quote check stderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );

    let bound_quote = write_source(
        &temp,
        "(func quote :args (:any value) :body value) (func inspect :args () :body (quote (fn (:void value) value)))",
    );
    let result = execute(
        cli()
            .current_dir(temp.path())
            .arg("check")
            .arg(&bound_quote),
    );
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(!result.status.success());
    assert!(
        stderr.contains(DIAGNOSTIC),
        "bound quote did not visit its executable argument: {stderr}"
    );
}
