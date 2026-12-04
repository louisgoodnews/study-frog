//! Operates the whole application from the command line, for debugging and development.
//!
//! Every capability is a command. Every command can print JSON, and every command exits with one
//! of the codes in [`exit`]. The command tree is data (see `args` and `groups`), and dispatch is a
//! single `match`. The parser is recorded in `docs/decisions/DEC-0023-adopt-the-template-standard-crates.md`.

#![forbid(unsafe_code)]

mod args;
mod commands;
mod completions;
mod context;
mod dispatch;
mod error;
mod exit;
mod format;
mod groups;
mod logging_config;

use std::path::PathBuf;

use clap::Parser;
use studyfrog_debugging::{HookSettings, install};
use studyfrog_logging::{InitError, LogConfig, init};

use crate::args::{Cli, Command};
use crate::context::{CRASH_DIR, LOG_ENV, context_of};
use crate::dispatch::dispatch;
use crate::exit::{Exit, code};
use crate::format::{render, render_error};
use crate::groups::AppCommand;
use crate::logging_config::{read_file, resolve};

pub use commands::app::greeting;

/// Runs the command line `args` (including the program name) and returns the exit code.
///
/// Output goes to standard output, and errors go to standard error. The panic hook is installed on
/// every call, and the logging subscriber is installed once per process.
pub fn run<I>(args: I) -> i32
where
    I: IntoIterator<Item = String>,
{
    let arguments: Vec<String> = args.into_iter().collect();
    let cli = match Cli::try_parse_from(arguments.clone()) {
        Ok(cli) => cli,
        Err(error) => {
            let exit = if error.use_stderr() {
                Exit::Usage
            } else {
                Exit::Success
            };
            let _ = error.print();
            return code(exit);
        }
    };

    let file = match cli.log.log_config.as_deref().map(read_file).transpose() {
        Ok(file) => file,
        Err(problem) => {
            eprintln!("error: {problem}");
            return code(Exit::Usage);
        }
    };
    let config: LogConfig = resolve(file, std::env::var(LOG_ENV).ok(), &cli.log);
    let _guard = match start_logging(&config) {
        Ok(guard) => guard,
        Err(problem) => {
            eprintln!("error: {problem}");
            return code(Exit::Failure);
        }
    };
    install_hook(arguments, &config);

    let context = context_of(config);
    let command = cli.command.unwrap_or(Command::App {
        command: AppCommand::Greet,
    });
    match dispatch(&command, &context) {
        Ok(outcome) => {
            println!("{}", render(&outcome, cli.format));
            code(Exit::Success)
        }
        Err(error) => {
            eprintln!("{}", render_error(&error, cli.format));
            code(Exit::Failure)
        }
    }
}

/// Installs the logging subscriber. A subscriber that is already installed is not an error.
fn start_logging(config: &LogConfig) -> Result<Option<studyfrog_logging::Guard>, String> {
    match init(config) {
        Ok(guard) => Ok(Some(guard)),
        Err(InitError::AlreadyInitialised) => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

/// Installs the panic hook, so panics leave a crash report in the crash directory.
fn install_hook(arguments: Vec<String>, config: &LogConfig) {
    install(HookSettings {
        report_dir: PathBuf::from(CRASH_DIR),
        version: env!("CARGO_PKG_VERSION").to_string(),
        arguments,
        config: serde_json::to_string_pretty(config).unwrap_or_default(),
    });
}
