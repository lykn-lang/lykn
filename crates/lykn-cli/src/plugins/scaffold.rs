//! Bundled source-only provider used by `lykn plugin create`.

use super::{CommandName, PluginCommand, PluginError, Provider, launch};
use crate::compile::{CompileError, compile_source};
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use tempfile::{TempDir, tempdir};

const LIBRARY_SOURCE: &str =
    include_str!("../../bundled/plugin-create/packages/plugin-create/mod.lykn");
const CLI_SOURCE: &str =
    include_str!("../../bundled/plugin-create/packages/plugin-create/cli.lykn");

#[derive(Debug, thiserror::Error)]
pub(crate) enum CreateError {
    #[error("invalid plugin project name: {0}")]
    Name(String),
    #[error("cannot resolve plugin destination parent {}: {source}", path.display())]
    Parent {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("plugin parent is not a directory: {}", path.display())]
    NotDirectory { path: PathBuf },
    #[error("cannot represent scoped path as UTF-8: {}", path.display())]
    PathEncoding { path: PathBuf },
    #[error("cannot create temporary plugin runtime resources: {0}")]
    Temp(#[source] io::Error),
    #[error("cannot prepare embedded plugin runtime resource {}: {source}", path.display())]
    Resource {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot compile bundled plugin source: {0}")]
    Compile(#[from] CompileError),
    #[error("{0}")]
    Launch(#[from] PluginError),
    #[error("invalid built-in command name: {0}")]
    BuiltinName(&'static str),
}

impl CreateError {
    pub(crate) fn exit_code(&self) -> i32 {
        match self {
            Self::Name(_)
            | Self::Parent { .. }
            | Self::NotDirectory { .. }
            | Self::PathEncoding { .. } => 2,
            Self::Launch(PluginError::ContextPath { .. } | PluginError::Configuration { .. }) => 2,
            Self::Temp(_)
            | Self::Resource { .. }
            | Self::Compile(_)
            | Self::Launch(_)
            | Self::BuiltinName(_) => 1,
        }
    }
}

/// Validate the CLI name before deriving a narrowly scoped destination grant.
/// The Lykn generator repeats this check at its own public boundary.
pub(crate) fn parse_name(value: &str) -> Result<String, String> {
    CommandName::parse(value)
        .map(|_| value.to_owned())
        .map_err(str::to_owned)
}

pub(crate) fn create(
    name: &str,
    requested_parent: Option<&Path>,
    invocation_cwd: &Path,
    context_root: &Path,
    lykn_executable: &Path,
) -> Result<ExitStatus, CreateError> {
    CommandName::parse(name).map_err(|error| CreateError::Name(error.to_owned()))?;
    let parent_candidate = requested_parent.map_or_else(
        || invocation_cwd.to_path_buf(),
        |path| {
            if path.is_absolute() {
                path.to_path_buf()
            } else {
                invocation_cwd.join(path)
            }
        },
    );
    let parent = parent_candidate
        .canonicalize()
        .map_err(|source| CreateError::Parent {
            path: parent_candidate,
            source,
        })?;
    if !parent.is_dir() {
        return Err(CreateError::NotDirectory { path: parent });
    }
    let destination = parent.join(name);

    let resources = tempdir().map_err(CreateError::Temp)?;
    prepare_resources(&resources)?;

    let read_scope = permission_path(resources.path())?;
    let write_scope = permission_path(&destination)?;
    let program = resources.path().join("cli.js");
    let mut args = vec![
        OsString::from("run"),
        OsString::from("--no-config"),
        OsString::from("--no-lock"),
        OsString::from("--no-prompt"),
        OsString::from(format!("--allow-read={read_scope}")),
        OsString::from(format!("--allow-write={write_scope}")),
        OsString::from("--allow-env=LYKN,LYKN_PLUGIN_CONTEXT"),
        program.into_os_string(),
    ];
    args.extend([
        OsString::from("create"),
        OsString::from(name),
        OsString::from("--path"),
        parent.as_os_str().to_owned(),
    ]);
    let command_name = CommandName::parse("plugin").map_err(CreateError::BuiltinName)?;
    let plugin = PluginCommand {
        name: command_name,
        summary: "Create a bundled Lykn plugin project".to_owned(),
        provider: Provider::Executable {
            program: PathBuf::from("deno"),
            args,
        },
    };

    // Keep the resource owner alive until the shared foreground launcher has
    // waited for Deno. It drops here before dispatch reaches process::exit.
    let status = launch(&plugin, context_root, invocation_cwd, lykn_executable, &[])?;
    drop(resources);
    Ok(status)
}

fn permission_path(path: &Path) -> Result<String, CreateError> {
    let text = path.to_str().ok_or_else(|| CreateError::PathEncoding {
        path: path.to_path_buf(),
    })?;
    Ok(text.replace(',', ",,"))
}

fn prepare_resources(resources: &TempDir) -> Result<(), CreateError> {
    let library = compile_source(LIBRARY_SOURCE, Some(Path::new("mod.lykn")), false, false)?;
    let cli = compile_source(CLI_SOURCE, Some(Path::new("cli.lykn")), false, false)?;
    write_resource(resources.path(), "mod.js", library.as_bytes())?;
    write_resource(resources.path(), "cli.js", cli.as_bytes())?;
    let templates = resources.path().join("templates");
    fs::create_dir(&templates).map_err(|source| CreateError::Resource {
        path: templates.clone(),
        source,
    })?;
    for (name, contents) in [
        (
            "project.json",
            include_bytes!(
                "../../bundled/plugin-create/packages/plugin-create/templates/project.json"
            )
            .as_slice(),
        ),
        (
            "package-deno.json",
            include_bytes!(
                "../../bundled/plugin-create/packages/plugin-create/templates/package-deno.json"
            )
            .as_slice(),
        ),
        (
            "package-mod.lykn.tmpl",
            include_bytes!(
                "../../bundled/plugin-create/packages/plugin-create/templates/package-mod.lykn.tmpl"
            )
            .as_slice(),
        ),
        (
            "package-cli.lykn.tmpl",
            include_bytes!(
                "../../bundled/plugin-create/packages/plugin-create/templates/package-cli.lykn.tmpl"
            )
            .as_slice(),
        ),
        (
            "mod_test.lykn.tmpl",
            include_bytes!(
                "../../bundled/plugin-create/packages/plugin-create/templates/mod_test.lykn.tmpl"
            )
            .as_slice(),
        ),
        (
            "README.md",
            include_bytes!(
                "../../bundled/plugin-create/packages/plugin-create/templates/README.md"
            )
            .as_slice(),
        ),
        (
            "LICENSE",
            include_bytes!("../../bundled/plugin-create/packages/plugin-create/templates/LICENSE")
                .as_slice(),
        ),
        (
            "gitignore",
            include_bytes!(
                "../../bundled/plugin-create/packages/plugin-create/templates/gitignore"
            )
            .as_slice(),
        ),
        (
            "greeting.txt",
            include_bytes!(
                "../../bundled/plugin-create/packages/plugin-create/templates/greeting.txt"
            )
            .as_slice(),
        ),
    ] {
        write_resource(&templates, name, contents)?;
    }
    Ok(())
}

fn write_resource(root: &Path, name: &str, contents: &[u8]) -> Result<(), CreateError> {
    let path = root.join(name);
    fs::write(&path, contents).map_err(|source| CreateError::Resource { path, source })
}
