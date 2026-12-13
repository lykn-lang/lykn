use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use tempfile::TempDir;

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_lykn"))
}
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn output(command: &mut Command) -> Output {
    command.output().expect("start product command")
}

fn assert_keyword_collision_cell(head: &str, call_step: bool, ext: &str, strip: bool) {
    let temp = TempDir::new().expect("fresh collision source project");
    let null_safe = head.starts_with("some-");
    let index = if null_safe {
        "t__gensym0"
    } else {
        "result__gensym0"
    };
    let step = if call_step {
        format!("(:child[{index}])")
    } else {
        format!(":child[{index}]")
    };
    let source = if null_safe {
        format!(
            "(set-symbol! globalThis \"t__gensym0\" 0)\n(console:log ({head} (obj :child (array (fn () 7))) {step}))\n"
        )
    } else {
        format!(
            "(set-symbol! globalThis \"result__gensym0\" 0)\n(func pick :args () :returns :number :body ({head} (obj :child (array (fn () 7))) {step}))\n(console:log (pick))\n"
        )
    };
    let file = temp.path().join(format!("main.{ext}"));
    fs::write(&file, source).expect("write keyword collision Source");
    let js_path = temp.path().join("out.mjs");
    let mut compile = cli();
    compile.current_dir(temp.path()).arg("compile").arg(&file);
    if strip {
        compile.arg("--strip-assertions");
    }
    let compiled = output(compile.arg("-o").arg(&js_path));
    let js = fs::read_to_string(&js_path).expect("compiled keyword collision module");
    eprintln!(
        "NATIVE_KEYWORD_COMPILE head={head} call_step={call_step} ext={ext} strip={strip} status={:?} stdout={:?} stderr={:?} generated={js:?}",
        compiled.status.code(),
        String::from_utf8_lossy(&compiled.stdout),
        String::from_utf8_lossy(&compiled.stderr)
    );
    assert!(
        compiled.status.success(),
        "compile {head}/{call_step}/{ext}/{strip}: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    assert!(
        js.contains(&format!("child[{index}]")),
        "foreign computed member reference changed: {js}"
    );
    if null_safe {
        assert!(js.contains("const t__gensym1"), "{js}");
        assert!(!js.contains("const t__gensym0 ="), "{js}");
    } else if !strip {
        assert!(js.contains("const result__gensym1"), "{js}");
        assert!(!js.contains("const result__gensym0 ="), "{js}");
    }

    let runtime = output(
        Command::new("deno")
            .current_dir(root())
            .args([
                "run",
                "--no-config",
                "--no-remote",
                "--cached-only",
                "--no-npm",
                "--deny-net",
                "--no-prompt",
            ])
            .arg(&js_path),
    );
    eprintln!(
        "NATIVE_KEYWORD_RUNTIME head={head} call_step={call_step} ext={ext} strip={strip} status={:?} stdout={:?} stderr={:?}",
        runtime.status.code(),
        String::from_utf8_lossy(&runtime.stdout),
        String::from_utf8_lossy(&runtime.stderr)
    );
    assert!(
        runtime.status.success(),
        "runtime {head}/{call_step}/{ext}/{strip}: {}\n{js}",
        String::from_utf8_lossy(&runtime.stderr)
    );
    assert_eq!(runtime.stdout, b"7\n");
    assert!(runtime.stderr.is_empty());
}

