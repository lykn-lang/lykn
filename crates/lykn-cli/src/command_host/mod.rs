//! One owned view of the CLI's runtime commands and static help catalogue.

use clap::Command;
use std::collections::{BTreeMap, BTreeSet};

use crate::plugins::{Discovery, ProviderBackend};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CommandOrigin {
    Core,
    Shipped,
    Project,
    Host,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CommandBackend {
    Core,
    Legacy,
    Executable,
    LyknProject,
    Package,
    Help,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CommandEntry {
    name: String,
    aliases: BTreeSet<String>,
    summary: String,
    pub(crate) origin: CommandOrigin,
    pub(crate) backend: CommandBackend,
}

impl CommandEntry {
    fn new(
        name: String,
        aliases: BTreeSet<String>,
        summary: String,
        origin: CommandOrigin,
        backend: CommandBackend,
    ) -> Self {
        Self {
            name,
            aliases,
            summary,
            origin,
            backend,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct CommandCatalogue {
    runtime: Command,
    entries: BTreeMap<String, CommandEntry>,
    protected: BTreeSet<String>,
}

impl CommandCatalogue {
    pub(crate) fn from_runtime(command: Command) -> Self {
        let runtime = sort_tree(command);
        let mut entries = BTreeMap::new();
        let mut protected = BTreeSet::new();
        for command in runtime.get_subcommands() {
            let name = command.get_name().to_owned();
            let aliases = command
                .get_all_aliases()
                .map(str::to_owned)
                .collect::<BTreeSet<_>>();
            let (origin, backend) = match name.as_str() {
                "help" => (CommandOrigin::Host, CommandBackend::Help),
                "check" | "compile" | "run" => (CommandOrigin::Core, CommandBackend::Core),
                _ => (CommandOrigin::Shipped, CommandBackend::Legacy),
            };
            let entry = CommandEntry::new(
                name.clone(),
                aliases.clone(),
                command
                    .get_about()
                    .map(ToString::to_string)
                    .unwrap_or_default(),
                origin,
                backend,
            );
            protected.insert(name.clone());
            for alias in &aliases {
                protected.insert(alias.clone());
            }
            entries.insert(name, entry.clone());
            for alias in aliases {
                entries.insert(alias, entry.clone());
            }
        }
        Self {
            runtime,
            entries,
            protected,
        }
    }

    pub(crate) fn include_project_metadata(&mut self, discovery: &Discovery) {
        for metadata in discovery.metadata() {
            let backend = match metadata.backend {
                ProviderBackend::Executable => CommandBackend::Executable,
                ProviderBackend::LyknProject => CommandBackend::LyknProject,
                ProviderBackend::Package => CommandBackend::Package,
            };
            self.entries.insert(
                metadata.name.to_owned(),
                CommandEntry::new(
                    metadata.name.to_owned(),
                    BTreeSet::new(),
                    metadata.summary.to_owned(),
                    CommandOrigin::Project,
                    backend,
                ),
            );
        }
    }

    pub(crate) fn protected_names(&self) -> &BTreeSet<String> {
        &self.protected
    }

    pub(crate) fn entry(&self, name: &str) -> Option<&CommandEntry> {
        self.entries.get(name)
    }

    pub(crate) fn runtime_command(&self) -> Command {
        self.runtime.clone()
    }

    pub(crate) fn builtins_only_command(&self) -> Command {
        let mut command = self
            .runtime
            .clone()
            .external_subcommand_value_parser(None::<clap::builder::ValueParser>)
            .allow_external_subcommands(false);
        command.build();
        debug_assert!(command.get_external_subcommand_value_parser().is_none());
        command
    }

    pub(crate) fn root_help(&self) -> String {
        let mut command = self.runtime.clone();
        for entry in self
            .entries
            .values()
            .filter(|entry| entry.origin == CommandOrigin::Project)
        {
            command =
                command.subcommand(Command::new(entry.name.clone()).about(entry.summary.clone()));
        }
        let mut command = sort_tree(command);
        command.render_help().to_string()
    }
}

fn sort_tree(mut command: Command) -> Command {
    command.build();
    command = command.display_order(0);
    command.mut_subcommands(sort_tree)
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn built_in_inventory_is_reflected_from_the_prepared_clap_tree() {
        let catalogue = CommandCatalogue::from_runtime(crate::Cli::command());
        let core = ["check", "compile", "run"]
            .into_iter()
            .collect::<BTreeSet<_>>();
        let mut seen_core = BTreeSet::new();
        let mut seen_shipped = BTreeSet::new();
        let mut seen_host = BTreeSet::new();
        for command in catalogue.runtime_command().get_subcommands() {
            let entry = catalogue.entry(command.get_name()).unwrap();
            assert_eq!(
                entry.aliases,
                command.get_all_aliases().map(str::to_owned).collect()
            );
            match (entry.origin, entry.backend) {
                (CommandOrigin::Core, CommandBackend::Core) => {
                    seen_core.insert(entry.name.as_str());
                }
                (CommandOrigin::Shipped, CommandBackend::Legacy) => {
                    seen_shipped.insert(entry.name.as_str());
                }
                (CommandOrigin::Host, CommandBackend::Help) => {
                    seen_host.insert(entry.name.as_str());
                }
                found => panic!(
                    "unexpected built-in classification for {}: {found:?}",
                    entry.name
                ),
            }
            assert!(catalogue.protected_names().contains(command.get_name()));
            for alias in command.get_all_aliases() {
                assert!(catalogue.protected_names().contains(alias));
            }
        }
        assert_eq!(seen_core, core);
        assert_eq!(seen_shipped.len(), 11);
        assert_eq!(seen_host, ["help"].into_iter().collect());
        assert_eq!(seen_shipped.len() + seen_core.len() + seen_host.len(), 15);
        assert!(
            catalogue
                .builtins_only_command()
                .get_subcommands()
                .any(|sub| sub.get_name() == "help")
        );
    }

    #[test]
    fn reserved_aliases_come_from_actual_clap_metadata() {
        let command = crate::Cli::command()
            .subcommand(Command::new("alias-fixture").visible_alias("actual-alias"));
        let catalogue = CommandCatalogue::from_runtime(command);
        assert!(catalogue.protected_names().contains("actual-alias"));
        assert_eq!(
            catalogue.entry("actual-alias").unwrap().name,
            "alias-fixture"
        );
    }
}
