//! Compile actual local producers, with no ambient import map or registry.
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

const LABEL: &str = r#"(exports (type Label))
(type Label :constructors (MissingField (Text :string value)))
(console:log "producer ran")"#;
const BARREL: &str = r#"(import "./label.js" ((alias Label Renamed)))
(exports Renamed)"#;
const MAIN: &str = r#"(import "./barrel.js" ((alias Renamed label)))
(func read-label :args (:label item) :returns :string :body
  (match item
    ((label:Text text) text)
    (label:MissingField "missing")))
(console:log (read-label (label:Text "hello")) (read-label label:MissingField))"#;

fn graph() -> Value {
    let owner = json!({"moduleId":"pkg/label","declarationId":"Label"});
    let export = |name: &str| {
        json!({
            "name":name, "ownerRef":owner, "namespaceExport":name,
            "ownerTokenExport":format!("__lykn_adt_v1_owner_{name}"),
            "caseExports":{
                "MissingField":format!("__lykn_adt_v1_case_{name}_MissingField"),
                "Text":format!("__lykn_adt_v1_case_{name}_Text")
            }
        })
    };
    json!({
        "schema":"lykn.type-interfaces","version":1,"runtimeAbi":"lykn.adt.v1",
        "currentModuleId":"app/main",
        "modules":[
            {"moduleId":"pkg/label","imports":[],"typeDefinitions":[{
                "ownerRef":owner,"name":"Label","visibility":"public",
                "cases":[{"name":"MissingField","fields":[]},
                    {"name":"Text","fields":[{"name":"value","type":{"kind":"builtin","keyword":"string"}}]}]
            }],"exports":[export("Label")]},
            {"moduleId":"app/barrel","imports":[{"specifier":"./label.js","targetModuleId":"pkg/label"}],
                "typeDefinitions":[],"exports":[export("Renamed")]},
            {"moduleId":"app/main","imports":[{"specifier":"./barrel.js","targetModuleId":"app/barrel"}],
                "typeDefinitions":[],"exports":[]}
        ]
    })
}

