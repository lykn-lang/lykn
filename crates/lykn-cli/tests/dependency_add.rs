//! Real add preparation against isolated project roots and Deno.
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use tempfile::TempDir;

struct Fixture {
    _temp: TempDir,
    root: PathBuf,
    parent: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::Builder::new()
            .prefix("lykn add ")
            .tempdir()
            .unwrap();
        let parent = temp.path().canonicalize().unwrap();
        let root = parent.join("project space λ");
        fs::create_dir_all(&root).unwrap();
        Self {
            _temp: temp,
            root,
            parent,
        }
    }

    fn write(&self, path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn project(&self, settings: &str) {
        self.write(
            &self.root.join("project.json"),
            &format!("{{\n    \"imports\": {{}},\n    {settings}\n}}\n"),
        );
    }

    fn command(&self, cwd: &Path) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_lykn"));
        cmd.current_dir(cwd)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap())
            .env("HOME", &self.parent)
            .env("TMPDIR", &self.parent)
            .env("NO_COLOR", "1")
            .env("DENO_NO_UPDATE_CHECK", "1")
            .stdin(Stdio::null());
        if let Some(cache) = std::env::var_os("DENO_DIR") {
            cmd.env("DENO_DIR", cache);
        } else {
            cmd.env("DENO_DIR", self.parent.join("deno-cache"));
        }
        cmd
    }

    fn add(&self, cwd: &Path, spec: &str) -> Output {
        let mut command = self.command(cwd);
        if spec.starts_with("npm:@tursodatabase/database@")
            && let Some(cache) = std::env::var_os("LYKN_TURSO_DENO_DIR")
        {
            command.env("DENO_DIR", cache);
        }
        command.args(["add", spec]).output().unwrap()
    }

    fn config(&self) -> Value {
        serde_json::from_str(&fs::read_to_string(self.root.join("project.json")).unwrap()).unwrap()
    }

    fn assert_pair(&self, name: &str, spec: &str) {
        let config = self.config();
        assert_eq!(config["imports"][name], spec);
        assert_eq!(config["imports"][format!("{name}/")], format!("{spec}/"));
    }
}

fn success(out: &Output) {
    assert!(
        out.status.success(),
        "status={} stdout={} stderr={}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn failure(out: &Output, code: i32, message: &str) {
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(code), "{stderr}");
    assert!(stderr.contains(message), "{stderr}");
}

#[test]
fn fixed_turso_uses_owner_auto_under_parent_manual() {
    let f = Fixture::new();
    f.project("\"nodeModulesDir\": \"auto\"");
    let parent_config = f.parent.join("deno.json");
    let parent_lock = f.parent.join("deno.lock");
    f.write(&parent_config, "{\"nodeModulesDir\":\"manual\"}\n");
    f.write(&parent_lock, "parent lock sentinel\n");
    let before = (
        fs::read(&parent_config).unwrap(),
        fs::read(&parent_lock).unwrap(),
    );
    let out = f.add(&f.root, "npm:@tursodatabase/database@0.8.4");
    success(&out);
    f.assert_pair(
        "@tursodatabase/database",
        "npm:@tursodatabase/database@0.8.4",
    );
    assert!(f.root.join("node_modules/@tursodatabase/database").exists());
    assert!(f.root.join("deno.lock").is_file());
    assert_eq!(
        before,
        (
            fs::read(parent_config).unwrap(),
            fs::read(parent_lock).unwrap()
        )
    );
    assert!(!f.root.join("deno.json").exists());
}

#[test]
fn clean_astring_repeat_preserves_order_and_runs_consumer() {
    let f = Fixture::new();
    f.project("\"nodeModulesDir\": \"auto\",\n    \"tasks\": {\"keep\": \"unchanged\"}");
    let first = f.add(&f.root, "npm:astring@1.9.0");
    success(&first);
    f.assert_pair("astring", "npm:astring@1.9.0");
    let after = fs::read(f.root.join("project.json")).unwrap();
    success(&f.add(&f.root, "npm:astring@1.9.0"));
    assert_eq!(after, fs::read(f.root.join("project.json")).unwrap());
    assert_eq!(f.config()["tasks"]["keep"], "unchanged");
    assert!(!f.root.join("deno.json").exists());
    f.write(
        &f.root.join("main.lykn"),
        "(import \"astring\" (generate))\n(console:log (generate (obj :type \"Literal\" :value 42)))\n",
    );
    let out = f
        .command(&f.root)
        .args(["run", "--no-prompt", "main.lykn"])
        .output()
        .unwrap();
    success(&out);
    assert_eq!(out.stdout, b"42\n");
}

