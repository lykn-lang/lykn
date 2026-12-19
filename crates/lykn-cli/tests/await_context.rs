use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lykn"))
        .args(args)
        .output()
        .expect("native CLI starts")
}

fn write_source(temp: &TempDir, name: &str, source: &str) -> String {
    let path = temp.path().join(format!("{name}.lykn"));
    std::fs::write(&path, source).expect("write source");
    path.to_str().expect("UTF-8 path").to_owned()
}

fn assert_rejected(source: &str, region: &str, form: &str) {
    let temp = TempDir::new().expect("temporary directory");
    let path = write_source(&temp, "probe", source);
    let destination = temp.path().join("output.js");
    let output = destination.to_str().expect("UTF-8 destination");
    for flags in [
        vec!["check", &path],
        vec!["compile", &path, "-o", output],
        vec!["compile", "--strip-assertions", &path, "-o", output],
        vec!["compile", "--kernel-json", &path, "-o", output],
        vec!["compile", "--no-strict", &path, "-o", output],
    ] {
        std::fs::write(&destination, "existing destination").expect("seed output");
        let result = cli(&flags);
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(
            !result.status.success(),
            "{flags:?} unexpectedly accepted {source}"
        );
        assert!(
            stderr.contains(form) && stderr.contains(region),
            "{flags:?} {source} expected {form} in {region}, got {stderr}"
        );
        assert_eq!(
            std::fs::read_to_string(&destination).expect("destination preserved"),
            "existing destination"
        );
        assert!(result.stdout.is_empty(), "{flags:?}: {:?}", result.stdout);
    }
}

#[test]
fn rejects_suspension_in_restricted_regions() {
    let cases = [
        (
            "(class C () (async (constructor () (await 41))))",
            "synchronous",
            "await",
        ),
        (
            "(class C () (async (get value () (return (await 41)))))",
            "synchronous",
            "await",
        ),
        (
            "(class C () (async (set value (x) (await x))))",
            "synchronous",
            "await",
        ),
        (
            "(func f :args () :body (await (Promise:resolve 1)))",
            "synchronous",
            "await",
        ),
        ("(bind f (fn () (await 1)))", "synchronous", "await"),
        ("(bind f (lambda () (await 1)))", "synchronous", "await"),
        ("(setTimeout (fn () (await 1)) 0)", "synchronous", "await"),
        (
            "(async (func outer :args () :body (func inner :args () :body (await 1)) (inner)))",
            "synchronous",
            "await",
        ),
        (
            "(macro wait-value () \u{0060}(await (Promise:resolve 41))) (func f :args () :body (wait-value))",
            "synchronous",
            "await",
        ),
        (
            "(genfunc f :args () :yields :number :body (yield (await 1)))",
            "synchronous",
            "await",
        ),
        (
            "(func f :args () :body (for-await-of item #a(1 2) (console:log item)))",
            "synchronous",
            "for-await-of",
        ),
        (
            "(kernel:function f () (return (await 1)))",
            "synchronous",
            "await",
        ),
        (
            "(func f :args () :body (kernel:await 1))",
            "synchronous",
            "await",
        ),
        (
            "(func f :args ((default :any x (await 1))) :body x)",
            "formal",
            "await",
        ),
        (
            "(async (func f :args ((default :any x (await 1))) :body x))",
            "formal",
            "await",
        ),
        ("(class C () (method () (await 1)))", "synchronous", "await"),
        ("(class C () (field value (await 1)))", "field", "await"),
        (
            "(class C () (static (field value (await 1))))",
            "field",
            "await",
        ),
        (
            "(class C () (constructor () (await 1)))",
            "synchronous",
            "await",
        ),
        (
            "(class C () (get value () (await 1)))",
            "synchronous",
            "await",
        ),
        (
            "(class C () (set value (x) (await 1)))",
            "synchronous",
            "await",
        ),
        (
            "(func f :args () :pre (await 1) :body 1)",
            "synchronous",
            "await",
        ),
        (
            "(func f :args () :post (await 1) :body 1)",
            "synchronous",
            "await",
        ),
    ];
    for (source, region, form) in cases {
        assert_rejected(source, region, form);
    }
}