fn cli(dir: &Path, args: &[&str], success: bool) -> Output {
    let out = Command::new(env!("CARGO_BIN_EXE_lykn"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert_eq!(out.status.success(), success, "{args:?} {out:?}");
    assert!(
        !String::from_utf8_lossy(&out.stdout)
            .lines()
            .any(|line| line == "producer ran")
    );
    out
}

fn setup(dir: &Path, stripped: bool) {
    fs::write(dir.join("label.lykn"), LABEL).unwrap();
    fs::write(dir.join("barrel.lykn"), BARREL).unwrap();
    fs::write(dir.join("main.lykn"), MAIN).unwrap();
    let mut barrel = graph();
    barrel["modules"].as_array_mut().unwrap().pop();
    barrel["currentModuleId"] = json!("app/barrel");
    fs::write(dir.join("barrel.json"), barrel.to_string()).unwrap();
    fs::write(dir.join("graph.json"), graph().to_string()).unwrap();
    // The explicit v1 graph requires an actual v1 producer, including at the root.
    let mut label = barrel;
    label["modules"].as_array_mut().unwrap().pop();
    label["currentModuleId"] = json!("pkg/label");
    fs::write(dir.join("label.json"), label.to_string()).unwrap();
    let mut args = vec![
        "compile",
        "label.lykn",
        "--type-interfaces",
        "label.json",
        "-o",
        "label.js",
    ];
    if stripped {
        args.push("--strip-assertions");
    }
    cli(dir, &args, true);
    cli(
        dir,
        &[
            "compile",
            "barrel.lykn",
            "--type-interfaces",
            "barrel.json",
            "-o",
            "barrel.js",
        ],
        true,
    );
}

const BUILD: &[&str] = &[
    "compile",
    "main.lykn",
    "--type-interfaces",
    "graph.json",
    "-o",
    "main.js",
];

#[test]
fn nominal_barrel_preserves_runtime_and_declarations() {
    for stripped in [false, true] {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        setup(dir, stripped);
        cli(
            dir,
            &["check", "main.lykn", "--type-interfaces", "graph.json"],
            true,
        );
        let mut args = BUILD.to_vec();
        if stripped {
            args.push("--strip-assertions");
        }
        cli(dir, &args, true);
        let output = Command::new("deno")
            .args(["run", "--no-config", "--cached-only", "main.js"])
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "producer ran\nhello missing\n"
        );
        fs::write(
            dir.join("check.ts"),
            r#"// @deno-types="./label.d.ts"
import { Label } from "./label.js";
// @deno-types="./barrel.d.ts"
import { Renamed } from "./barrel.js";
const value: Label = Renamed.Text("ok");
const empty: Renamed = Label.MissingField;
Renamed.Text("ok").value = "new";
// @ts-expect-error the singleton has no payload
Renamed.MissingField.value;
// @ts-expect-error no nominal owner
const fake: Renamed = {tag:"MissingField"};
"#,
        )
        .unwrap();
        let types = Command::new("deno")
            .args(["check", "--no-config", "--cached-only", "check.ts"])
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(types.status.success(), "{types:?}");
        let dts = fs::read_to_string(dir.join("barrel.d.ts")).unwrap();
        assert!(
            dts.contains("Label as Renamed") && dts.contains("__lykn_adt_v1_case_Renamed_Text"),
            "{dts}"
        );
    }
}

#[test]
fn private_payload_is_described_without_exporting_implementation_bindings() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    fs::write(
        dir.join("stamps.lykn"),
        r#"(type Metadata :constructors ((Code :string code)))
(type Stamp :constructors ((Stamped :Metadata metadata)))
(exports (type Stamp))"#,
    )
    .unwrap();
    let private = json!({"moduleId":"sample","declarationId":"Metadata"});
    let stamp = json!({"moduleId":"sample","declarationId":"Stamp"});
    let metadata = json!({
        "schema":"lykn.type-interfaces","version":1,"runtimeAbi":"lykn.adt.v1",
        "currentModuleId":"sample","modules":[{
            "moduleId":"sample","imports":[],
            "typeDefinitions":[
                {"ownerRef":private,"name":"Metadata","visibility":"private",
                "cases":[{"name":"Code","fields":[{"name":"code","type":{"kind":"builtin","keyword":"string"}}]}]},
                {"ownerRef":stamp,"name":"Stamp","visibility":"public",
                "cases":[{"name":"Stamped","fields":[{"name":"metadata","type":{"kind":"adt","ownerRef":private}}]}]}
            ],
            "exports":[{"ownerRef":stamp,"name":"Stamp","namespaceExport":"Stamp",
                "ownerTokenExport":"__lykn_adt_v1_owner_Stamp",
                "caseExports":{"Stamped":"__lykn_adt_v1_case_Stamp_Stamped"}}]
        }]
    });
    fs::write(dir.join("graph.json"), metadata.to_string()).unwrap();
    cli(
        dir,
        &[
            "compile",
            "stamps.lykn",
            "--type-interfaces",
            "graph.json",
            "-o",
            "stamps.js",
        ],
        true,
    );
    fs::write(
        dir.join("privacy.ts"),
        r#"// @deno-types="./stamps.d.ts"
import { Stamp } from "./stamps.js";
declare const received: Stamp;
const code: string = received.metadata.code;
const again: Stamp = Stamp.Stamped(received.metadata);
received.metadata.code = "mutable";
// @ts-expect-error a structural value lacks the private owner
Stamp.Stamped({tag:"Code",code:"fake"});
// @ts-expect-error the tag is immutable
received.metadata.tag = "Code";
// @ts-expect-error missing property on the private payload
received.metadata.value;
// @ts-expect-error this declaration belongs to the producer
type Hidden = import("./stamps.d.ts").Metadata;
// @ts-expect-error there is no runtime export for the private brand key
type Brand = typeof import("./stamps.d.ts").__lykn_adt_v1_brand;
// @ts-expect-error the variant helper is internal
type Variant = import("./stamps.d.ts").__lykn_adt_v1_variant_Stamp_Stamped;
"#,
    )
    .unwrap();
    let output = Command::new("deno")
        .args(["check", "--no-config", "--cached-only", "privacy.ts"])
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn stale_inputs_fail_before_overwriting_output() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    setup(dir, false);
    fs::write(dir.join("main.js"), "untouched").unwrap();
    for output in ["label.js", "barrel.js", "label.lykn", "graph.json"] {
        let mut command = BUILD.to_vec();
        *command.last_mut().unwrap() = output;
        cli(dir, &command, false);
    }
    let declaration = dir.join("label.d.ts");
    let moved = dir.join("saved.d.ts");
    fs::rename(&declaration, &moved).unwrap();
    cli(dir, BUILD, false);
    fs::rename(moved, declaration).unwrap();
    for name in [
        "label.js",
        "label.d.ts",
        "barrel.js",
        "barrel.d.ts",
        "label.lykn",
        "barrel.lykn",
    ] {
        let path = dir.join(name);
        let original = fs::read(&path).unwrap();
        fs::write(&path, "").unwrap();
        cli(dir, BUILD, false);
        fs::write(path, original).unwrap();
    }
    for source in [
        MAIN.replace("./barrel.js", "./barrel.js?copy"),
        MAIN.replace("label:Text", "label:Other"),
    ] {
        fs::write(dir.join("main.lykn"), source).unwrap();
        cli(dir, BUILD, false);
    }
    fs::write(dir.join("main.lykn"), MAIN).unwrap();
    let mut bad = graph();
    bad["modules"][0]["exports"][0]["caseExports"]["Text"] = json!("notAnExport");
    fs::write(dir.join("graph.json"), bad.to_string()).unwrap();
    cli(dir, BUILD, false);
    assert_eq!(
        fs::read_to_string(dir.join("main.js")).unwrap(),
        "untouched"
    );
}

