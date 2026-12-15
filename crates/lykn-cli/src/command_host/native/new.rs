use clap::{ArgMatches, Args, Command, FromArgMatches};
use std::path::{Path, PathBuf};
use std::process::{Command as ProcessCommand, Stdio};

use super::super::{CommandOutcome, NativeInvocation};

#[derive(Debug, Args)]
pub(crate) struct NewArgs {
    /// Project name (kebab-case)
    name: String,
    /// Parent directory (default: current directory)
    #[arg(long)]
    path: Option<PathBuf>,
}

pub(crate) fn command() -> Command {
    NewArgs::augment_args(Command::new("new").about("Create a new lykn project"))
}

pub(crate) fn handle(
    matches: &ArgMatches,
    context: &NativeInvocation,
) -> Result<CommandOutcome, clap::Error> {
    let args = NewArgs::from_arg_matches(matches)?;
    Ok(run(&args, context))
}

fn check_project_name(name: &str) -> Result<(), &'static str> {
    if name.is_empty() {
        return Err("project name cannot be empty");
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err("project name must be kebab-case (lowercase letters, digits, hyphens)");
    }
    if name.starts_with('-') || name.starts_with(|c: char| c.is_ascii_digit()) {
        return Err("project name must start with a letter");
    }
    Ok(())
}

fn project_json_template(name: &str) -> String {
    format!(
        r#"{{
    "workspace": ["./packages/{name}"],
    "imports": {{
        "{name}/": "./target/lykn/build/{name}/",
        "lang/": "jsr:@lykn/lang/",
        "testing": "jsr:@lykn/testing",
        "testing/": "jsr:@lykn/testing/",
        "astring": "npm:astring@^1.9.0"
    }},
    "lint": {{
        "rules": {{
            "exclude": ["no-slow-types"]
        }}
    }},
    "tasks": {{
        "build": "./bin/lykn build",
        "test": "./bin/lykn test",
        "lint": "./bin/lykn lint packages/{name} test",
        "check": "./bin/lykn build && ./bin/lykn lint packages/{name} test && ./bin/lykn test"
    }}
}}
"#
    )
}

// JSR accepts a LICENSE file in lieu of a license field in deno.json.
fn deno_json_template(name: &str) -> String {
    format!(
        r#"{{
    "name": "@{name}/{name}",
    "version": "0.1.0",
    "exports": "./mod.js",
    "lykn": {{
        "kind": "runtime"
    }}
}}
"#
    )
}

fn mod_lykn_template(name: &str) -> String {
    format!(
        r#";; {name} — created with lykn new

(bind greeting "Hello from {name}!")
(console:log greeting)
"#
    )
}

fn test_template(name: &str) -> String {
    format!(
        r#"(import-macros "testing" (test is-equal))

(test "{name}: placeholder test"
  (is-equal (+ 1 1) 2))
"#
    )
}