#[test]
fn respects_kernel_admission_and_earlier_diagnostics() {
    let temp = TempDir::new().expect("temporary directory");
    for (name, source, expected) in [
        (
            "kernel-class",
            "(kernel:class C ())",
            "unknown kernel form 'class'",
        ),
        (
            "kernel-class-expr",
            "(kernel:class-expr ())",
            "unknown kernel form 'class-expr'",
        ),
        (
            "reserved-first",
            "(func default :args () :body (await 1))",
            "reserved word",
        ),
    ] {
        let path = write_source(&temp, name, source);
        let result = cli(&["check", &path]);
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(
            !result.status.success() && stderr.contains(expected),
            "{name}: {stderr}"
        );
    }
    let lax = temp.path().join("raw.lyk");
    std::fs::write(&lax, "(function f () (return (await 1)))").expect("write kernel");
    let result = cli(&["check", lax.to_str().expect("UTF-8 path")]);
    assert!(
        !result.status.success()
            && String::from_utf8_lossy(&result.stderr)
                .contains("await is not allowed in synchronous callable")
    );
    let quoted = write_source(&temp, "quote", "(func f :args () :body '(await 1))");
    assert!(cli(&["check", &quoted]).status.success());
    let kernel_await = write_source(&temp, "kernel-await", "(kernel:await 1)");
    assert!(cli(&["check", &kernel_await]).status.success());
}