#[test]
fn nested_invocation_uses_nearest_project_and_native_paths() {
    let f = Fixture::new();
    f.project("\"nodeModulesDir\": \"auto\",\n    \"workspace\": [\"./packages/member\"]");
    let member = f.root.join("packages/member");
    let nested = member.join("nested λ");
    fs::create_dir_all(&nested).unwrap();
    let member_config = member.join("deno.json");
    let member_lock = member.join("deno.lock");
    let parent_config = f.parent.join("project.json");
    let parent_lock = f.parent.join("deno.lock");
    f.write(
        &member_config,
        "{\"name\":\"@fixture/member\",\"version\":\"1.0.0\",\"exports\":\"./mod.js\"}\n",
    );
    f.write(&member_lock, "member lock sentinel\n");
    f.write(&parent_config, "{\"imports\":{}}\n");
    f.write(&parent_lock, "parent lock sentinel\n");
    let before = (
        fs::read(&member_config).unwrap(),
        fs::read(&member_lock).unwrap(),
        fs::read(&parent_config).unwrap(),
        fs::read(&parent_lock).unwrap(),
    );
    success(&f.add(&nested, "npm:astring@1.9.0"));
    f.assert_pair("astring", "npm:astring@1.9.0");
    assert!(f.root.join("node_modules/astring").exists());
    assert_eq!(
        before,
        (
            fs::read(member_config).unwrap(),
            fs::read(member_lock).unwrap(),
            fs::read(parent_config).unwrap(),
            fs::read(parent_lock).unwrap()
        )
    );
    assert!(!nested.join("node_modules").exists());
}

#[test]
fn latest_ignores_invalid_ambient_config_and_pins_resolved_version() {
    let f = Fixture::new();
    f.project("\"nodeModulesDir\": \"auto\"");
    let ambient = f.parent.join("deno.json");
    f.write(&ambient, "invalid json {\n");
    let out = f.add(&f.root, "npm:astring");
    success(&out);
    let config = f.config();
    let pin = config["imports"]["astring"].as_str().unwrap();
    let version = pin.strip_prefix("npm:astring@").unwrap();
    assert_eq!(version.split('.').count(), 3, "{pin}");
    assert!(
        version.split('.').all(|part| part.parse::<u32>().is_ok()),
        "{pin}"
    );
    f.assert_pair("astring", pin);
    assert_eq!(fs::read_to_string(ambient).unwrap(), "invalid json {\n");
    eprintln!("observed latest identity: {pin}");
}

#[test]
fn owner_manual_still_rejects_npm_and_leaves_written_pin() {
    let f = Fixture::new();
    f.project("\"nodeModulesDir\": \"manual\"");
    f.write(
        &f.parent.join("deno.json"),
        "{\"nodeModulesDir\":\"auto\"}\n",
    );
    let out = f.add(&f.root, "npm:@tursodatabase/database@0.8.4");
    failure(&out, 1, "did not resolve");
    assert!(String::from_utf8_lossy(&out.stderr).contains("manual"));
    f.assert_pair(
        "@tursodatabase/database",
        "npm:@tursodatabase/database@0.8.4",
    );
    assert!(!f.root.join("node_modules").exists());
}

#[test]
fn malformed_missing_project_and_missing_package_have_distinct_state() {
    let f = Fixture::new();
    f.project("\"nodeModulesDir\": \"auto\"");
    let original = fs::read(f.root.join("project.json")).unwrap();
    failure(&f.add(&f.root, "npm:astring@"), 2, "empty version");
    assert_eq!(original, fs::read(f.root.join("project.json")).unwrap());
    failure(&f.add(&f.parent, "npm:astring@1.9.0"), 2, "no project.json");
    let out = f.add(&f.root, "npm:lykn-p12-missing-package-261217-cc01@1.0.0");
    failure(&out, 1, "did not resolve");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("npm package 'lykn-p12-missing-package-261217-cc01' does not exist"),
        "{stderr}"
    );
    f.assert_pair(
        "lykn-p12-missing-package-261217-cc01",
        "npm:lykn-p12-missing-package-261217-cc01@1.0.0",
    );
}

#[test]
fn raw_overlay_and_lock_settings_remain_owner_controlled() {
    for lock in ["default", "custom", "disabled"] {
        let f = Fixture::new();
        let setting = match lock {
            "custom" => "\"lock\": {\"path\": \"locks/custom.lock\"},",
            "disabled" => "\"lock\": false,",
            _ => "",
        };
        fs::create_dir_all(f.root.join("locks")).unwrap();
        f.project(&format!("{setting}\n    \"nodeModulesDir\": \"auto\""));
        let overlay = f.root.join("project.local.json");
        let effective = f.root.join("target/lykn/project.effective.json");
        f.write(&overlay, "{\"imports\":{\"astring\":\"./local.js\"}}\n");
        f.write(&effective, "effective sentinel\n");
        let overlay_before = fs::read(&overlay).unwrap();
        let effective_before = fs::read(&effective).unwrap();
        success(&f.add(&f.root, "npm:astring@1.9.0"));
        f.assert_pair("astring", "npm:astring@1.9.0");
        assert_eq!(overlay_before, fs::read(overlay).unwrap());
        assert_eq!(effective_before, fs::read(effective).unwrap());
        assert_eq!(f.root.join("deno.lock").exists(), lock == "default");
        assert_eq!(f.root.join("locks/custom.lock").exists(), lock == "custom");
        eprintln!(
            "lock={lock}, node_modules={}",
            f.root.join("node_modules").exists()
        );
    }
}
