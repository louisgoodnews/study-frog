//! The state that commands read: configuration, snapshots, health checks and the crash directory.

use std::path::PathBuf;

use studyfrog_debugging::{Check, Provider, Registry, register};
use studyfrog_logging::LogConfig;

use crate::commands::{config, version};

/// The environment variable that holds scope directives, for example `info,my_crate=debug`.
pub const LOG_ENV: &str = "STUDYFROG_LOG";

/// Where crash reports are written and read, relative to the working directory.
pub const CRASH_DIR: &str = "crash-reports";

/// Everything a command may read.
#[derive(Debug)]
pub struct Context {
    /// The logging configuration in effect.
    pub config: LogConfig,
    /// The registered state snapshots.
    pub registry: Registry,
    /// The health checks that `debug check` runs.
    pub checks: Vec<Check>,
    /// The directory that holds crash reports.
    pub crash_dir: PathBuf,
}

/// Builds the context for `config`, with the command-line crate's own snapshot and check.
#[must_use]
pub fn context_of(config: LogConfig) -> Context {
    Context {
        config,
        registry: register(
            Registry::default(),
            Provider {
                name: "cli",
                read: version::snapshot,
            },
        ),
        checks: vec![Check {
            name: "log-directives",
            run: config::directives_check,
        }],
        crash_dir: PathBuf::from(CRASH_DIR),
    }
}
