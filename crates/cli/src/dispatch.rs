//! Routes each parsed command to the function that implements it.

use crate::args::Command;
use crate::commands::{app, config, debug, log, version};
use crate::completions;
use crate::context::Context;
use crate::error::CommandError;
use crate::format::Outcome;
use crate::groups::{AppCommand, ConfigCommand, DebugCommand, LogCommand};

/// Runs one command and returns its outcome, or the error it failed with.
///
/// # Errors
///
/// Returns [`CommandError`] when the command cannot do what it was asked.
pub fn dispatch(command: &Command, context: &Context) -> Result<Outcome, CommandError> {
    match command {
        Command::Version => Ok(version::version()),
        Command::App {
            command: AppCommand::Greet,
        } => Ok(app::greet()),
        Command::Config { command } => match command {
            ConfigCommand::Show => config::show(context),
            ConfigCommand::Validate { file } => config::validate(file),
        },
        Command::Log { command } => match command {
            LogCommand::Parse { directives } => log::parse(directives),
            LogCommand::Tail { file, lines } => log::tail(file, *lines),
        },
        Command::Debug { command } => match command {
            DebugCommand::Dump => debug::dump(context),
            DebugCommand::Check => debug::check(context),
            DebugCommand::Crashes { dir } => {
                debug::crashes(dir.as_deref().unwrap_or(&context.crash_dir))
            }
        },
        Command::Completions { shell } => Ok(completions::script(*shell)),
    }
}

#[cfg(test)]
mod tests;
