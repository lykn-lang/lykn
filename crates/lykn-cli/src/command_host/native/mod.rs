//! Statically linked native shipped-command registrations.

mod fmt;
mod lint;
mod new;
mod test;

use clap::{ArgMatches, Command};

use super::{CommandOutcome, NativeInvocation};

pub(crate) struct NativeRegistration {
    pub(crate) name: &'static str,
    parser: fn() -> Command,
    handler: fn(&ArgMatches, &NativeInvocation) -> Result<CommandOutcome, clap::Error>,
}

impl NativeRegistration {
    pub(crate) fn command(&self) -> Command {
        (self.parser)()
    }

    pub(crate) fn handle(
        &self,
        matches: &ArgMatches,
        context: &NativeInvocation,
    ) -> Result<CommandOutcome, clap::Error> {
        (self.handler)(matches, context)
    }
}

static REGISTRATIONS: [NativeRegistration; 4] = [
    NativeRegistration {
        name: "fmt",
        parser: fmt::command,
        handler: fmt::handle,
    },
    NativeRegistration {
        name: "lint",
        parser: lint::command,
        handler: lint::handle,
    },
    NativeRegistration {
        name: "new",
        parser: new::command,
        handler: new::handle,
    },
    NativeRegistration {
        name: "test",
        parser: test::command,
        handler: test::handle,
    },
];

pub(crate) fn registrations() -> &'static [NativeRegistration] {
    &REGISTRATIONS
}

pub(crate) fn augment(mut command: Command) -> Command {
    for registration in registrations() {
        command = command.subcommand(registration.command());
    }
    command
}

pub(crate) fn registration(name: &str) -> Option<&'static NativeRegistration> {
    REGISTRATIONS
        .iter()
        .find(|registration| registration.name == name)
}
