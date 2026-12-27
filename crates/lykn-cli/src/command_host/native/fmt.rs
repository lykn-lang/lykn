use clap::{ArgMatches, Args, Command, FromArgMatches};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use super::super::{CommandOutcome, NativeInvocation};

#[derive(Debug, Args)]
pub(crate) struct FmtArgs {
    /// Files to format
    files: Vec<PathBuf>,
    /// Write formatted output back to file
    #[arg(short, long)]
    write: bool,
    /// Check formatting without writing (exit 1 if unformatted)
    #[arg(short, long)]
    check: bool,
    /// Insert proven :returns annotations in the preview (use --write to save)
    #[arg(long)]
    add_missing_returns: bool,
    /// Maximum display columns (overrides fmt.lineWidth in project.json)
    #[arg(long, value_name = "N")]
    line_width: Option<NonZeroUsize>,
}

pub(crate) fn command() -> Command {
    FmtArgs::augment_args(Command::new("fmt").about("Format .lykn files"))
}

pub(crate) fn handle(
    matches: &ArgMatches,
    context: &NativeInvocation,
) -> Result<CommandOutcome, clap::Error> {
    let args = FmtArgs::from_arg_matches(matches)?;
    Ok(run(&args, context))
}

fn run(args: &FmtArgs, context: &NativeInvocation) -> CommandOutcome {
    if args.files.is_empty() {
        eprintln!("Usage: lykn fmt <file.lykn>");
        return CommandOutcome::new(1);
    }

    let width = match resolve_width(args.line_width, &context.cwd) {
        Ok(width) => width,
        Err(message) => {
            eprintln!("error: {message}");
            return CommandOutcome::new(1);
        }
    };

    let mut unformatted = 0;
    for path in &args.files {
        let file = caller_path(&context.cwd, path);
        let source = match std::fs::read_to_string(&file) {
            Ok(source) => source,
            Err(error) => {
                eprintln!("error reading {}: {error}", path.display());
                return CommandOutcome::new(1);
            }
        };
        let formatted = if args.add_missing_returns {
            crate::return_annotations::format(&source, &file, width)
        } else {
            lykn_cli::formatter::format_source_with_width(&source, width)
                .map_err(crate::compile::CompileError::from)
        };
        let formatted = match formatted {
            Ok(formatted) => formatted,
            Err(error) => {
                eprintln!("{}: {error}", path.display());
                return CommandOutcome::new(1);
            }
        };

        if args.check {
            if source != formatted {
                eprintln!("{}: not formatted", path.display());
                unformatted += 1;
            }
        } else if args.write {
            if let Err(error) = std::fs::write(&file, &formatted) {
                eprintln!("error writing {}: {error}", path.display());
                return CommandOutcome::new(1);
            }
            eprintln!("{}: formatted", path.display());
        } else {
            print!("{formatted}");
        }
    }

    if args.check && unformatted > 0 {
        eprintln!("{unformatted} file(s) not formatted");
        CommandOutcome::new(1)
    } else {
        CommandOutcome::new(0)
    }
}

fn resolve_width(explicit: Option<NonZeroUsize>, cwd: &Path) -> Result<NonZeroUsize, String> {
    if let Some(width) = explicit {
        return Ok(width);
    }
    let Some(root) = lykn_cli::util::walk_up_find(cwd, |dir| dir.join("project.json").is_file())
    else {
        return Ok(lykn_cli::formatter::DEFAULT_LINE_WIDTH);
    };
    let path = root.join("project.json");
    let project: serde_json::Value =
        lykn_cli::util::read_json_file(&path).map_err(|error| error.to_string())?;
    let Some(project) = project.as_object() else {
        return Err(format!("{}: expected a JSON object", path.display()));
    };
    let Some(fmt) = project.get("fmt") else {
        return Ok(lykn_cli::formatter::DEFAULT_LINE_WIDTH);
    };
    let Some(fmt) = fmt.as_object() else {
        return Err(format!("{}: fmt must be a JSON object", path.display()));
    };
    let Some(value) = fmt.get("lineWidth") else {
        return Ok(lykn_cli::formatter::DEFAULT_LINE_WIDTH);
    };
    value
        .as_u64()
        .and_then(|value| usize::try_from(value).ok())
        .and_then(NonZeroUsize::new)
        .ok_or_else(|| {
            format!(
                "{}: fmt.lineWidth must be a positive machine-representable integer",
                path.display()
            )
        })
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
    fn registered_fmt_handler_returns_success_after_writing_expected_bytes() {
        let temp = tempfile::tempdir().unwrap();
        let source = "(define greeting   \"雪\")";
        let expected = "(define greeting \"雪\")";
        fs::write(temp.path().join("sample.lykn"), source).unwrap();

        let catalogue = crate::command_host::CommandCatalogue::from_runtime(crate::Cli::command());
        let registration = catalogue.native_registration("fmt").unwrap();
        let matches = catalogue
            .runtime_command()
            .try_get_matches_from(["lykn", "fmt", "--write", "sample.lykn"])
            .unwrap();
        let (_, fmt_matches) = matches.subcommand().unwrap();
        let outcome = catalogue
            .execute(crate::command_host::CommandInvocation::Native {
                registration,
                matches: fmt_matches,
                context: NativeInvocation {
                    cwd: temp.path().to_path_buf(),
                },
            })
            .unwrap();

        assert_eq!(outcome.exit_code(), 0);
        assert_eq!(
            fs::read_to_string(temp.path().join("sample.lykn")).unwrap(),
            expected
        );
    }
}
