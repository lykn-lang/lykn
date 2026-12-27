//! Exercise the real stager and a local npm-compatible Deno consumer.
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

struct Fixture {
    _temp: TempDir,
    root: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let fixture = Self { _temp: temp, root };
        fixture.write(
            "producer/project.json",
            r#"{"workspace":["./packages/demo"],"imports":{}}"#,
        );
        fixture
    }

    fn write(&self, path: &str, content: &str) {
        let path = self.root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn config(&self, exports: Option<Value>, kind: &str) {
        let mut config = json!({"name":"@fixture/demo", "version":"0.0.1", "lykn":{"kind":kind}});
        if let Some(exports) = exports {
            config["exports"] = exports;
        }
        self.write("producer/packages/demo/deno.json", &config.to_string());
    }

    fn cli(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .args(args)
            .current_dir(self.root.join("producer"))
            .env("DENO_NO_UPDATE_CHECK", "1")
            .output()
            .unwrap()
    }

    fn dist(&self) -> Output {
        self.cli(&["dist"])
    }

    fn stage(&self) -> PathBuf {
        self.root.join("producer/target/lykn/dist/demo")
    }

    fn metadata(&self, file: &str) -> Value {
        serde_json::from_slice(&fs::read(self.stage().join(file)).unwrap()).unwrap()
    }
}

