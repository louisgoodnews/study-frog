//! The logging configuration in effect. Defaults come first; a file replaces them, the environment
//! replaces the directives, and the flags replace the level or the directives they set.

use std::path::{Path, PathBuf};

use clap::Args;
use studyfrog_logging::{LogConfig, apply_env_value};

/// Logging flags, shared by every command (`--log-config`, `--log-level`, `--log-directives`).
#[derive(Debug, Clone, Default, Args)]
pub struct LogFlags {
    /// A JSON logging configuration file. It replaces the defaults.
    #[arg(long, global = true, value_name = "PATH")]
    pub log_config: Option<PathBuf>,

    /// The level for events no directive matches, such as `debug`.
    #[arg(long, global = true, value_name = "LEVEL")]
    pub log_level: Option<String>,

    /// Scope directives, such as `info,my_crate::parser=debug`. They replace the environment's.
    #[arg(long, global = true, value_name = "DIRECTIVES")]
    pub log_directives: Option<String>,
}

/// Returns the configuration in effect: the file (or the defaults), then the directives from
/// `env`, then the level and directives from `flags`. Each later source replaces only what it sets.
#[must_use]
pub fn resolve(file: Option<LogConfig>, env: Option<String>, flags: &LogFlags) -> LogConfig {
    let base = apply_env_value(file.unwrap_or_default(), env);
    let base = match &flags.log_level {
        Some(level) => LogConfig {
            level: level.clone(),
            ..base
        },
        None => base,
    };
    match &flags.log_directives {
        Some(directives) => LogConfig {
            directives: directives.clone(),
            ..base
        },
        None => base,
    }
}

/// Parses the text of a configuration file.
///
/// # Errors
///
/// Returns the parser's message when the text is not a logging configuration.
pub fn parse(text: &str) -> Result<LogConfig, String> {
    serde_json::from_str(text).map_err(|error| error.to_string())
}

/// Reads and parses the configuration file at `path`.
///
/// # Errors
///
/// Returns a message naming the file when it cannot be read or does not parse.
pub fn read_file(path: &Path) -> Result<LogConfig, String> {
    let shown = path.display();
    let text = std::fs::read_to_string(path).map_err(|error| format!("{shown}: {error}"))?;
    parse(&text).map_err(|error| format!("{shown}: {error}"))
}

#[cfg(test)]
mod tests;
