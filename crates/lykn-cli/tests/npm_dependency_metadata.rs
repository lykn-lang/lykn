use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use tempfile::TempDir;

struct Fixture {
    _temp: TempDir,
    root: PathBuf,
}

impl Fixture {
    fn new(kind: &str, imports: Value) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let package = root.join("packages/demo");
        fs::create_dir_all(&package).unwrap();
        fs::write(
            root.join("project.json"),
            r#"{"workspace":["./packages/demo"],"imports":{}}"#,
        )
        .unwrap();
        let config = json!({
            "name": "@fixture/demo", "version": "0.5.0", "exports": "./mod.js",
            "imports": imports, "lykn": {"kind": kind}
        });
        fs::write(
            package.join("deno.json"),
            serde_json::to_vec_pretty(&config).unwrap(),
        )
        .unwrap();
        fs::write(package.join("mod.lykn"), "(console:log \"fixture\")\n").unwrap();
        Self { _temp: temp, root }
    }

    fn dist(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_lykn"))
            .arg("dist")
            .current_dir(&self.root)
            .output()
            .unwrap()
    }

    fn source_config(&self) -> Vec<u8> {
        fs::read(self.root.join("packages/demo/deno.json")).unwrap()
    }

    fn manifest(&self) -> Value {
        serde_json::from_slice(
            &fs::read(self.root.join("target/lykn/dist/demo/package.json")).unwrap(),
        )
        .unwrap()
    }
}

#[test]
fn generated_metadata_uses_registry_identity_for_each_package_kind() {
    for kind in ["runtime", "tooling", "macro-module"] {
        let fixture = Fixture::new(
            kind,
            json!({
                "alias": "npm:astring@1.9.0",
                "alias/": "npm:astring@1.9.0/",
                "sub": "npm:astring@1.9.0/lib/@other/file",
                "scoped": "npm:@scope/pkg@>=1.0.0 <2.0.0",
                "scoped/": "npm:@scope/pkg@>=1.0.0 <2.0.0/",
                "other": "jsr:@scope/other@1",
                "web": "https://example.com/mod.js",
                "lang/": "./packages/lang/"
            }),
        );
        let legacy_source = fixture.root.join("packages/demo/packages/lang/mod.lykn");
        fs::create_dir_all(legacy_source.parent().unwrap()).unwrap();
        fs::write(&legacy_source, "(bind value 42)\n(exports value)\n").unwrap();
        let before = fixture.source_config();
        let output = fixture.dist();
        assert!(
            output.status.success(),
            "{kind}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            fixture.manifest()["dependencies"],
            json!({
                "@lykn/lang": "^0.5.0", "@scope/pkg": ">=1.0.0 <2.0.0", "astring": "1.9.0"
            })
        );
        assert_eq!(fixture.source_config(), before);
    }
}

#[test]
fn invalid_or_conflicting_metadata_fails_dist_with_context() {
    for (imports, expected) in [
        (
            json!({"bad": "npm:pkg"}),
            vec!["unsupported npm target", "bad", "npm:pkg"],
        ),
        (
            json!({"one": "npm:astring@1.9.0", "two": "npm:astring@2.0.0/"}),
            vec![
                "conflicting versions",
                "astring",
                "one",
                "two",
                "1.9.0",
                "2.0.0",
            ],
        ),
    ] {
        let fixture = Fixture::new("runtime", imports);
        let before = fixture.source_config();
        let output = fixture.dist();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "unexpected success");
        assert!(stderr.contains("@fixture/demo"), "{stderr}");
        for text in expected {
            assert!(stderr.contains(text), "{stderr}");
        }
        assert_eq!(fixture.source_config(), before);
        assert!(
            !fixture
                .root
                .join("target/lykn/dist/demo/package.json")
                .exists()
        );
    }
}