fn readme_template(name: &str) -> String {
    format!(
        r#"# {name}

A [lykn](https://github.com/lykn-lang/lykn) project.

## Quick Start

```sh
./bin/lykn run packages/{name}/mod.lykn
./bin/lykn test
```

## License

Apache-2.0
"#
    )
}

const LICENSE_TEMPLATE: &str = "\
                                 Apache License\n\
                           Version 2.0, January 2004\n\
                        http://www.apache.org/licenses/\n\
\n\
   Licensed under the Apache License, Version 2.0 (the \"License\");\n\
   you may not use this file except in compliance with the License.\n\
   You may obtain a copy of the License at\n\
\n\
       http://www.apache.org/licenses/LICENSE-2.0\n\
\n\
   Unless required by applicable law or agreed to in writing, software\n\
   distributed under the License is distributed on an \"AS IS\" BASIS,\n\
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.\n\
   See the License for the specific language governing permissions and\n\
   limitations under the License.\n";

const GITIGNORE_TEMPLATE: &str = ".DS_Store
node_modules/
target/
dist/
bin/
*.js.map
project.local.json
";

fn run(args: &NewArgs, context: &NativeInvocation) -> CommandOutcome {
    if let Err(message) = check_project_name(&args.name) {
        eprintln!("error: {message}");
        return CommandOutcome::new(1);
    }
    let base_display = args.path.as_deref().unwrap_or(Path::new("."));
    let project_display = base_display.join(&args.name);
    let project_resolved = caller_path(&context.cwd, base_display).join(&args.name);
    if project_resolved.exists() {
        eprintln!(
            "error: directory '{}' already exists",
            project_display.display()
        );
        return CommandOutcome::new(1);
    }

    for path in [
        project_resolved.join("packages").join(&args.name),
        project_resolved.join("test"),
        project_resolved.join("bin"),
    ] {
        if let Err(error) = std::fs::create_dir_all(path) {
            eprintln!("error creating directories: {error}");
            return CommandOutcome::new(1);
        }
    }

    let package_resolved = project_resolved.join("packages").join(&args.name);
    let package_display = project_display.join("packages").join(&args.name);
    let writes = [
        (
            project_resolved.join("project.json"),
            project_display.join("project.json"),
            project_json_template(&args.name),
        ),
        (
            package_resolved.join("deno.json"),
            package_display.join("deno.json"),
            deno_json_template(&args.name),
        ),
        (
            package_resolved.join("mod.lykn"),
            package_display.join("mod.lykn"),
            mod_lykn_template(&args.name),
        ),
        (
            project_resolved.join("test/mod_test.lykn"),
            project_display.join("test/mod_test.lykn"),
            test_template(&args.name),
        ),
        (
            project_resolved.join("README.md"),
            project_display.join("README.md"),
            readme_template(&args.name),
        ),
        (
            project_resolved.join("LICENSE"),
            project_display.join("LICENSE"),
            LICENSE_TEMPLATE.to_owned(),
        ),
        (
            project_resolved.join(".gitignore"),
            project_display.join(".gitignore"),
            GITIGNORE_TEMPLATE.to_owned(),
        ),
    ];
    for (path, display_path, content) in writes {
        if let Err(error) = write_file(&path, &display_path, &content) {
            eprintln!("{error}");
            return CommandOutcome::new(1);
        }
    }
    if let Err(error) = install_project_binary(&project_resolved, &project_display) {
        eprintln!("{error}");
        return CommandOutcome::new(1);
    }
    if let Err(error) =
        write_local_testing_overlay_if_available(&project_resolved, &project_display, &context.cwd)
    {
        eprintln!("{error}");
        return CommandOutcome::new(1);
    }
    let _ = ProcessCommand::new("git")
        .args(["init"])
        .current_dir(&project_resolved)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    eprintln!("Created Lykn project: {}", args.name);
    eprintln!();
    eprintln!("Next steps:");
    eprintln!("  cd {}", args.name);
    eprintln!(
        "  ./bin/lykn run packages/{}/mod.lykn   # run the program",
        args.name
    );
    eprintln!("  ./bin/lykn test                            # run the test suite");
    eprintln!();
    eprintln!("To prepare for publishing:");
    eprintln!("  git add .");
    eprintln!(r#"  git commit -m "Initial commit""#);
    eprintln!("  ./bin/lykn dist");
    eprintln!("  ./bin/lykn publish --jsr --dry-run");
    eprintln!("  ./bin/lykn publish --jsr");
    CommandOutcome::new(0)
}

fn caller_path(cwd: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    }
}

fn write_file(path: &Path, display_path: &Path, content: &str) -> Result<(), String> {
    std::fs::write(path, content)
        .map_err(|error| format!("error writing {}: {error}", display_path.display()))
}

fn install_project_binary(project_resolved: &Path, project_display: &Path) -> Result<(), String> {
    let current_exe = std::env::current_exe()
        .map_err(|error| format!("error locating current lykn executable: {error}"))?;
    let target = project_resolved.join("bin/lykn");
    let display_target = project_display.join("bin/lykn");
    std::fs::copy(&current_exe, &target).map_err(|error| {
        format!(
            "error installing project-local lykn binary {}: {error}",
            display_target.display()
        )
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(metadata) = std::fs::metadata(&target) {
            let mut permissions = metadata.permissions();
            permissions.set_mode(0o755);
            std::fs::set_permissions(&target, permissions).map_err(|error| {
                format!(
                    "error setting executable permissions on {}: {error}",
                    display_target.display()
                )
            })?;
        }
    }
    Ok(())
}

fn write_local_testing_overlay_if_available(
    project_resolved: &Path,
    project_display: &Path,
    invocation_cwd: &Path,
) -> Result<(), String> {
    let Some(testing_dir) = find_local_testing_package(invocation_cwd) else {
        return Ok(());
    };
    let mut testing_value = testing_dir.to_string_lossy().into_owned();
    if !testing_value.ends_with('/') {
        testing_value.push('/');
    }
    let entries = [
        ("testing".to_string(), testing_value.clone()),
        ("testing/".to_string(), testing_value),
    ];
    lykn_cli::config::write_overlay_with_display_root(project_resolved, project_display, &entries)
        .map_err(|error| {
            format!(
                "error writing local testing overlay {}: {error}",
                project_display.join("project.local.json").display()
            )
        })
}

fn find_local_testing_package(invocation_cwd: &Path) -> Option<PathBuf> {
    let mut starts = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        starts.push(exe);
    }
    starts.push(invocation_cwd.to_path_buf());
    for start in starts {
        for dir in start.ancestors() {
            let candidate = dir.join("packages").join("testing");
            if candidate.join("mod.lykn").is_file() && candidate.join("macros.js").is_file() {
                return Some(candidate.canonicalize().unwrap_or(candidate));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command_host::{CommandCatalogue, CommandInvocation, NativeInvocation};
    use clap::CommandFactory;
    use std::fs;

    #[test]
    fn valid_project_names() {
        assert!(check_project_name("my-app").is_ok());
        assert!(check_project_name("hello").is_ok());
        assert!(check_project_name("app2").is_ok());
        assert!(check_project_name("a").is_ok());
        assert!(check_project_name("a-").is_ok());
    }

    #[test]
    fn empty_name_rejected() {
        assert!(check_project_name("").is_err());
    }

    #[test]
    fn uppercase_rejected() {
        assert!(check_project_name("MyApp").is_err());
    }

    #[test]
    fn leading_hyphen_rejected() {
        assert!(check_project_name("-app").is_err());
    }

    #[test]
    fn leading_digit_rejected() {
        assert!(check_project_name("3app").is_err());
    }

    #[test]
    fn special_chars_rejected() {
        assert!(check_project_name("my_app").is_err());
        assert!(check_project_name("my.app").is_err());
        assert!(check_project_name("my app").is_err());
    }

    #[test]
    fn project_json_template_includes_name() {
        let template = project_json_template("my-app");
        assert!(template.contains("./packages/my-app"));
        assert!(template.contains("\"my-app/\""));
    }

    #[test]
    fn deno_json_template_includes_name() {
        let template = deno_json_template("my-app");
        assert!(template.contains("@my-app/my-app"));
        assert!(template.contains("0.1.0"));
    }

    #[test]
    fn mod_lykn_template_includes_name() {
        let template = mod_lykn_template("my-app");
        assert!(template.contains("my-app"));
        assert!(template.contains("Hello from"));
    }

    #[test]
    fn registered_new_handler_returns_outcome_using_invocation_cwd() {
        let temp = tempfile::tempdir().unwrap();
        let cwd = temp.path().join("invocation cwd");
        fs::create_dir(&cwd).unwrap();
        assert_ne!(cwd, std::env::current_dir().unwrap());
        let caller_testing = cwd.join("packages/testing");
        fs::create_dir_all(&caller_testing).unwrap();
        fs::write(caller_testing.join("mod.lykn"), "").unwrap();
        fs::write(caller_testing.join("macros.js"), "").unwrap();

        let catalogue = CommandCatalogue::from_runtime(crate::Cli::command());
        let registration = catalogue.native_registration("new").unwrap();
        let matches = catalogue
            .runtime_command()
            .try_get_matches_from(["lykn", "new", "invoked-app", "--path", "relative parent"])
            .unwrap();
        let (_, new_matches) = matches.subcommand().unwrap();
        let outcome = catalogue
            .execute(CommandInvocation::Native {
                registration,
                matches: new_matches,
                context: NativeInvocation { cwd: cwd.clone() },
            })
            .unwrap();
        assert_eq!(outcome.exit_code(), 0);
        assert!(
            cwd.join("relative parent/invoked-app/project.json")
                .is_file()
        );
        let project = cwd.join("relative parent/invoked-app");
        let executable_testing = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join("packages/testing")
            .canonicalize()
            .unwrap();
        let testing_value = format!("{}/", executable_testing.display());
        let expected_overlay = format!(
            "{{\n    \"imports\": {{\n        \"testing\": \"{testing_value}\",\n        \"testing/\": \"{testing_value}\"\n    }}\n}}\n"
        );
        assert_eq!(
            fs::read_to_string(project.join("project.local.json")).unwrap(),
            expected_overlay
        );

        let invalid = catalogue
            .runtime_command()
            .try_get_matches_from(["lykn", "new", "BadName"])
            .unwrap();
        let (_, invalid_matches) = invalid.subcommand().unwrap();
        let outcome = catalogue
            .execute(CommandInvocation::Native {
                registration,
                matches: invalid_matches,
                context: NativeInvocation { cwd },
            })
            .unwrap();
        assert_eq!(outcome.exit_code(), 1);
    }
}
