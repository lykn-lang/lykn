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
    fs::write(&foreign, "(const Reflect! 1)\n(kernel:= Reflect:apply 9)\n")
        .expect("write foreign-root kernel fixture");

    for command in ["check", "compile"] {
        let mut cli_command = cli();
        cli_command.current_dir(root()).arg(command).arg(&foreign);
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
            .arg("test")
            .arg("--compile-only")
            .arg("--out-dir")
            .arg(temp.path().join("test-output"))
            .arg(&foreign),
    );
    let stderr = String::from_utf8_lossy(&preflight.stderr);
    assert!(
        !preflight.status.success(),
        "test preflight accepted: {stderr}"
    );
    assert!(stderr.contains("protected slot Reflect.apply"), "{stderr}");
    assert!(stderr.contains("DD-58 kernel-only validation"), "{stderr}");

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
