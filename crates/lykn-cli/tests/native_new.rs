use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use tempfile::TempDir;

struct Fixture {
    _temp: TempDir,
    work: PathBuf,
    binary: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().expect("create cold new fixture");
        let root = temp.path().canonicalize().expect("canonical fixture root");
        assert!(!root.starts_with(Path::new(env!("CARGO_MANIFEST_DIR"))));
        let work = root.join("caller cwd λ with spaces");
        fs::create_dir(&work).expect("create empty caller cwd");
        let bin = root.join("copied binary");
        fs::create_dir(&bin).expect("create binary directory");
        let binary = bin.join("lykn");
        #[cfg(unix)]
        {
            let copied = Command::new("cp")
                .arg(env!("CARGO_BIN_EXE_lykn"))
                .arg(&binary)
                .stdin(Stdio::null())
                .output()
                .expect("copy test executable in separate process");
            assert!(
                copied.status.success(),
                "cp status={:?}\nstdout={}\nstderr={}",
                copied.status.code(),
                String::from_utf8_lossy(&copied.stdout),
                String::from_utf8_lossy(&copied.stderr)
            );
        }
        #[cfg(not(unix))]
        fs::copy(env!("CARGO_BIN_EXE_lykn"), &binary).expect("copy test executable");
        Self {
            _temp: temp,
            work,
            binary,
        }
    }

    fn run(&self, cwd: &Path, args: &[&str]) -> Output {
        Command::new(&self.binary)
            .args(args)
            .current_dir(cwd)
            .env("PATH", "")
            .env("NO_COLOR", "1")
            .env_remove("FORCE_COLOR")
            .env_remove("LYKN_PLUGIN_CONTEXT")
            .stdin(Stdio::null())
            .output()
            .expect("run copied CLI")
    }
}

