//! The command-line arguments, as data. Clap derives the parser and the help from these types.

use clap::{Parser, Subcommand};
use clap_complete::Shell;

use crate::format::OutputFormat;
use crate::groups::{AppCommand, ConfigCommand, DebugCommand, LogCommand};
use crate::logging_config::LogFlags;

/// Operate the application from the command line, for debugging and development.
#[derive(Debug, Parser)]
#[command(name = "studyfrog", version)]
pub struct Cli {
    /// How to print the result: `text` for people, `json` for machines.
    #[arg(long, global = true, value_enum, default_value = "text")]
    pub format: OutputFormat,

    /// Logging flags: `--log-config`, `--log-level` and `--log-directives`.
    #[command(flatten)]
    pub log: LogFlags,

    /// The command to run. With no command, the application greets.
    #[command(subcommand)]
    pub command: Option<Command>,
}

/// The top-level commands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Print the version of the command-line crate.
    Version,

    /// Operate the application.
    App {
        /// The `app` action.
        #[command(subcommand)]
        command: AppCommand,
    },

    /// Show and check the logging configuration.
    Config {
        /// The `config` action.
        #[command(subcommand)]
        command: ConfigCommand,
    },

    /// Explain log directives and read log files.
    Log {
        /// The `log` action.
        #[command(subcommand)]
        command: LogCommand,
    },

    /// Inspect state, run health checks and read crash reports.
    Debug {
        /// The `debug` action.
        #[command(subcommand)]
        command: DebugCommand,
    },

    /// Print a shell completion script for the named shell.
    Completions {
        /// The shell to generate the script for.
        shell: Shell,
    },
}

#[cfg(test)]
mod tests;