fn compile_fixture(temp: &TempDir, source: &str, stem: &str) -> (PathBuf, String) {
    let file = temp.path().join(format!("{stem}.lykn"));
    fs::write(&file, source).expect("write focused Source fixture");
    let js_path = temp.path().join(format!("{stem}.mjs"));
    let compiled = output(
        cli()
            .current_dir(temp.path())
            .arg("compile")
            .arg(&file)
            .arg("-o")
            .arg(&js_path),
    );
    assert!(
        compiled.status.success(),
        "compile fixture: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let js = fs::read_to_string(&js_path).expect("compiled focused module");
    (js_path, js)
}

fn run_generated(path: &PathBuf) -> Output {
    output(
        Command::new("deno")
            .current_dir(root())
            .args([
                "run",
                "--no-config",
                "--no-remote",
                "--cached-only",
                "--no-npm",
                "--deny-net",
                "--no-prompt",
            ])
            .arg(path),
    )
}

#[test]
fn actual_lykn_lyk_check_compile_strip_and_kernel_json_compiler_consumer() {
    let temp = TempDir::new().expect("temporary source project");
    for ext in ["lykn", "lyk"] {
        let source = "(func collide :args (:number result__gensym0) :returns :number :body 7)\n(func pick\n (:args (:number args) :returns :number :body args)\n (:args (:string args) :returns :string :body args))\n(console:log (collide 99) (pick 7) (pick \"ok\"))\n(some-> (await (Promise:resolve await__gensym0.child)) (+ 1) (console:log))\n(some-> 7 (+ box[t__gensym0]) (console:log))\n(some-> (await (Promise:resolve await\\u005f\\u005fgensym0.child)) (+ 1) (console:log))";
        let file = temp.path().join(format!("main.{ext}"));
        fs::write(&file, source).unwrap();
        let checked = output(cli().current_dir(temp.path()).arg("check").arg(&file));
        eprintln!(
            "HYGIENE_CHECK ext={ext} status={:?} stdout={:?} stderr={:?}",
            checked.status.code(),
            String::from_utf8_lossy(&checked.stdout),
            String::from_utf8_lossy(&checked.stderr)
        );
        assert!(
            checked.status.success(),
            "{ext} check: {}",
            String::from_utf8_lossy(&checked.stderr)
        );
        for strip in [false, true] {
            let js_path = temp.path().join(format!("out-{strip}.mjs"));
            let mut compile = cli();
            compile.current_dir(temp.path()).arg("compile").arg(&file);
            if strip {
                compile.arg("--strip-assertions");
            }
            let compiled = output(compile.arg("-o").arg(&js_path));
            let js = fs::read_to_string(&js_path).unwrap_or_default();
            eprintln!(
                "HYGIENE_COMPILE ext={ext} strip={strip} status={:?} stderr={:?} generated={js:?}",
                compiled.status.code(),
                String::from_utf8_lossy(&compiled.stderr)
            );
            assert!(
                compiled.status.success(),
                "compile: {}",
                String::from_utf8_lossy(&compiled.stderr)
            );
            // The baseline fixture can legitimately produce an unused typed
            // parameter warning; it is neither a runtime failure nor a
            // reason to weaken the value oracle.
            let module = format!(
                "globalThis.await__gensym0 = {{child: 7}}; globalThis.t__gensym0 = 99; globalThis.box = {{99: 5, 7: 100}}; await import('file://{}')",
                js_path.display()
            );
            let runtime = output(Command::new("deno").current_dir(root()).args([
                "eval",
                "--config",
                "project.json",
                "--ext=js",
                &module,
            ]));
            eprintln!(
                "HYGIENE_FILE_RUNTIME ext={ext} strip={strip} status={:?} stdout={:?} stderr={:?}",
                runtime.status.code(),
                String::from_utf8_lossy(&runtime.stdout),
                String::from_utf8_lossy(&runtime.stderr)
            );
            assert!(
                runtime.status.success(),
                "runtime: {}\n{js}",
                String::from_utf8_lossy(&runtime.stderr)
            );
            assert_eq!(runtime.stdout, b"7 7 ok\n8\n12\n8\n");
            let mut json_command = cli();
            json_command
                .current_dir(temp.path())
                .arg("compile")
                .arg(&file);
            if strip {
                json_command.arg("--strip-assertions");
            }
            let json = output(json_command.arg("--kernel-json"));
            assert!(
                json.status.success(),
                "JSON compile: {}",
                String::from_utf8_lossy(&json.stderr)
            );
            let kernel_json = String::from_utf8(json.stdout).expect("CLI JSON is UTF-8");
            let encoded = serde_json::to_string(&kernel_json).unwrap();
            let script = format!(
                "import {{ compile }} from \"./packages/lang/compiler.js\";\nconst ast = JSON.parse({encoded});\nconst js = compile(ast);\nglobalThis.await__gensym0 = {{child: 7}}; globalThis.t__gensym0 = 99; globalThis.box = {{99: 5, 7: 100}};\nawait import(`data:text/javascript;base64,${{btoa(js)}}`);"
            );
            let consumed = output(Command::new("deno").current_dir(root()).args([
                "eval",
                "--config",
                "project.json",
                "--ext=js",
                &script,
            ]));
            eprintln!(
                "HYGIENE_JSON_CONSUMER ext={ext} strip={strip} status={:?} stdout={:?} stderr={:?}",
                consumed.status.code(),
                String::from_utf8_lossy(&consumed.stdout),
                String::from_utf8_lossy(&consumed.stderr)
            );
            assert!(
                consumed.status.success(),
                "actual JS compiler JSON consumer: {}",
                String::from_utf8_lossy(&consumed.stderr)
            );
            assert_eq!(consumed.stdout, b"7 7 ok\n8\n12\n8\n");
        }
    }
}

#[test]
fn actual_lyk_policy_and_test_preflight_use_exact_source_root_names() {
    let temp = TempDir::new_in(root()).expect("temporary project inside repository");
    let foreign = temp.path().join("foreign_test.lyk");
    fs::write(
        &foreign,
        "(const Reflect! (obj :apply 0))\n(kernel:= Reflect:apply 9)\n(console:log Reflect:apply)\n",
    )
        .expect("write foreign-root kernel fixture");

    let native_free = temp.path().join("native_free.lyk");
    fs::write(&native_free, "(kernel:= Reflect:apply 9)\n")
        .expect("write native free protected-root fixture");
    for command in ["check", "compile"] {
        let mut cli_command = cli();
        cli_command
            .current_dir(root())
            .arg(command)
            .arg(&native_free);
        if command == "compile" {
            cli_command.arg("-o").arg(temp.path().join("foreign.mjs"));
        }
        let result = output(&mut cli_command);
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(
            !result.status.success(),
            "{command} unexpectedly accepted: {stderr}"
        );
        assert!(stderr.contains("protected slot Reflect.apply"), "{stderr}");
    }

    // The native source policy must reject the exact free protected root even
    // though a differently spelled local has the same physical JS key. The
    // public test preflight below intentionally exercises its separate kernel
    // policy and runtime path on this identical fixture.
    let native_checked = output(cli().current_dir(root()).arg("check").arg(&foreign));
    let native_check_stderr = String::from_utf8_lossy(&native_checked.stderr);
    assert!(
        !native_checked.status.success(),
        "native check accepted the protected free root"
    );
    assert!(
        native_check_stderr.contains("protected slot Reflect.apply"),
        "{native_check_stderr}"
    );
    let foreign_js = temp.path().join("foreign-native.mjs");
    let native_compiled = output(
        cli()
            .current_dir(root())
            .arg("compile")
            .arg(&foreign)
            .arg("-o")
            .arg(&foreign_js),
    );
    let native_compile_stderr = String::from_utf8_lossy(&native_compiled.stderr);
    assert!(
        !native_compiled.status.success(),
        "native compile accepted the protected free root"
    );
    assert!(
        native_compile_stderr.contains("protected slot Reflect.apply"),
        "{native_compile_stderr}"
    );

    for (label, conditional) in [("bare-if", "if"), ("escaped-if", "kernel:if")] {
        let file = temp.path().join(format!("{label}.lyk"));
        fs::write(
            &file,
            format!(
                "(const someName true)\n(const some-name 41)\n({conditional} someName)\n(console:log \"after\" some-name)\n"
            ),
        )
        .expect("write one-operand kernel if fixture");
        let js_path = temp.path().join(format!("{label}.mjs"));
        let compiled = output(
            cli()
                .current_dir(root())
                .arg("compile")
                .arg(&file)
                .arg("-o")
                .arg(&js_path),
        );
        assert!(
            compiled.status.success(),
            "{label} compile: {}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        let runtime = run_generated(&js_path);
        assert!(
            runtime.status.success(),
            "{label} runtime: {}",
            String::from_utf8_lossy(&runtime.stderr)
        );
        assert_eq!(runtime.stdout, b"after 41\n");
    }

    let preflight = output(
        cli()
            .current_dir(root())
            .env("LYKN_BIN", root().join("target/release/lykn"))
            .arg("test")
            .arg("--compile-only")
            .arg("--out-dir")
            .arg(temp.path().join("test-output"))
            .arg(
                foreign
                    .strip_prefix(root())
                    .expect("test fixture under root"),
            ),
    );
    let stderr = String::from_utf8_lossy(&preflight.stderr);
    assert!(
        preflight.status.success(),
        "JS-backed syntax preflight rejected public-policy fixture: {stderr}"
    );
    let compiled_test = temp
        .path()
        .join("test-output")
        .join(foreign.strip_prefix(root()).unwrap())
        .with_extension("js");
    assert!(
        compiled_test.exists(),
        "missing {}",
        compiled_test.display()
    );
    let replay = output(
        cli()
            .current_dir(root())
            .env("LYKN_BIN", root().join("target/release/lykn"))
            .arg("test")
            .arg("--out-dir")
            .arg(temp.path().join("test-output"))
            .arg(foreign.strip_prefix(root()).unwrap()),
    );
    assert!(
        replay.status.success(),
        "normal JS-backed test replay after fresh compile: {}",
        String::from_utf8_lossy(&replay.stderr)
    );
    assert!(
        String::from_utf8_lossy(&replay.stdout)
            .lines()
            .any(|line| line.trim() == "9"),
        "normal object-backed JS test did not observe the assigned local property: {}",
        String::from_utf8_lossy(&replay.stdout)
    );

    let plain_kernel = temp.path().join("plain_kernel.lyk");
    fs::write(
        &plain_kernel,
        "(const some-name 41)\n(const someName 99)\n(function read-value () (return some-name))\n(console:log (read-value))\n",
    )
    .expect("write plain kernel callable fixture");
    let plain_output = temp.path().join("plain-kernel.mjs");
    let checked = output(cli().current_dir(root()).arg("check").arg(&plain_kernel));
    assert!(
        checked.status.success(),
        "plain kernel check: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let compiled = output(
        cli()
            .current_dir(root())
            .arg("compile")
            .arg(&plain_kernel)
            .arg("-o")
            .arg(&plain_output),
    );
    assert!(
        compiled.status.success(),
        "plain kernel compile: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let runtime = run_generated(&plain_output);
    assert!(
        runtime.status.success(),
        "plain kernel runtime: {}",
        String::from_utf8_lossy(&runtime.stderr)
    );
    assert_eq!(runtime.stdout, b"41\n");

    let bound = temp.path().join("bound_test.lyk");
    fs::write(&bound, "(const Reflect 1)\n(kernel:= Reflect:apply 9)\n")
        .expect("write exact-bound kernel fixture");
    for command in ["check", "compile"] {
        let mut cli_command = cli();
        cli_command.current_dir(root()).arg(command).arg(&bound);
        if command == "compile" {
            cli_command.arg("-o").arg(temp.path().join("bound.mjs"));
        }
        let result = output(&mut cli_command);
        assert!(
            result.status.success(),
            "{command} rejected exact local root: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
}

#[test]
fn actual_package_build_keeps_source_exports_and_overloaded_calls() {
    let temp = TempDir::new().expect("temporary package project");
    let package = temp.path().join("packages/hygiene");
    fs::create_dir_all(&package).expect("create package source");
    fs::write(
        temp.path().join("project.json"),
        r#"{"workspace":["./packages/hygiene"],"imports":{}}"#,
    )
    .unwrap();
    fs::write(package.join("deno.json"), r#"{"name":"@fixture/hygiene","version":"0.0.1","exports":"./mod.js","lykn":{"kind":"runtime","emitDts":true}}"#).unwrap();
    fs::write(package.join("mod.lykn"), "(func pick (:args (:number args) :returns :number :body args) (:args (:string args) :returns :string :body args))\n(exports pick)\n").unwrap();
    let built = output(cli().current_dir(temp.path()).arg("build"));
    eprintln!(
        "HYGIENE_PACKAGE_BUILD status={:?} stdout={:?} stderr={:?}",
        built.status.code(),
        String::from_utf8_lossy(&built.stdout),
        String::from_utf8_lossy(&built.stderr)
    );
    assert!(
        built.status.success(),
        "build: {}",
        String::from_utf8_lossy(&built.stderr)
    );
    let js_path = temp.path().join("target/lykn/build/hygiene/mod.js");
    let dts_path = temp.path().join("target/lykn/build/hygiene/mod.d.ts");
    let js = fs::read_to_string(&js_path).expect("built JavaScript");
    let dts = fs::read_to_string(&dts_path).expect("built declarations");
    assert_eq!(
        dts.matches("args: number").count(),
        1,
        "number overload keeps its source argument: {dts}"
    );
    assert_eq!(
        dts.matches("args: string").count(),
        1,
        "string overload keeps its source argument: {dts}"
    );
    assert!(
        !dts.contains("args__gensym"),
        "private dispatch storage is not public: {dts}"
    );
    assert!(
        !js.contains("export {args__gensym"),
        "generated local is not an export: {js}"
    );
    let runner = temp.path().join("consume.mjs");
    fs::write(&runner, "const api = await import(\"./target/lykn/build/hygiene/mod.js\");\nconsole.log(Object.keys(api).sort().join(\",\"));\nconsole.log(api.pick(7), api.pick(\"ok\"));\n").unwrap();
    let runtime = output(
        Command::new("deno")
            .current_dir(temp.path())
            .args([
                "run",
                "--no-config",
                "--no-remote",
                "--cached-only",
                "--no-npm",
                "--deny-net",
                "--no-prompt",
            ])
            .arg(runner),
    );
    eprintln!(
        "HYGIENE_PACKAGE_RUNTIME status={:?} stdout={:?} stderr={:?}",
        runtime.status.code(),
        String::from_utf8_lossy(&runtime.stdout),
        String::from_utf8_lossy(&runtime.stderr)
    );
    assert!(
        runtime.status.success(),
        "package runtime: {}\n{js}",
        String::from_utf8_lossy(&runtime.stderr)
    );
    assert_eq!(runtime.stdout, b"pick\n7 ok\n");
}

#[test]
fn native_keyword_steps_avoid_enclosing_generated_names_in_32_fresh_cells() {
    for head in ["->", "->>", "some->", "some->>"] {
        for call_step in [false, true] {
            for ext in ["lykn", "lyk"] {
                for strip in [false, true] {
                    assert_keyword_collision_cell(head, call_step, ext, strip);
                }
            }
        }
    }
}

#[test]
fn escaped_keyword_alias_and_ordinary_atom_read_remain_live() {
    let temp = TempDir::new().expect("escaped keyword source project");
    let (escaped_path, escaped_js) = compile_fixture(
        &temp,
        "(set-symbol! globalThis \"t__gensym0\" 0)\n(console:log (some-> (obj :child (array (fn () 7))) :child[t\\u005f\\u005fgensym0]))\n",
        "escaped-keyword",
    );
    assert!(
        escaped_js.contains(r"child[t\u005f\u005fgensym0]"),
        "{escaped_js}"
    );
    assert!(escaped_js.contains("const t__gensym1"), "{escaped_js}");
    assert!(!escaped_js.contains("const t__gensym0 ="), "{escaped_js}");
    let escaped_runtime = run_generated(&escaped_path);
    assert!(escaped_runtime.status.success());
    assert_eq!(escaped_runtime.stdout, b"7\n");
    assert!(escaped_runtime.stderr.is_empty());

    let atom_temp = TempDir::new().expect("ordinary atom source project");
    let (atom_path, atom_js) = compile_fixture(
        &atom_temp,
        "(set-symbol! globalThis \"t__gensym0\" 7)\n(bind observed-index t__gensym0)\n(console:log observed-index)\n",
        "ordinary-atom",
    );
    assert!(atom_js.contains("t__gensym0"), "{atom_js}");
    let atom_runtime = run_generated(&atom_path);
    assert!(atom_runtime.status.success());
    assert_eq!(atom_runtime.stdout, b"7\n");
    assert!(atom_runtime.stderr.is_empty());
}

#[test]
fn opaque_member_reads_diagnose_required_rename_and_keep_structural_controls() {
    let ambiguous_temp = TempDir::new().expect("opaque member source project");
    let ambiguous_file = ambiguous_temp.path().join("opaque.lykn");
    fs::write(
        &ambiguous_file,
        "(bind box (array 41 7))\n(set-symbol! globalThis \"someName\" 1)\n(func read-box :args (:number some-name) :returns :array :body (array someName box[someName|0]))\n(console:log (read-box 0))\n",
    )
    .expect("write opaque member fixture");
    let output_path = ambiguous_temp.path().join("opaque.mjs");
    let rejected = output(
        cli()
            .current_dir(ambiguous_temp.path())
            .arg("compile")
            .arg(&ambiguous_file)
            .arg("-o")
            .arg(&output_path),
    );
    let stderr = String::from_utf8_lossy(&rejected.stderr);
    assert!(!rejected.status.success(), "{stderr}");
    assert!(stderr.contains("opaque JavaScript reference"), "{stderr}");
    assert!(stderr.contains("structural `get`"), "{stderr}");
    assert!(
        stderr.contains("3:"),
        "diagnostic should point into the source: {stderr}"
    );
    assert!(
        !output_path.exists(),
        "blocked compile must not write an artifact"
    );

    let explicit_temp = TempDir::new().expect("structural member project");
    let (explicit_path, _) = compile_fixture(
        &explicit_temp,
        "(bind box (array 41 7))\n(set-symbol! globalThis \"someName\" 1)\n(func read-box :args (:number some-name) :returns :string :body (JSON:stringify (array someName (get box some-name))))\n(console:log (read-box 0))\n",
        "explicit-member",
    );
    let explicit_runtime = run_generated(&explicit_path);
    assert!(
        explicit_runtime.status.success(),
        "{}",
        String::from_utf8_lossy(&explicit_runtime.stderr)
    );
    assert_eq!(explicit_runtime.stdout, b"[1,41]\n");

    let quoted_temp = TempDir::new().expect("quoted bracket-key project");
    let (quoted_path, _) = compile_fixture(
        &quoted_temp,
        "(bind box (object (:someName 33)))\n(set-symbol! globalThis \"someName\" 1)\n(func read-box :args (:number some-name) :returns :string :body (JSON:stringify (array someName some-name box[\"someName\"])))\n(console:log (read-box 0))\n",
        "quoted-member",
    );
    let quoted_runtime = run_generated(&quoted_path);
    assert!(
        quoted_runtime.status.success(),
        "{}",
        String::from_utf8_lossy(&quoted_runtime.stderr)
    );
    assert_eq!(quoted_runtime.stdout, b"[1,0,33]\n");
}

#[test]
fn native_threading_preserves_null_order_and_once_only_effects() {
    let null_temp = TempDir::new().expect("null-safe Source project");
    let (null_path, _) = compile_fixture(
        &null_temp,
        "(bind effect-count (cell 0))\n(func effect :args () :returns :number :body (swap! effect-count (fn (:number n) (+ n 1))))\n(console:log (some-> null (:child (effect))))\n(console:log (express effect-count))\n",
        "null-short-circuit",
    );
    let null_runtime = run_generated(&null_path);
    assert!(null_runtime.status.success());
    assert_eq!(null_runtime.stdout, b"null\n0\n");
    assert!(null_runtime.stderr.is_empty());

    let order_temp = TempDir::new().expect("thread-order Source project");
    let (order_path, _) = compile_fixture(
        &order_temp,
        "(console:log (-> 7 (- 100)) (->> 7 (- 100)))\n",
        "thread-order",
    );
    let order_runtime = run_generated(&order_path);
    assert!(order_runtime.status.success());
    assert_eq!(order_runtime.stdout, b"-93 93\n");
    assert!(order_runtime.stderr.is_empty());

    let effects_temp = TempDir::new().expect("keyword effect Source project");
    let (effects_path, _) = compile_fixture(
        &effects_temp,
        "(set-symbol! globalThis \"trace\" \"\")\n(func get-receiver :args () :returns :object :body (do (set-symbol! globalThis \"trace\" (+ globalThis:trace \"receiver,\")) (obj :child (fn (:number value) value))))\n(func get-argument :args () :returns :number :body (do (set-symbol! globalThis \"trace\" (+ globalThis:trace \"argument,\")) 3))\n(console:log (-> (get-receiver) (:child (get-argument))))\n(console:log globalThis:trace)\n",
        "keyword-once-only-effects",
    );
    let effects_runtime = run_generated(&effects_path);
    assert!(
        effects_runtime.status.success(),
        "{}",
        String::from_utf8_lossy(&effects_runtime.stderr)
    );
    assert_eq!(effects_runtime.stdout, b"3\nreceiver,argument,\n");
    assert!(effects_runtime.stderr.is_empty());
}

#[test]
fn native_kernel_json_keyword_collision_reaches_actual_public_compiler() {
    let temp = TempDir::new().expect("kernel JSON Source project");
    let file = temp.path().join("kernel-json.lykn");
    fs::write(
        &file,
        "(set-symbol! globalThis \"t__gensym0\" 0)\n(console:log (some-> (obj :child (array (fn () 7))) :child[t__gensym0]))\n",
    )
    .expect("write kernel JSON Source");
    let json = output(
        cli()
            .current_dir(temp.path())
            .arg("compile")
            .arg(&file)
            .arg("--kernel-json"),
    );
    assert!(
        json.status.success(),
        "kernel JSON compile: {}",
        String::from_utf8_lossy(&json.stderr)
    );
    let kernel_json = String::from_utf8(json.stdout).expect("CLI kernel JSON is UTF-8");
    let encoded = serde_json::to_string(&kernel_json).expect("serialize JSON for static client");
    let script = format!(
        "import {{ compile }} from \"./packages/lang/compiler.js\";\nconst kernel = JSON.parse({encoded});\nconst js = compile(kernel);\nif (!js.includes(\"child[t__gensym0]\") || !js.includes(\"const t__gensym1\") || js.includes(\"const t__gensym0 =\")) throw new Error(\"kernel consumer lost native keyword-name separation\");\nawait import(`data:text/javascript;base64,${{btoa(js)}}`);"
    );
    let consumed = output(Command::new("deno").current_dir(root()).args([
        "eval",
        "--config",
        "project.json",
        "--ext=js",
        &script,
    ]));
    eprintln!(
        "NATIVE_KEYWORD_JSON_CONSUMER status={:?} stdout={:?} stderr={:?}",
        consumed.status.code(),
        String::from_utf8_lossy(&consumed.stdout),
        String::from_utf8_lossy(&consumed.stderr)
    );
    assert!(
        consumed.status.success(),
        "actual JS compiler JSON consumer: {}",
        String::from_utf8_lossy(&consumed.stderr)
    );
    assert_eq!(consumed.stdout, b"7\n");
    assert!(consumed.stderr.is_empty());
}

#[test]
fn kernel_json_keeps_bound_array_calls_and_bare_callback_aliases() {
    let temp = TempDir::new().expect("bound kernel-call Source project");
    let file = temp.path().join("array-shadow.lykn");
    fs::write(
        &file,
        "(console:log (JSON:stringify (array 1 2)))\n(do\n  (func array :args (:number value) :returns :number :body (+ value 1))\n  (bind callback array)\n  (console:log (array 40) (callback 40)))\n(kernel:function lambda () (return 42))\n(console:log (lambda))\n",
    )
    .expect("write real-form and bound-call fixture");
    let json = output(
        cli()
            .current_dir(temp.path())
            .arg("compile")
            .arg(&file)
            .arg("--kernel-json"),
    );
    assert!(
        json.status.success(),
        "kernel JSON compile: {}",
        String::from_utf8_lossy(&json.stderr)
    );
    let kernel_json = String::from_utf8(json.stdout).expect("kernel JSON is UTF-8");
    let encoded = serde_json::to_string(&kernel_json).unwrap();
    let script = format!(
        "import {{ compile }} from \"./packages/lang/compiler.js\";\nconst kernel = JSON.parse({encoded});\nconst js = compile(kernel);\nawait import(`data:text/javascript;base64,${{btoa(js)}}`);"
    );
    let consumed = output(Command::new("deno").current_dir(root()).args([
        "eval",
        "--config",
        "project.json",
        "--ext=js",
        &script,
    ]));
    assert!(
        consumed.status.success(),
        "public compiler: {}",
        String::from_utf8_lossy(&consumed.stderr)
    );
    assert_eq!(consumed.stdout, b"[1,2]\n41 41\n42\n");
    assert!(consumed.stderr.is_empty());
}

#[test]
fn moved_live_export_keeps_public_name_dts_and_importer_observe_updates() {
    let temp = TempDir::new().expect("temporary live-export project");
    let module_source = temp.path().join("module.lykn");
    fs::write(
        &module_source,
        "(kernel:let someName 99)\n(export (bind some-name (cell 41)))\n(export (func update :args (:number value) :returns :number :body (reset! some-name value)))\n",
    )
    .expect("write live-export module");
    let module_js = temp.path().join("module.mjs");
    let compiled_module = output(
        cli()
            .current_dir(temp.path())
            .arg("compile")
            .arg(&module_source)
            .arg("-o")
            .arg(&module_js),
    );
    assert!(
        compiled_module.status.success(),
        "compile exporting module: {}",
        String::from_utf8_lossy(&compiled_module.stderr)
    );
    let generated_module = fs::read_to_string(&module_js).expect("generated export module");
    assert!(
        generated_module.contains("export {someName__lyknName0 as someName};"),
        "moved local retains source export key: {generated_module}"
    );
    let dts = fs::read_to_string(module_js.with_extension("d.ts")).expect("generated DTS");
    assert!(dts.contains("export const someName:"), "{dts}");
    assert!(!dts.contains("lyknName"), "{dts}");

    let importer_source = temp.path().join("importer.lykn");
    fs::write(
        &importer_source,
        "(import \"./module.mjs\" ((alias someName exported-cell) update))\n(console:log exported-cell.value)\n(update 42)\n(console:log exported-cell.value)\n",
    )
    .expect("write importing module");
    let importer_js = temp.path().join("importer.mjs");
    let compiled_importer = output(
        cli()
            .current_dir(temp.path())
            .arg("compile")
            .arg(&importer_source)
            .arg("-o")
            .arg(&importer_js),
    );
    assert!(
        compiled_importer.status.success(),
        "compile importing module: {}",
        String::from_utf8_lossy(&compiled_importer.stderr)
    );
    let runtime = run_generated(&importer_js);
    assert!(
        runtime.status.success(),
        "run live import: {}",
        String::from_utf8_lossy(&runtime.stderr)
    );
    assert_eq!(runtime.stdout, b"41\n42\n");
    assert!(runtime.stderr.is_empty());
}

#[test]
fn kernel_form_binding_can_keep_physical_name_observed_by_opaque_member() {
    let temp = TempDir::new().expect("temporary dispatch and opaque project");
    let file = temp.path().join("opaque-dispatch.lyk");
    fs::write(
        &file,
        "(const box (array 41))\n(kernel:function array () (console:log box[array|0]) (return 40))\n(console:log (array))\n",
    )
    .expect("write bound form and opaque member fixture");
    let json = output(
        cli()
            .current_dir(temp.path())
            .arg("compile")
            .arg(&file)
            .arg("--kernel-json"),
    );
    assert!(
        json.status.success(),
        "compile bound opaque fixture: {}",
        String::from_utf8_lossy(&json.stderr)
    );
    let kernel_json = String::from_utf8(json.stdout).expect("kernel JSON is UTF-8");
    let encoded = serde_json::to_string(&kernel_json).unwrap();
    let script = format!(
        "import {{ compile }} from \"./packages/lang/compiler.js\";\nconst kernel = JSON.parse({encoded});\nconst js = compile(kernel);\nawait import(`data:text/javascript;base64,${{btoa(js)}}`);"
    );
    let consumed = output(Command::new("deno").current_dir(root()).args([
        "eval",
        "--config",
        "project.json",
        "--ext=js",
        &script,
    ]));
    assert!(
        consumed.status.success(),
        "public compiler on opaque bound callee: {}",
        String::from_utf8_lossy(&consumed.stderr)
    );
    assert_eq!(consumed.stdout, b"41\n40\n");
    assert!(consumed.stderr.is_empty());
}

#[test]
fn cdc_held_scope_fixtures_execute_writer_lifetimes() {
    let for_var = TempDir::new().expect("for-var fixture");
    let (for_var_js, _) = compile_fixture(
        &for_var,
        "(bind index-name 41)\n(kernel:function probe ()\n  (for (kernel:var indexName 0) false 0)\n  (return index-name))\n(console:log (probe))\n",
        "for-var",
    );
    assert_eq!(run_generated(&for_var_js).stdout, b"41\n");

    let catch_var = TempDir::new().expect("catch-var fixture");
    let (catch_var_js, _) = compile_fixture(
        &catch_var,
        "(bind item-name 41)\n(kernel:function probe ()\n  (try (throw 7)\n    (catch itemName\n      (kernel:var itemName 2)\n      (console:log itemName item-name)))\n  (console:log (typeof itemName)))\n(probe)\n",
        "catch-var",
    );
    assert_eq!(run_generated(&catch_var_js).stdout, b"2 41\nundefined\n");

    let catch_pattern = TempDir::new().expect("catch destructure fixture");
    let (catch_pattern_js, _) = compile_fixture(
        &catch_pattern,
        "(bind item-name 41)\n(kernel:function probe ()\n  (try (throw (object (:itemName 2)))\n    (catch (object itemName)\n      (console:log itemName item-name))))\n(probe)\n",
        "catch-pattern",
    );
    let catch_pattern_runtime = run_generated(&catch_pattern_js);
    assert!(
        catch_pattern_runtime.status.success(),
        "{}",
        String::from_utf8_lossy(&catch_pattern_runtime.stderr)
    );
    assert_eq!(catch_pattern_runtime.stdout, b"2 41\n");

    let label_var = TempDir::new().expect("label var fixture");
    let (label_var_js, _) = compile_fixture(
        &label_var,
        "(bind item-name 41)\n(kernel:function probe ()\n  (label scope (kernel:var itemName 2))\n  (return item-name))\n(console:log (probe))\n",
        "label-var",
    );
    assert_eq!(run_generated(&label_var_js).stdout, b"41\n");

    let default_export = TempDir::new().expect("default export fixture");
    let (default_export_js, _) = compile_fixture(
        &default_export,
        "(bind some-name 41)\n(kernel:export default (kernel:function someName () (return some-name)))\n(console:log (someName))\n",
        "default-export",
    );
    assert_eq!(run_generated(&default_export_js).stdout, b"41\n");
}

#[test]
fn cdc_held_member_and_shorthand_fixtures_keep_exact_roles() {
    let plain = TempDir::new().expect("plain index fixture");
    let (plain_js, _) = compile_fixture(
        &plain,
        "(bind box (array 41 7))\n(set-symbol! globalThis \"someName\" 1)\n(func probe :args (:number some-name) :body (array someName box[some-name]))\n(console:log (JSON:stringify (probe 0)))\n",
        "plain-index",
    );
    assert_eq!(run_generated(&plain_js).stdout, b"[1,41]\n");

    let keyword = TempDir::new().expect("keyword index fixture");
    let (keyword_js, _) = compile_fixture(
        &keyword,
        "(set-symbol! globalThis \"someName\" 1)\n(bind target (obj :child (array (fn () 41) (fn () 7))))\n(func probe :args (:number some-name) :body (array someName (some-> target :child[some-name]) (some-> target (:child[some-name]))))\n(console:log (JSON:stringify (probe 0)))\n",
        "keyword-index",
    );
    assert_eq!(run_generated(&keyword_js).stdout, b"[1,41,41]\n");

    let shorthand = TempDir::new().expect("object shorthand fixture");
    let (shorthand_js, _) = compile_fixture(
        &shorthand,
        "(set-symbol! globalThis \"someName\" 99)\n(bind some-name 41)\n(bind record (kernel:object some-name))\n(console:log someName (get record \"someName\") (JSON:stringify record))\n",
        "shorthand",
    );
    assert_eq!(
        run_generated(&shorthand_js).stdout,
        b"99 41 {\"someName\":41}\n"
    );
}

#[test]
fn cdc_held_module_shorthand_and_multiple_exports_keep_public_keys() {
    let import = TempDir::new().expect("import shorthand fixture");
    compile_fixture(&import, "(export (bind some-name 41))\n", "provider");
    let (importer_js, _) = compile_fixture(
        &import,
        "(import \"./provider.mjs\" (some-name))\n(set-symbol! globalThis \"someName\" 99)\n(console:log someName some-name)\n",
        "import-shorthand",
    );
    assert_eq!(run_generated(&importer_js).stdout, b"99 41\n");

    let export = TempDir::new().expect("multiple export fixture");
    compile_fixture(
        &export,
        "(kernel:let someName 99)\n(kernel:export (kernel:const some-name 41))\n(kernel:let otherName 99)\n(bind other-name 17)\n(kernel:export (names other-name))\n",
        "export-index-raw",
    );
    let (consumer_js, _) = compile_fixture(
        &export,
        "(import \"./export-index-raw.mjs\" (someName otherName))\n(console:log someName otherName)\n",
        "export-index-raw-consumer",
    );
    assert_eq!(run_generated(&consumer_js).stdout, b"41 17\n");

    let bare_export = TempDir::new().expect("bare export fixture");
    compile_fixture(
        &bare_export,
        "(bind some-name 41)\n(func untouched :args () :body someName)\n(kernel:export some-name)\n",
        "bare-export",
    );
    let (consumer_js, _) = compile_fixture(
        &bare_export,
        "(import \"./bare-export.mjs\" (someName))\n(console:log someName)\n",
        "bare-export-consumer",
    );
    assert_eq!(run_generated(&consumer_js).stdout, b"41\n");
}

#[test]
fn legacy_catch_spread_keeps_expression_role_while_rest_stays_pattern_role() {
    // These are the preserved correction05 Source fixtures. The direct
    // catch pair distinguishes the writer's emit_expr spread operand from
    // the emit_pattern rest operand; defaults and shorthands exercise the
    // same distinction below nested array/object forms.
    let cases = [
        (
            "catch-array-spread",
            "(set-symbol! globalThis \"someName\" 100)\n(try\n  (throw (array (object (:someName 8))))\n  (catch (array (spread (array (object (:someName some-name)))))\n    (console:log someName some-name)))\n",
            b"100 8\n".as_slice(),
        ),
        (
            "catch-array-rest-control",
            "(set-symbol! globalThis \"someName\" 100)\n(try\n  (throw (array (object (:someName 8))))\n  (catch (array (rest (array (object (alias :someName some-name)))))\n    (console:log someName some-name)))\n",
            b"100 8\n".as_slice(),
        ),
        (
            "root-spread-default",
            "(set-symbol! globalThis \"someName\" 100)\n(bind some-name 41)\n(try\n  (throw (array (object)))\n  (catch (array (spread (array (object (:value (default item some-name))))))\n    (console:log someName item)))\n",
            b"100 41\n".as_slice(),
        ),
        (
            "root-rest-default",
            "(set-symbol! globalThis \"someName\" 100)\n(bind some-name 41)\n(try\n  (throw (array (object)))\n  (catch (array (rest (array (object (alias :value item some-name)))))\n    (console:log someName item)))\n",
            b"100 41\n".as_slice(),
        ),
        (
            "root-spread-shorthand",
            "(set-symbol! globalThis \"someName\" 100)\n(try\n  (throw (array (object (:someName 8))))\n  (catch (array (spread (array (object some-name))))\n    (console:log someName some-name)))\n",
            b"100 8\n".as_slice(),
        ),
        (
            "root-rest-shorthand",
            "(set-symbol! globalThis \"someName\" 100)\n(try\n  (throw (array (object (:someName 8))))\n  (catch (array (rest (array (object some-name))))\n    (console:log someName some-name)))\n",
            b"100 8\n".as_slice(),
        ),
        (
            "catch-nested-legacy",
            "(set-symbol! globalThis \"someName\" 100)\n(try\n  (throw (object (:outer (object (:someName 8)))))\n  (catch (object (:outer (object (:someName some-name))))\n    (console:log someName some-name)))\n",
            b"100 8\n".as_slice(),
        ),
        (
            "catch-nested-ordinary",
            "(set-symbol! globalThis \"someName\" 100)\n(try\n  (throw (object (:outer (object (:someName 8)))))\n  (catch (object (:outer (default (object some-name) (object (:someName 7)))))\n    (console:log someName some-name)))\n",
            b"100 8\n".as_slice(),
        ),
    ];

    let temp = TempDir::new().expect("fresh legacy catch regression project");
    for (name, source, expected_stdout) in cases {
        let file = temp.path().join(format!("{name}.lykn"));
        let js_path = temp.path().join(format!("{name}.mjs"));
        fs::write(&file, source).expect("write named legacy catch fixture");
        let compiled = output(
            cli()
                .current_dir(temp.path())
                .arg("compile")
                .arg(&file)
                .arg("-o")
                .arg(&js_path),
        );
        assert!(
            compiled.status.success(),
            "native compile {name}: {}",
            String::from_utf8_lossy(&compiled.stderr)
        );

        let runtime = run_generated(&js_path);
        assert!(
            runtime.status.success(),
            "offline Deno {name}: {}",
            String::from_utf8_lossy(&runtime.stderr)
        );
        assert_eq!(runtime.stdout, expected_stdout, "fixture {name}");
        assert!(runtime.stderr.is_empty(), "fixture {name}: {runtime:?}");
    }
}

#[test]
fn cdc_held_escaped_host_scope_is_checked_before_stripping() {
    let temp = TempDir::new().expect("escaped protected-host fixture");
    let source = temp.path().join("escaped-host-pre.lykn");
    fs::write(
        &source,
        "(func probe :args () :returns :number\n  :pre (do (kernel:function local (Reflect) (set! Reflect:apply 9)) true)\n  :body 1)\n(console:log (probe))\n",
    )
    .expect("write escaped host fixture");
    let checked = output(cli().current_dir(temp.path()).arg("check").arg(&source));
    assert!(
        checked.status.success(),
        "native exact-bound check: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let js = temp.path().join("escaped-host-pre.mjs");
    let compiled = output(
        cli()
            .current_dir(temp.path())
            .arg("compile")
            .arg(&source)
            .arg("--strip-assertions")
            .arg("-o")
            .arg(&js),
    );
    assert!(
        compiled.status.success(),
        "stripped compile: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    assert_eq!(run_generated(&js).stdout, b"1\n");

    let escaped_var = temp.path().join("escaped-var-local.lykn");
    fs::write(
        &escaped_var,
        "(func probe :args () :returns :number :pre (do (kernel:function local () (kernel:var Reflect 0) (set! Reflect:apply 9)) true) :body 1)\n(console:log (probe))\n",
    )
    .expect("write escaped local var fixture");
    let checked = output(
        cli()
            .current_dir(temp.path())
            .arg("check")
            .arg(&escaped_var),
    );
    assert!(
        checked.status.success(),
        "escaped function-local var check: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let js = temp.path().join("escaped-var-local.mjs");
    let compiled = output(
        cli()
            .current_dir(temp.path())
            .arg("compile")
            .arg(&escaped_var)
            .arg("--strip-assertions")
            .arg("-o")
            .arg(&js),
    );
    assert!(
        compiled.status.success(),
        "escaped function-local var stripped compile: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    assert_eq!(run_generated(&js).stdout, b"1\n");

    let negative = temp.path().join("escaped-host-negative.lykn");
    fs::write(
        &negative,
        "(do (kernel:function local () (kernel:var Reflect 0)) (set! Reflect:apply 9) true)\n",
    )
    .expect("write out-of-scope escaped var fixture");
    let checked = output(cli().current_dir(temp.path()).arg("check").arg(&negative));
    assert!(
        !checked.status.success(),
        "nested escaped function var incorrectly hid free protected write"
    );
    assert!(
        String::from_utf8_lossy(&checked.stderr).contains("protected slot Reflect.apply"),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );

    let escaped_get = temp.path().join("escaped-get-target.lykn");
    fs::write(
        &escaped_get,
        "(func probe :args () :pre (do (kernel:= (kernel:get Reflect \"apply\") 9) true) :body 1)\n",
    )
    .expect("write escaped static protected target fixture");
    for command in ["check", "compile"] {
        let mut invoke = cli();
        invoke
            .current_dir(temp.path())
            .arg(command)
            .arg(&escaped_get);
        if command == "compile" {
            invoke
                .arg("--strip-assertions")
                .arg("-o")
                .arg(temp.path().join("escaped-get-target.mjs"));
        }
        let rejected = output(&mut invoke);
        assert!(
            !rejected.status.success(),
            "{command} accepted escaped static protected target"
        );
        assert!(
            String::from_utf8_lossy(&rejected.stderr).contains("protected slot Reflect.apply"),
            "{}",
            String::from_utf8_lossy(&rejected.stderr)
        );
    }
}

#[test]
fn cdc_held_opaque_scans_actual_emitted_operand_names() {
    let permitted = TempDir::new().expect("opaque emitted operand fixture");
    let (js, _) = compile_fixture(
        &permitted,
        "(bind box (array 41 7))\n(set-symbol! globalThis \"someName\" 1)\n(set-symbol! globalThis \"firstPLUSSomeName\" 0)\n(func probe :args (:number some-name) :body (array someName box[first+someName]))\n(console:log (JSON:stringify (probe 0)))\n",
        "opaque-emitted-name",
    );
    assert_eq!(run_generated(&js).stdout, b"[1,41]\n");

    let ambiguous = TempDir::new().expect("opaque multi-name fixture");
    let source = ambiguous.path().join("opaque-multiple.lykn");
    fs::write(
        &source,
        "(bind box (array 41 7))\n(set-symbol! globalThis \"someName\" 1)\n(func probe :args (:number some-name) :body (array someName box[0|someName]))\n(console:log (probe 0))\n",
    )
    .expect("write multiple-position opaque fixture");
    let checked = output(
        cli()
            .current_dir(ambiguous.path())
            .arg("compile")
            .arg(&source)
            .arg("-o")
            .arg(ambiguous.path().join("opaque-multiple.mjs")),
    );
    assert!(
        !checked.status.success(),
        "multi-position opaque access was admitted despite required binding rename"
    );
    assert!(
        String::from_utf8_lossy(&checked.stderr).contains("opaque"),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
}

#[test]
fn correction04_writer_roles_match_executed_kernels() {
    let flag = TempDir::new().expect("bang index fixture");
    let (flag_js, _) = compile_fixture(
        &flag,
        "(set-symbol! globalThis \"flagBANG\" 1)\n(bind box (array 41 7))\n(func probe :args (:number flag!) :body box[flag!])\n(console:log (probe 0))\n",
        "flag-bang-index",
    );
    assert_eq!(run_generated(&flag_js).stdout, b"41\n");

    let hyphen = TempDir::new().expect("hyphenated bracket root fixture");
    let (hyphen_js, _) = compile_fixture(
        &hyphen,
        "(set-symbol! globalThis \"someName\" 1)\n(func probe :args (:array some-box :number some-name) :body some-box[some-name])\n(console:log (probe (array 41 7) 0))\n",
        "hyphen-root-index",
    );
    assert_eq!(run_generated(&hyphen_js).stdout, b"41\n");

    let suffix = TempDir::new().expect("bracket member suffix fixture");
    let (suffix_js, _) = compile_fixture(
        &suffix,
        "(set-symbol! globalThis \"someName\" 1)\n(func probe :args (:array some-box :number some-name) :body some-box[some-name].value)\n(console:log (probe (array (obj :value 41) (obj :value 7)) 0))\n",
        "suffix-member-index",
    );
    assert_eq!(run_generated(&suffix_js).stdout, b"41\n");

    let nested = TempDir::new().expect("nested opaque bracket fixture");
    let nested_source = nested.path().join("nested.lykn");
    fs::write(
        &nested_source,
        "(bind box (array 41 7))\n(bind indices (array 0 1))\n(set-symbol! globalThis \"someName\" 1)\n(func probe :args (:number some-name) :body (array someName box[indices[some-name]]))\n(console:log (probe 0))\n",
    )
    .expect("write nested opaque index fixture");
    let rejected = output(
        cli()
            .current_dir(nested.path())
            .arg("compile")
            .arg(&nested_source)
            .arg("-o")
            .arg(nested.path().join("nested.mjs")),
    );
    assert!(
        !rejected.status.success(),
        "nested opaque moved binding accepted"
    );
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("opaque"));

    let short_for = TempDir::new().expect("short inert for fixture");
    let (short_for_js, _) = compile_fixture(
        &short_for,
        "(bind index-name 41)\n(kernel:function probe () (for (kernel:var indexName 0)) (return index-name))\n(console:log (probe))\n",
        "short-for",
    );
    assert_eq!(run_generated(&short_for_js).stdout, b"41\n");

    let loop_default = TempDir::new().expect("loop default fixture");
    let (loop_js, _) = compile_fixture(
        &loop_default,
        "(set-symbol! globalThis \"someName\" 99)\n(bind some-name 41)\n(for-of (array (default item some-name)) (array (array)) (console:log item someName))\n",
        "loop-default",
    );
    assert_eq!(run_generated(&loop_js).stdout, b"41 99\n");

    let escaped_loop = TempDir::new_in(root()).expect("escaped loop protected-host fixture");
    let local_loop = escaped_loop.path().join("local-loop.lykn");
    fs::write(
        &local_loop,
        "(kernel:for-of Reflect (array (obj :apply 0)) (set! Reflect:apply 9) (console:log Reflect:apply))\n",
    )
    .expect("write escaped local loop fixture");
    let checked = output(cli().current_dir(root()).arg("check").arg(&local_loop));
    assert!(
        checked.status.success(),
        "escaped local loop rejected: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let local_loop_js = escaped_loop.path().join("local-loop.mjs");
    let compiled = output(
        cli()
            .current_dir(root())
            .arg("compile")
            .arg(&local_loop)
            .arg("-o")
            .arg(&local_loop_js),
    );
    assert!(
        compiled.status.success(),
        "escaped local loop compile: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    assert_eq!(run_generated(&local_loop_js).stdout, b"9\n");

    let iterable_tdz = escaped_loop.path().join("iterable-tdz.lykn");
    fs::write(
        &iterable_tdz,
        "(kernel:for-of Reflect Reflect (set! Reflect:apply 9))\n",
    )
    .expect("write loop iterable TDZ fixture");
    let tdz_checked = output(cli().current_dir(root()).arg("check").arg(&iterable_tdz));
    assert!(
        tdz_checked.status.success(),
        "loop iterable local was mistaken for protected global Reflect: {}",
        String::from_utf8_lossy(&tdz_checked.stderr)
    );

    let free_loop = escaped_loop.path().join("free-loop.lykn");
    fs::write(
        &free_loop,
        "(kernel:for-of other (array (obj :apply 0)) (set! Reflect:apply 9))\n",
    )
    .expect("write escaped free loop control");
    let rejected = output(cli().current_dir(root()).arg("check").arg(&free_loop));
    assert!(
        !rejected.status.success(),
        "free protected root was accepted"
    );
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("protected slot Reflect.apply"));

    let default_class = TempDir::new().expect("named default class fixture");
    let (class_js, _) = compile_fixture(
        &default_class,
        "(set-symbol! globalThis \"someName\" 41)\n(kernel:export default (class some-name ()))\n(console:log (typeof someName) (typeof some-name))\n",
        "default-class",
    );
    assert_eq!(run_generated(&class_js).stdout, b"number function\n");
    let (class_consumer_js, _) = compile_fixture(
        &default_class,
        "(import \"./default-class.mjs\" ImportedClass)\n(console:log (typeof ImportedClass) (typeof someName))\n",
        "default-class-consumer",
    );
    assert_eq!(
        run_generated(&class_consumer_js).stdout,
        b"number function\nfunction number\n"
    );

    let asynchronous = TempDir::new().expect("inline async export fixture");
    compile_fixture(
        &asynchronous,
        "(kernel:let someName 99)\n(kernel:export (async (kernel:function some-name () (return 41))))\n",
        "async-provider",
    );
    let (consumer_js, _) = compile_fixture(
        &asynchronous,
        "(import \"./async-provider.mjs\" (someName))\n(console:log (await (someName)))\n",
        "async-consumer",
    );
    assert_eq!(run_generated(&consumer_js).stdout, b"41\n");
}