#[test]
fn cold_copied_binary_creates_literal_project_without_external_tools() {
    let fixture = Fixture::new();
    let output = fixture.run(&fixture.work, &["new", "cold-app"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "Created Lykn project: cold-app\n\nNext steps:\n  cd cold-app\n  ./bin/lykn run packages/cold-app/mod.lykn   # run the program\n  ./bin/lykn test                            # run the test suite\n\nTo prepare for publishing:\n  git add .\n  git commit -m \"Initial commit\"\n  ./bin/lykn dist\n  ./bin/lykn publish --jsr --dry-run\n  ./bin/lykn publish --jsr\n"
    );

    let project = fixture.work.join("cold-app");
    let expected = [
        (
            "project.json",
            r#"{
    "workspace": ["./packages/cold-app"],
    "imports": {
        "cold-app/": "./target/lykn/build/cold-app/",
        "lang/": "jsr:@lykn/lang/",
        "testing": "jsr:@lykn/testing",
        "testing/": "jsr:@lykn/testing/",
        "astring": "npm:astring@^1.9.0"
    },
    "lint": {
        "rules": {
            "exclude": ["no-slow-types"]
        }
    },
    "tasks": {
        "build": "./bin/lykn build",
        "test": "./bin/lykn test",
        "lint": "./bin/lykn lint packages/cold-app test",
        "check": "./bin/lykn build && ./bin/lykn lint packages/cold-app test && ./bin/lykn test"
    }
}
"#,
        ),
        (
            "packages/cold-app/deno.json",
            r#"{
    "name": "@cold-app/cold-app",
    "version": "0.1.0",
    "exports": "./mod.js",
    "lykn": {
        "kind": "runtime"
    }
}
"#,
        ),
        (
            "packages/cold-app/mod.lykn",
            ";; cold-app — created with lykn new\n\n(bind greeting \"Hello from cold-app!\")\n(console:log greeting)\n",
        ),
        (
            "test/mod_test.lykn",
            "(import-macros \"testing\" (test is-equal))\n\n(test \"cold-app: placeholder test\"\n  (is-equal (+ 1 1) 2))\n",
        ),
        (
            "README.md",
            "# cold-app\n\nA [lykn](https://github.com/lykn-lang/lykn) project.\n\n## Quick Start\n\n\x60\x60\x60sh\n./bin/lykn run packages/cold-app/mod.lykn\n./bin/lykn test\n\x60\x60\x60\n\n## License\n\nApache-2.0\n",
        ),
        (
            "LICENSE",
            concat!(
                "Apache License\n",
                "Version 2.0, January 2004\n",
                "http://www.apache.org/licenses/\n\n",
                "Licensed under the Apache License, Version 2.0 (the \"License\");\n",
                "you may not use this file except in compliance with the License.\n",
                "You may obtain a copy of the License at\n\n",
                "http://www.apache.org/licenses/LICENSE-2.0\n\n",
                "Unless required by applicable law or agreed to in writing, software\n",
                "distributed under the License is distributed on an \"AS IS\" BASIS,\n",
                "WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.\n",
                "See the License for the specific language governing permissions and\n",
                "limitations under the License.\n",
            ),
        ),
        (
            ".gitignore",
            ".DS_Store\nnode_modules/\ntarget/\ndist/\nbin/\n*.js.map\nproject.local.json\n",
        ),
    ];
    for (path, bytes) in expected {
        assert_eq!(
            fs::read_to_string(project.join(path)).unwrap(),
            bytes,
            "{path}"
        );
    }

    let installed = project.join("bin/lykn");
    assert_eq!(
        fs::read(&installed).unwrap(),
        fs::read(env!("CARGO_BIN_EXE_lykn")).unwrap()
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&installed).unwrap().permissions().mode() & 0o777,
            0o755
        );
    }
    assert!(!project.join("packages/cold-app/mod.js").exists());

    for args in [
        vec!["--version"],
        vec!["--help"],
        vec!["lint", "packages/cold-app", "test"],
    ] {
        let output = Command::new("./bin/lykn")
            .args(&args)
            .current_dir(&project)
            .env("PATH", "")
            .env("NO_COLOR", "1")
            .env_remove("FORCE_COLOR")
            .stdin(Stdio::null())
            .output()
            .expect("run installed cold CLI");
        assert!(
            output.status.success(),
            "args={args:?} status={:?}\nstdout={}\nstderr={}",
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn usage_name_refusal_and_parent_errors_keep_status_and_diagnostics() {
    let fixture = Fixture::new();
    let missing = fixture.run(&fixture.work, &["new"]);
    assert_eq!(missing.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("required"));

    let invalid = fixture.run(&fixture.work, &["new", "BadName"]);
    assert_eq!(invalid.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(invalid.stderr).unwrap(),
        "error: project name must be kebab-case (lowercase letters, digits, hyphens)\n"
    );

    let existing = fixture.work.join("existing");
    fs::create_dir(&existing).unwrap();
    fs::write(existing.join("keep"), "unchanged").unwrap();
    let refused = fixture.run(&fixture.work, &["new", "existing"]);
    assert_eq!(refused.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(refused.stderr).unwrap(),
        "error: directory './existing' already exists\n"
    );
    assert_eq!(fs::read(existing.join("keep")).unwrap(), b"unchanged");

    let file_parent = fixture.work.join("not-a-directory");
    fs::write(&file_parent, "keep").unwrap();
    let failed = fixture.run(
        &fixture.work,
        &["new", "partial-app", "--path", "not-a-directory"],
    );
    assert_eq!(failed.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&failed.stderr).starts_with("error creating directories: "));
    assert_eq!(fs::read(file_parent).unwrap(), b"keep");
}

#[test]
fn explicit_path_uses_invocation_directory() {
    let fixture = Fixture::new();
    let invocation = fixture.work.join("invocation cwd");
    fs::create_dir_all(&invocation).unwrap();
    let relative = fixture.run(
        &invocation,
        &["new", "relative-app", "--path", "../parent with spaces"],
    );
    assert_eq!(relative.status.code(), Some(0));
    assert!(
        fixture
            .work
            .join("parent with spaces/relative-app/project.json")
            .is_file()
    );

    let absolute_parent = fixture.work.join("absolute parent λ");
    fs::create_dir_all(&absolute_parent).unwrap();
    let absolute = fixture.run(
        &invocation,
        &[
            "new",
            "absolute-app",
            "--path",
            absolute_parent.to_str().unwrap(),
        ],
    );
    assert_eq!(absolute.status.code(), Some(0));
    assert!(absolute_parent.join("absolute-app/project.json").is_file());
}