#[test]
fn admits_executable_and_data_controls() {
    let cases = [
        ("(console:log (await (Promise:resolve 41)))", "41\n"),
        (
            "(async (func f :args () :body (await (Promise:resolve 41)))) (console:log (await (f)))",
            "41\n",
        ),
        (
            "(bind f (async (fn () (await 41)))) (console:log (await (f)))",
            "41\n",
        ),
        (
            "(bind f (async (lambda () (await 41)))) (console:log (await (f)))",
            "41\n",
        ),
        (
            "(func outer :args () :body (async (fn () (await 41)))) (bind f (outer)) (console:log (await (f)))",
            "41\n",
        ),
        (
            "(async (genfunc f :args () :yields :number :body (bind value (await 41)) (yield value))) (kernel:for-await-of x (f) (console:log x))",
            "41\n",
        ),
        (
            "(func f :args () :body (object (await 5))) (console:log (JSON:stringify (f)))",
            "{\"await\":5}\n",
        ),
        (
            "(func f :args () :pre true (await 1) :body 41) (console:log (f))",
            "41\n",
        ),
        (
            "(bind async (fn (:number x) (+ x 1))) (console:log (async 5))",
            "6\n",
        ),
        (
            "(async (func f :args ((default :function x (async (=> () (await 41))))) :body (await (x)))) (console:log (await (f)))",
            "41\n",
        ),
        (
            "(async (func f :args () :body (let (a (await 40) b (+ a 1)) (try b (finally (console:log \"done\")))))) (console:log (await (f)))",
            "done\n41\n",
        ),
        (
            "(async (func f :args () :pre true :post true :body (if true (await 41) 0))) (console:log (await (f)))",
            "41\n",
        ),
        (
            "(class C () (async (method () (return (await 41))))) (bind c (new C)) (console:log (await (c:method)))",
            "41\n",
        ),
    ];
    for (source, expected) in cases {
        let temp = TempDir::new().expect("temporary directory");
        let path = write_source(&temp, "positive", source);
        let destination = temp.path().join("output.js");
        let output = destination.to_str().expect("UTF-8 destination");
        for flags in [
            vec!["compile", &path, "-o", output],
            vec!["compile", "--strip-assertions", &path, "-o", output],
        ] {
            let result = cli(&flags);
            assert!(
                result.status.success(),
                "{source}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
            let run = Command::new("deno")
                .args([
                    "run",
                    "--no-config",
                    "--no-lock",
                    "--cached-only",
                    "--no-prompt",
                ])
                .arg(Path::new(output))
                .output()
                .expect("Deno starts");
            assert!(
                run.status.success(),
                "{source}: {}",
                String::from_utf8_lossy(&run.stderr)
            );
            assert_eq!(String::from_utf8_lossy(&run.stdout), expected, "{source}");
        }
    }
}

#[test]
fn computed_binding_keys_obey_their_execution_region() {
    // Exact independently reviewed counterexamples from S01 correction01.
    for (source, region) in [
        (
            include_str!("../../../test/fixtures/await-computed-key/computed-formal.lykn"),
            "formal",
        ),
        (
            include_str!("../../../test/fixtures/await-computed-key/bind-computed-sync.lykn"),
            "synchronous",
        ),
        (
            include_str!("../../../test/fixtures/await-computed-key/const-computed-sync.lykn"),
            "synchronous",
        ),
        (
            include_str!("../../../test/fixtures/await-computed-key/method-computed-formal.lykn"),
            "formal",
        ),
        (
            include_str!("../../../test/fixtures/await-computed-key/loop-computed-key.lykn"),
            "synchronous",
        ),
        (
            include_str!("../../../test/fixtures/await-computed-key/macro-computed-formal.lykn"),
            "formal",
        ),
        (
            "(macro wait-key () `(await \"answer\")) (func f :args () :body (bind (object (alias (computed (wait-key)) answer)) (object)) answer)",
            "synchronous",
        ),
        (
            "(macro wait-key () `(await \"answer\")) (bind f (async (kernel:=> ((object (alias (computed (wait-key)) answer))) answer)))",
            "formal",
        ),
    ] {
        assert_rejected(source, region, "await");
    }
    for (source, expected) in [
        (
            include_str!("../../../test/fixtures/await-computed-key/computed-bound-head.lykn"),
            "41\n",
        ),
        (
            include_str!(
                "../../../test/fixtures/await-computed-key/macro-computed-key-number.lykn"
            ),
            "41\n",
        ),
        (
            "(macro key () `41) (bind (object (alias (computed (key)) answer)) (object (41 42))) (console:log answer)",
            "42\n",
        ),
        (
            "(macro key () `41) (bind x 1 (object (alias (computed (key)) answer)) (object (41 41))) (console:log (+ x answer))",
            "42\n",
        ),
        (
            "(macro key () `41) (console:log (let ((object (alias (computed (key)) answer)) (object (41 41))) answer))",
            "41\n",
        ),
        (
            "(func f :args () :body (bind (object (alias await answer)) (object (await 41))) answer) (console:log (f))",
            "41\n",
        ),
        (
            "(async (func f :args () :body (bind (object (alias (computed (await (Promise:resolve \"answer\"))) answer)) (object (answer 41))) answer)) (console:log (await (f)))",
            "41\n",
        ),
    ] {
        let temp = TempDir::new().expect("temporary directory");
        let path = write_source(&temp, "positive-key", source);
        let destination = temp.path().join("output.js");
        let output = destination.to_str().expect("UTF-8 destination");
        for flags in [
            vec!["compile", &path, "-o", output],
            vec!["compile", "--strip-assertions", &path, "-o", output],
        ] {
            let result = cli(&flags);
            assert!(
                result.status.success(),
                "{source}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
            let run = Command::new("deno")
                .args([
                    "run",
                    "--no-config",
                    "--no-lock",
                    "--cached-only",
                    "--no-prompt",
                ])
                .arg(output)
                .output()
                .expect("Deno starts");
            assert!(
                run.status.success(),
                "{source}: {}",
                String::from_utf8_lossy(&run.stderr)
            );
            assert_eq!(String::from_utf8_lossy(&run.stdout), expected, "{source}");
        }
    }
}

#[test]
fn computed_key_rejection_preserves_workspace_outputs() {
    let temp = TempDir::new().expect("temporary directory");
    let package = temp.path().join("packages/probe");
    std::fs::create_dir_all(&package).expect("package directory");
    std::fs::write(
        temp.path().join("project.json"),
        r#"{"workspace":["./packages/probe"],"imports":{}}"#,
    )
    .expect("workspace config");
    std::fs::write(package.join("deno.json"), r#"{"name":"@example/await-probe","version":"0.0.0","exports":"./mod.lykn","lykn":{"kind":"runtime"}}"#)
        .expect("package config");
    std::fs::write(
        package.join("mod.lykn"),
        include_str!("../../../test/fixtures/await-computed-key/computed-formal.lykn"),
    )
    .expect("invalid source");
    let output = temp.path().join("target/lykn/build/probe/mod.js");
    std::fs::create_dir_all(output.parent().expect("parent")).expect("seed directory");
    std::fs::write(&output, "seeded").expect("seed build output");
    for command in ["build", "dist"] {
        let result = Command::new(env!("CARGO_BIN_EXE_lykn"))
            .arg(command)
            .current_dir(temp.path())
            .output()
            .expect("native CLI starts");
        assert!(
            !result.status.success(),
            "{command} accepted invalid source"
        );
        assert!(
            String::from_utf8_lossy(&result.stderr).contains("formal initializer"),
            "{command}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(
            std::fs::read_to_string(&output).expect("seed preserved"),
            "seeded"
        );
    }
}
