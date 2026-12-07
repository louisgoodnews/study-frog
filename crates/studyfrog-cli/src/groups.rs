//! The action enums of each command group. Each variant is one action the operator can take.

use std::path::PathBuf;

use clap::Subcommand;

/// Actions of the `app` group.
#[derive(Debug, Subcommand)]
pub enum AppCommand {
    /// Print the application greeting.
    Greet,
}

/// Actions of the `config` group.
#[derive(Debug, Subcommand)]
pub enum ConfigCommand {
    /// Print the effective logging configuration as JSON.
    Show,

    /// Check that a logging configuration file parses and holds valid levels.
    Validate {
        /// The JSON configuration file to check.
        file: PathBuf,
    },
}

/// Actions of the `log` group.
#[derive(Debug, Subcommand)]
pub enum LogCommand {
    /// Explain what a directive string does, one rule per line.
    Parse {
        /// The directives, such as `info,my_crate::parser=debug`.
        directives: String,
    },

    /// Print the last lines of a log file.
    Tail {
        /// The log file to read.
        file: PathBuf,

        /// How many lines to print.
        #[arg(short = 'n', long = "lines", default_value_t = 20)]
        lines: usize,
    },
}

/// Actions of the `debug` group.
#[derive(Debug, Subcommand)]
pub enum DebugCommand {
    /// Print every registered state snapshot.
    Dump,

    /// Run every health check. Exits with failure when one fails.
    Check,

    /// List the crash reports, oldest first.
    Crashes {
        /// The directory to read. Defaults to the crash directory of the application.
        #[arg(long)]
        dir: Option<PathBuf>,
    },
}
