use std::fs;
use std::process::Command;

#[test]
fn nested_exact_type_syntax_is_checked_before_emission() {
    let temp = tempfile::tempdir().unwrap();
    let source_path = temp.path().join("signature.lykn");
    let output_path = temp.path().join("signature.js");
    for head in [":->", ":function"] {
        let valid =
            format!("(let (n 42) (bind ({head} (:number) :number) f (fn (:number x) x)) (f n))");
        fs::write(&source_path, valid).unwrap();
        for command in ["check", "compile"] {
            let result = Command::new(env!("CARGO_BIN_EXE_lykn"))
                .arg(command)
                .arg(&source_path)
                .output()
                .unwrap();
            assert!(result.status.success(), "{command}: {result:?}");
        }
        for bad in [
            format!("#a({head} (:number) :number)"),
            format!("({head} #a(:number) :number)"),
            format!("({head} (:number) #a(:Box :number))"),
            format!("({head} (number) :number)"),
            format!("({head} ((bad :number)) :number)"),
            format!("({head} (42) :number)"),
            format!("({head} (:number) 42)"),
            format!("({head} ((:function (:number) #a(:Box :number))) :number)"),
        ] {
            for source in [
                format!("(let (n 42) (bind {bad} f (fn (:number x) x)) (f n))"),
                format!("(let ({bad} f (fn (:number x) x)) (f 42))"),
                format!("(func f :args () :returns {bad} :body (fn (:number x) x))"),
            ] {
                fs::write(&source_path, &source).unwrap();
                for command in ["check", "compile"] {
                    let mut invocation = Command::new(env!("CARGO_BIN_EXE_lykn"));
                    invocation.arg(command).arg(&source_path);
                    if command == "compile" {
                        invocation.arg("-o").arg(&output_path);
                    }
                    let result = invocation.output().unwrap();
                    assert!(
                        !result.status.success(),
                        "{command} accepted {source}: {result:?}"
                    );
                    assert!(!output_path.exists(), "failed compilation wrote output");
                    assert!(
                        String::from_utf8_lossy(&result.stderr).contains("error"),
                        "missing diagnostic for {source}: {result:?}"
                    );
                }
            }
        }
        let quoted = format!("(quote #a({head} (:number) :number))");
        fs::write(&source_path, quoted).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_lykn"))
            .arg("check")
            .arg(&source_path)
            .output()
            .unwrap();
        assert!(result.status.success(), "quoted data rejected: {result:?}");
    }
    for source in [
        "(bind #a(a b) #a(40 2) total (+ a b)) (console:log total)",
        "(let (#a(a b) #a(40 2) total (+ a b)) (console:log total))",
        "(let ((array _ second) #a(1 2) :number n 42) n)",
        "(let ((array _) #a(1) (object _) (obj :_ 2) :number n 42) n)",
        "(let ((object (alias :value value)) (obj :value 42) other value) other)",
        "(let ((array (default x 42)) #a() other x) other)",
    ] {
        fs::write(&source_path, source).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_lykn"))
            .arg("check")
            .arg(&source_path)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "valid binding pattern rejected: {source}: {result:?}"
        );
    }
}