fn success(output: Output) -> String {
    assert!(
        output.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn failure(output: Output, expected: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && stderr.contains(expected),
        "status={} stderr={stderr}",
        output.status
    );
}

fn deno(cwd: &Path, args: &[&str]) -> Output {
    Command::new("deno")
        .args([
            "run",
            "--cached-only",
            "--no-prompt",
            "--deny-net",
            "--deny-run",
        ])
        .args(args.strip_prefix(&["run"]).unwrap())
        .current_dir(cwd)
        .env("DENO_NO_UPDATE_CHECK", "1")
        .output()
        .unwrap()
}

fn copy_workspace(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let target = destination.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_workspace(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

// Lykn helper for the local literal-files boundary. It copies the original
// metadata unchanged and validates main separately from exports resolution.
const PAYLOAD: &str = r#"
(func clean-file :args (:string relative) :returns :string :body
  (bind parts (relative:split "/"))
  (if (or (= relative "") (relative:starts-with "/") (relative:includes "\\")
          (parts:includes "..") (parts:includes ".") (parts:includes "")
          (-> (regex "[*?{}\\\\[\\\\]!]" ) (:test relative)))
    (throw (new Error (template "literal files entry required: " relative))))
  relative)
(func require-target :args (:string target :array admitted) :returns :void :body
  (if (not (target:starts-with "./")) (throw (new Error "relative target required")))
  (if (not (admitted:includes (clean-file (target:slice 2))))
    (throw (new Error (template "target absent from literal files: " target)))))
(bind source (get Deno:args 0))
(bind destination (get Deno:args 1))
(bind metadata (JSON:parse (Deno:read-text-file-sync (template source "/package.json"))))
(if (not (Array:isArray metadata:files)) (throw (new Error "files must be an array")))
(bind admitted (metadata:files:map clean-file))
(if (= (js:typeof metadata:exports) "string")
  (require-target metadata:exports admitted)
  (for-of target (Object:values (?? metadata:exports (obj))) (require-target target admitted)))
(if metadata:main (require-target metadata:main admitted))
(if (admitted:includes "package.json") (throw (new Error "package.json is automatic")))
(for-of relative (conj admitted "package.json")
  (bind info (Deno:lstat-sync (template source "/" relative)))
  (if (not info:is-file) (throw (new Error (template "regular file required: " relative)))))
(Deno:mkdir-sync destination (obj :recursive true))
(for-of relative (conj admitted "package.json")
  (bind parts (relative:split "/"))
  (bind parent (-> parts (:slice 0 -1) (:join "/")))
  (if (not (= parent "")) (Deno:mkdir-sync (template destination "/" parent) (obj :recursive true)))
  (Deno:copy-file-sync (template source "/" relative) (template destination "/" relative)))
"#;

fn compile(fixture: &Fixture, name: &str) {
    let source = fixture.root.join(format!("consumer/{name}.lykn"));
    let output = fixture.root.join(format!("consumer/{name}.js"));
    success(fixture.cli(&[
        "compile",
        source.to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
    ]));
}

fn graph(fixture: &Fixture) {
    fixture.config(
        Some(json!({".":"./entry.lykn", "./helper":"./nested/helper.lyk"})),
        "runtime",
    );
    fixture.write("producer/packages/demo/entry.lykn", "(export (type Outcome :constructors ((Accepted :number count) Rejected)))\n(import \"./private.lykn\" (secret))\n(import \"./nested/helper.lyk\" (helper))\n(exports answer)\n(bind :number answer (+ secret helper))\n");
    fixture.write(
        "producer/packages/demo/private.lykn",
        "(exports secret)\n(bind :number secret 35)\n",
    );
    fixture.write(
        "producer/packages/demo/nested/helper.lyk",
        "(exports helper)\n(bind :number helper 7)\n",
    );
}

#[test]
fn literal_payload_resolves_public_paths_and_keeps_private_bytes_private() {
    let fixture = Fixture::new();
    graph(&fixture);
    fixture.write("producer/README.md", "fixture readme\n");
    fixture.write("producer/LICENSE", "fixture license\n");
    fixture.write(
        "producer/packages/demo/unrelated.js",
        "export const unrelated = 3;\n",
    );
    fixture.write("producer/packages/demo/ignored.txt", "not a payload file\n");
    success(fixture.cli(&["build"]));
    fixture.write("producer/target/lykn/build/demo/stale.js", "stale\n");
    success(fixture.dist());
    let npm = fixture.metadata("package.json");
    let deno_meta = fixture.metadata("deno.json");
    assert_eq!(
        npm["exports"],
        json!({".":"./entry.js", "./helper":"./nested/helper.js"})
    );
    assert_eq!(npm["main"], "./entry.js");
    assert_eq!(deno_meta["exports"], npm["exports"]);
    let expected = json!([
        "LICENSE",
        "README.md",
        "entry.d.ts",
        "entry.js",
        "nested/helper.d.ts",
        "nested/helper.js",
        "private.d.ts",
        "private.js",
        "unrelated.js"
    ]);
    assert_eq!(npm["files"], expected);
    for relative in ["entry.d.ts", "nested/helper.d.ts", "private.d.ts"] {
        assert_eq!(
            fs::read(
                fixture
                    .root
                    .join("producer/target/lykn/build/demo")
                    .join(relative)
            )
            .unwrap(),
            fs::read(fixture.stage().join(relative)).unwrap(),
            "current compiler declaration {relative} is preserved"
        );
    }
    assert_eq!(
        fs::read_to_string(fixture.stage().join("unrelated.d.ts")).unwrap(),
        "export * from \"./unrelated.js\";\n"
    );
    assert!(!fixture.stage().join("mod.js").exists());
    fixture.write("consumer/project.json", r#"{"nodeModulesDir":"manual"}"#);
    fixture.write(
        "consumer/package.json",
        r#"{"private":true,"type":"module","dependencies":{"@fixture/demo":"0.0.1"}}"#,
    );
    fixture.write("consumer/payload.lykn", PAYLOAD);
    fixture.write("consumer/root.lykn", "(import \"@fixture/demo\" (answer))\n(if (not (= answer 42)) (throw (new Error \"wrong root\")))\n(console:log answer)\n");
    fixture.write("consumer/helper.lykn", "(import \"@fixture/demo/helper\" (helper))\n(if (not (= helper 7)) (throw (new Error \"wrong helper\")))\n(console:log helper)\n");
    fixture.write(
        "consumer/private.lykn",
        "(import \"@fixture/demo/private.js\" (secret))\n(console:log secret)\n",
    );
    for name in ["payload", "root", "helper", "private"] {
        compile(&fixture, name);
    }
    let consumer = fixture.root.join("consumer");
    let stage = fixture.stage();
    let destination = consumer.join("node_modules/@fixture/demo");
    success(deno(
        &consumer,
        &[
            "run",
            "--config",
            "project.json",
            &format!("--allow-read={}", stage.display()),
            &format!("--allow-write={}", destination.display()),
            "payload.js",
            stage.to_str().unwrap(),
            destination.to_str().unwrap(),
        ],
    ));
    for relative in [
        "LICENSE",
        "README.md",
        "entry.d.ts",
        "entry.js",
        "nested/helper.d.ts",
        "nested/helper.js",
        "private.d.ts",
        "private.js",
        "unrelated.js",
        "package.json",
    ] {
        assert_eq!(
            fs::read(stage.join(relative)).unwrap(),
            fs::read(destination.join(relative)).unwrap(),
            "{relative}"
        );
    }
    assert!(!destination.join("deno.json").exists());
    assert_eq!(
        success(deno(
            &consumer,
            &["run", "--config", "project.json", "root.js"]
        ))
        .trim(),
        "42"
    );
    assert_eq!(
        success(deno(
            &consumer,
            &["run", "--config", "project.json", "helper.js"]
        ))
        .trim(),
        "7"
    );
    fixture.write(
        "consumer/types.ts",
        "import { answer } from \"@fixture/demo\";\nimport { helper } from \"@fixture/demo/helper\";\nimport type { Outcome } from \"@fixture/demo\";\nconst total: number = answer + helper;\nconst accepted: Outcome = { tag: \"Accepted\", count: 3 };\nvoid total;\nvoid accepted;\n",
    );
    let type_check = Command::new("deno")
        .args(["check", "--config", "project.json", "types.ts"])
        .current_dir(&consumer)
        .env("DENO_NO_UPDATE_CHECK", "1")
        .output()
        .unwrap();
    assert!(
        type_check.status.success(),
        "strict staged root/subpath type consumer failed: {}",
        String::from_utf8_lossy(&type_check.stderr)
    );
    fixture.write(
        "consumer/bad-types.ts",
        "import { answer } from \"@fixture/demo\";\nconst wrong: string = answer;\nvoid wrong;\n",
    );
    let negative_type_check = Command::new("deno")
        .args(["check", "--config", "project.json", "bad-types.ts"])
        .current_dir(&consumer)
        .env("DENO_NO_UPDATE_CHECK", "1")
        .output()
        .unwrap();
    assert!(
        !negative_type_check.status.success(),
        "wrong staged type assignment unexpectedly passed"
    );
    failure(
        deno(
            &consumer,
            &["run", "--config", "project.json", "private.js"],
        ),
        "ERR_PACKAGE_PATH_NOT_EXPORTED",
    );
    assert!(!consumer.join("deno.lock").exists());
    // The relocated Deno workspace resolves the same declarations from its
    // generated member configs, independently of the npm-compatible copy.
    let workspace = fixture.root.join("relocated");
    copy_workspace(&fixture.root.join("producer/target/lykn/dist"), &workspace);
    fs::copy(consumer.join("root.js"), workspace.join("root.js")).unwrap();
    fs::copy(consumer.join("helper.js"), workspace.join("helper.js")).unwrap();
    assert_eq!(
        success(deno(
            &workspace,
            &["run", "--config", "project.json", "root.js"]
        ))
        .trim(),
        "42"
    );
    assert_eq!(
        success(deno(
            &workspace,
            &["run", "--config", "project.json", "helper.js"]
        ))
        .trim(),
        "7"
    );
    // Independent static control omits a required private payload file.
    fixture.write("control/package.json", r#"{"files":["LICENSE","README.md","entry.js","private.js","unrelated.js"],"exports":{".":"./entry.js","./helper":"./nested/helper.js"}}"#);
    fixture.write("control/entry.js", "control");
    fixture.write("control/nested/helper.js", "control");
    fixture.write("control/private.js", "present but omitted");
    fixture.write("control/LICENSE", "control");
    fixture.write("control/README.md", "control");
    fixture.write("control/unrelated.js", "control");
    let control = fixture.root.join("control");
    let control_meta: Value =
        serde_json::from_slice(&fs::read(control.join("package.json")).unwrap()).unwrap();
    assert_ne!(
        control_meta["files"], expected,
        "inventory oracle must reject missing private admission"
    );
    let rejected = consumer.join("control-copy");
    failure(
        deno(
            &consumer,
            &[
                "run",
                "--config",
                "project.json",
                &format!("--allow-read={}", control.display()),
                &format!("--allow-write={}", rejected.display()),
                "payload.js",
                control.to_str().unwrap(),
                rejected.to_str().unwrap(),
            ],
        ),
        "target absent from literal files",
    );
    assert!(!rejected.exists());
}

#[test]
fn dist_pairs_only_current_generated_declarations_and_respects_emit_dts() {
    let fixture = Fixture::new();
    fixture.config(None, "runtime");
    fixture.write(
        "producer/packages/demo/mod.lykn",
        "(exports answer)\n(bind answer 42)\n",
    );
    success(fixture.cli(&["build"]));
    let build_dts = fixture
        .root
        .join("producer/target/lykn/build/demo/mod.d.ts");
    let expected_dts = fs::read(&build_dts).unwrap();
    let first_build_modified = fs::metadata(&build_dts).unwrap().modified().unwrap();
    success(fixture.dist());
    assert_eq!(
        fs::read(fixture.stage().join("mod.d.ts")).unwrap(),
        expected_dts
    );
    assert!(
        fixture.metadata("package.json")["files"]
            .as_array()
            .unwrap()
            .contains(&json!("mod.d.ts"))
    );

    let first_dist = fs::read(fixture.stage().join("mod.d.ts")).unwrap();
    success(fixture.dist());
    assert_eq!(
        fs::read(fixture.stage().join("mod.d.ts")).unwrap(),
        first_dist
    );
    assert_eq!(
        fs::metadata(&build_dts).unwrap().modified().unwrap(),
        first_build_modified,
        "unchanged declarations retain their build timestamp"
    );

    fs::remove_file(fixture.root.join("producer/packages/demo/mod.lykn")).unwrap();
    fixture.write(
        "producer/packages/demo/mod.js",
        "export const answer = 42;\n",
    );
    success(fixture.dist());
    assert_eq!(
        fs::read_to_string(fixture.stage().join("mod.d.ts")).unwrap(),
        "export * from \"./mod.js\";\n"
    );
    assert!(
        !fixture.metadata("package.json")["files"]
            .as_array()
            .unwrap()
            .contains(&json!("mod.d.ts"))
    );

    fs::remove_file(fixture.root.join("producer/packages/demo/mod.js")).unwrap();
    fixture.write(
        "producer/packages/demo/mod.lykn",
        "(exports answer)\n(bind answer 42)\n",
    );
    fixture.write(
        "producer/packages/demo/deno.json",
        r#"{"name":"@fixture/demo","version":"0.0.1","lykn":{"kind":"runtime","emitDts":false}}"#,
    );
    success(fixture.cli(&["build"]));
    assert!(
        !build_dts.exists(),
        "emitDts=false removes stale build declaration"
    );
    success(fixture.dist());
    assert_eq!(
        fs::read_to_string(fixture.stage().join("mod.d.ts")).unwrap(),
        "export * from \"./mod.js\";\n"
    );
    assert!(
        !fixture.metadata("package.json")["files"]
            .as_array()
            .unwrap()
            .contains(&json!("mod.d.ts"))
    );
}

#[test]
fn export_forms_preserve_defaults_and_absence() {
    for kind in ["runtime", "tooling"] {
        for declaration in [None, Some(Value::Null)] {
            for has_mod in [false, true] {
                let fixture = Fixture::new();
                fixture.config(declaration.clone(), kind);
                fixture.write(
                    "producer/packages/demo/other.js",
                    "export const other = 1;\n",
                );
                if has_mod {
                    fixture.write(
                        "producer/packages/demo/mod.lykn",
                        "(exports answer)\n(bind answer 42)\n",
                    );
                }
                success(fixture.dist());
                let npm = fixture.metadata("package.json");
                assert_eq!(fixture.metadata("deno.json")["exports"], Value::Null);
                if has_mod {
                    assert_eq!(npm["exports"], json!({".":"./mod.js"}));
                    assert_eq!(npm["main"], "./mod.js");
                } else {
                    assert_eq!(npm["exports"], json!({}));
                    assert!(npm.get("main").is_none());
                }
            }
        }
        for (declaration, expected_deno, expected_npm, main) in [
            (
                json!("./entry.lykn"),
                json!("./entry.js"),
                json!({".":"./entry.js"}),
                true,
            ),
            (
                json!({".":"./entry.lykn"}),
                json!({".":"./entry.js"}),
                json!({".":"./entry.js"}),
                true,
            ),
            (
                json!({"./helper":"./nested/helper.lyk"}),
                json!({"./helper":"./nested/helper.js"}),
                json!({"./helper":"./nested/helper.js"}),
                false,
            ),
            (json!({}), json!({}), json!({}), false),
        ] {
            let fixture = Fixture::new();
            fixture.config(Some(declaration), kind);
            fixture.write(
                "producer/packages/demo/entry.lykn",
                "(exports answer)\n(bind answer 42)\n",
            );
            fixture.write(
                "producer/packages/demo/nested/helper.lyk",
                "(exports helper)\n(bind helper 7)\n",
            );
            fixture.write(
                "producer/packages/demo/mod.js",
                "export const legacy = 0;\n",
            );
            success(fixture.dist());
            assert_eq!(fixture.metadata("deno.json")["exports"], expected_deno);
            let npm = fixture.metadata("package.json");
            assert_eq!(npm["exports"], expected_npm);
            assert_eq!(npm.get("main").is_some(), main);
            if main {
                assert_eq!(npm["main"], "./entry.js");
            }
        }
    }
}

#[test]
fn invalid_declarations_fail_before_clearing_dist() {
    for declaration in [
        json!(42),
        json!({".":3}),
        json!({"../bad":"./entry.lykn"}),
        json!({".":"../outside.js"}),
        json!({".":"./missing.js"}),
        json!({".":"./entry*.js"}),
        json!({".":"./entry.lykn"}),
    ] {
        let fixture = Fixture::new();
        fixture.write(
            "producer/packages/demo/entry.lykn",
            "(exports answer)\n(bind answer 42)\n",
        );
        if declaration == json!({".":"./entry.lykn"}) {
            fixture.write(
                "producer/packages/demo/entry.js",
                "export const answer = 0;\n",
            );
        }
        fixture.config(Some(declaration), "runtime");
        fixture.write("producer/target/lykn/dist/sentinel", "preserve dist\n");
        fixture.write("producer/outside.js", "preserve outside\n");
        failure(fixture.dist(), "invalid public exports for @fixture/demo");
        assert_eq!(
            fs::read(fixture.root.join("producer/target/lykn/dist/sentinel")).unwrap(),
            b"preserve dist\n"
        );
        assert_eq!(
            fs::read(fixture.root.join("producer/outside.js")).unwrap(),
            b"preserve outside\n"
        );
    }
}

#[test]
fn glob_bearing_live_output_cannot_be_a_literal_files_entry() {
    let fixture = Fixture::new();
    fixture.config(Some(json!("./entry.lykn")), "runtime");
    fixture.write(
        "producer/packages/demo/entry.lykn",
        "(exports answer)\n(bind answer 42)\n",
    );
    fixture.write("producer/packages/demo/a*.js", "export const hidden = 7;\n");
    failure(fixture.dist(), "unsafe literal payload path");
}

#[test]
fn nested_member_cannot_supply_an_outer_public_export() {
    let fixture = Fixture::new();
    fixture.write(
        "producer/project.json",
        r#"{"workspace":["./packages/demo","./packages/demo/nested"],"imports":{}}"#,
    );
    fixture.config(Some(json!("./nested/helper.lykn")), "runtime");
    fixture.write(
        "producer/packages/demo/nested/deno.json",
        r#"{"name":"@fixture/nested","version":"0.0.1","exports":"./helper.lykn"}"#,
    );
    fixture.write(
        "producer/packages/demo/nested/helper.lykn",
        "(exports helper)\n(bind helper 7)\n",
    );
    fixture.write("producer/target/lykn/dist/sentinel", "preserve\n");
    failure(fixture.dist(), "invalid public exports for @fixture/demo");
    assert_eq!(
        fs::read(fixture.root.join("producer/target/lykn/dist/sentinel")).unwrap(),
        b"preserve\n"
    );
}

#[cfg(unix)]
#[test]
fn escaped_and_dangling_public_symlinks_fail_before_clearing_dist() {
    for dangling in [false, true] {
        let fixture = Fixture::new();
        fixture.config(Some(json!("./linked.js")), "runtime");
        fixture.write("producer/outside.js", "export const secret = 9;\n");
        fixture.write("producer/target/lykn/dist/sentinel", "preserve\n");
        let destination = fixture.root.join(if dangling {
            "producer/missing.js"
        } else {
            "producer/outside.js"
        });
        std::os::unix::fs::symlink(
            destination,
            fixture.root.join("producer/packages/demo/linked.js"),
        )
        .unwrap();
        failure(fixture.dist(), "invalid public exports for @fixture/demo");
        assert_eq!(
            fs::read(fixture.root.join("producer/target/lykn/dist/sentinel")).unwrap(),
            b"preserve\n"
        );
        assert_eq!(
            fs::read(fixture.root.join("producer/outside.js")).unwrap(),
            b"export const secret = 9;\n"
        );
    }
}
