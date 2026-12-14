use clap::{ArgMatches, Args, Command, FromArgMatches};
use std::path::{Path, PathBuf};

use super::super::{CommandOutcome, NativeInvocation};

#[derive(Debug, Args)]
pub(crate) struct LintArgs {
    /// Files or directories to lint (`.lykn` discovered recursively;
    /// `.lyk` kernel files are exempt)
    paths: Vec<String>,
    /// Output format: `json` for machine-readable findings (default: text)
    #[arg(long)]
    format: Option<String>,
}

pub(crate) fn command() -> Command {
    LintArgs::augment_args(
        Command::new("lint").about("Lint lykn source (.lykn) for idiom/style issues"),
    )
}

pub(crate) fn handle(
    matches: &ArgMatches,
    context: &NativeInvocation,
) -> Result<CommandOutcome, clap::Error> {
    let args = LintArgs::from_arg_matches(matches)?;
    Ok(run(&args, context))
}

struct LintFile {
    display: PathBuf,
    resolved: PathBuf,
}

fn run(args: &LintArgs, context: &NativeInvocation) -> CommandOutcome {
    if args.paths.is_empty() {
        eprintln!("usage: lykn lint <paths…>  (files or directories; --format=json)");
        return CommandOutcome::new(2);
    }
    let json = match args.format.as_deref() {
        None | Some("text") => false,
        Some("json") => true,
        Some(other) => {
            eprintln!("error: unknown --format '{other}' (expected 'text' or 'json')");
            return CommandOutcome::new(2);
        }
    };

    let mut files = Vec::new();
    for operand in &args.paths {
        let display_operand = PathBuf::from(operand);
        let resolved_operand = caller_path(&context.cwd, &display_operand);
        if resolved_operand.is_file() {
            if resolved_operand
                .extension()
                .is_some_and(|ext| ext == "lykn")
            {
                files.push(LintFile {
                    display: display_operand,
                    resolved: resolved_operand,
                });
            } else if resolved_operand.extension().is_some_and(|ext| ext == "lyk") {
                // Kernel files are exempt; preserve the original silent skip.
            } else {
                eprintln!("error: not a .lykn file: {}", display_operand.display());
                return CommandOutcome::new(2);
            }
        } else if resolved_operand.is_dir() {
            let discovered =
                lykn_cli::util::collect_files_recursive(&resolved_operand, |path: &Path| {
                    path.extension().is_some_and(|ext| ext == "lykn")
                });
            for resolved in discovered {
                let suffix = resolved
                    .strip_prefix(&resolved_operand)
                    .expect("recursive discovery stays under its operand");
                files.push(LintFile {
                    display: display_operand.join(suffix),
                    resolved,
                });
            }
        } else {
            eprintln!("error: path does not exist: {}", display_operand.display());
            return CommandOutcome::new(2);
        }
    }
    files.sort_by(|left: &LintFile, right: &LintFile| left.display.cmp(&right.display));

    let mut findings: Vec<crate::lint::LintFinding> = Vec::new();
    for file in &files {
        let source = match std::fs::read_to_string(&file.resolved) {
            Ok(source) => source,
            Err(error) => {
                eprintln!("error reading {}: {error}", file.display.display());
                return CommandOutcome::new(2);
            }
        };
        let file_str = file.display.to_string_lossy();
        match crate::lint::lint_source(&source, &file_str) {
            Ok(file_findings) => findings.extend(file_findings),
            Err(error) => {
                eprintln!(
                    "{}: cannot lint (parse error): {error}",
                    file.display.display()
                );
                return CommandOutcome::new(2);
            }
        }
    }

    if json {
        println!("{}", crate::lint::to_json(&findings));
    } else {
        for finding in &findings {
            println!("{}", crate::lint::render_text(finding));
        }
        let errors = findings
            .iter()
            .filter(|finding| {
                finding.diagnostic.severity == lykn_lang::diagnostics::Severity::Error
            })
            .count();
        let warnings = findings.len() - errors;
        if findings.is_empty() {
            eprintln!("✓ no lint findings ({} file(s))", files.len());
        } else {
            eprintln!(
                "\n{} finding(s): {} error(s), {} warning(s)",
                findings.len(),
                errors,
                warnings
            );
        }
    }

    CommandOutcome::new(if findings.is_empty() { 0 } else { 1 })
}

fn caller_path(cwd: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;
    use std::fs;

    #[test]
    fn registered_lint_handler_returns_all_outcomes_from_invocation_cwd() {
        let temp = tempfile::tempdir().unwrap();
        assert_ne!(temp.path(), std::env::current_dir().unwrap());
        fs::write(temp.path().join("clean.lykn"), "").unwrap();
        fs::write(
            temp.path().join("finding.lykn"),
            "(bind fs (require \"fs\"))\n",
        )
        .unwrap();

        let catalogue = crate::command_host::CommandCatalogue::from_runtime(crate::Cli::command());
        let registration = catalogue.native_registration("lint").unwrap();
        for (args, expected) in [
            (vec!["lykn", "lint", "clean.lykn"], 0),
            (vec!["lykn", "lint", "finding.lykn"], 1),
            (vec!["lykn", "lint", "missing.lykn"], 2),
        ] {
            let matches = catalogue
                .runtime_command()
                .try_get_matches_from(args)
                .unwrap();
            let (_, lint_matches) = matches.subcommand().unwrap();
            let outcome = catalogue
                .execute(crate::command_host::CommandInvocation::Native {
                    registration,
                    matches: lint_matches,
                    context: NativeInvocation {
                        cwd: temp.path().to_path_buf(),
                    },
                })
                .unwrap();
            assert_eq!(outcome.exit_code(), expected);
        }
    }
}