#[test]
fn loader_identity_distinguishes_query_and_fragment_from_an_alias() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    setup(dir, false);
    let mut routes = graph();
    for (specifier, target) in [
        ("././label.js", "pkg/label"),
        ("./label.js?copy", "pkg/query"),
        ("./label.js#copy", "pkg/fragment"),
    ] {
        if target != "pkg/label" {
            let mut module = routes["modules"][0].clone();
            module["moduleId"] = json!(target);
            module["typeDefinitions"][0]["ownerRef"]["moduleId"] = json!(target);
            module["exports"][0]["ownerRef"]["moduleId"] = json!(target);
            routes["modules"].as_array_mut().unwrap().push(module);
        }
        routes["modules"][2]["imports"]
            .as_array_mut()
            .unwrap()
            .push(json!({"specifier":specifier, "targetModuleId":target}));
    }
    fs::write(dir.join("graph.json"), routes.to_string()).unwrap();
    fs::write(
        dir.join("main.lykn"),
        r#"(import "./barrel.js" ((alias Renamed first)))
(import "././label.js" ((alias Label again)))
(import "./label.js?copy" ((alias Label query)))
(import "./label.js#copy" ((alias Label fragment)))
(console:log (= first:MissingField again:MissingField)
             (= first:MissingField query:MissingField)
             (= query:MissingField fragment:MissingField))"#,
    )
    .unwrap();
    cli(dir, BUILD, true);
    let output = Command::new("deno")
        .args(["run", "--no-config", "--cached-only", "main.js"])
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "producer ran\nproducer ran\nproducer ran\ntrue false false\n"
    );
}

#[test]
fn conflicting_identity_and_non_strict_modes_fail_closed() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    setup(dir, false);
    cli(
        dir,
        &[
            "check",
            "main.lykn",
            "label.lykn",
            "--type-interfaces",
            "graph.json",
        ],
        false,
    );
    cli(
        dir,
        &[
            "compile",
            "main.lykn",
            "--no-strict",
            "--type-interfaces",
            "graph.json",
        ],
        false,
    );
    let source = format!("(import \"./label.js?copy\" ((alias Label another)))\n{MAIN}");
    fs::write(dir.join("main.lykn"), source).unwrap();
    let mut bad = graph();
    bad["modules"][2]["imports"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "specifier":"./label.js?copy","targetModuleId":"pkg/label"
        }));
    fs::write(dir.join("graph.json"), bad.to_string()).unwrap();
    let out = cli(dir, BUILD, false);
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("resolves to both"),
        "{out:?}"
    );
}
