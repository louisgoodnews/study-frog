//! The `config` command group: show the logging configuration and check a configuration file.

use std::path::Path;

use serde_json::json;
use studyfrog_logging::{LogConfig, parse_directives, parse_level};

use crate::context::{Context, LOG_ENV};
use crate::error::{CommandError, command_error};
use crate::format::{Outcome, outcome};

/// Runs `config show`: prints the effective configuration as pretty JSON.
///
/// # Errors
///
/// Returns [`CommandError`] when the configuration cannot be serialised.
pub fn show(context: &Context) -> Result<Outcome, CommandError> {
    let text = serde_json::to_string_pretty(&context.config)
        .map_err(|error| command_error(error.to_string()))?;
    let data =
        serde_json::to_value(&context.config).map_err(|error| command_error(error.to_string()))?;
    Ok(outcome(text, data))
}

/// Runs `config validate <file>`: parses the file and checks its levels and directives.
///
/// # Errors
///
/// Returns [`CommandError`] when the file cannot be read, does not parse, or holds an invalid level.
pub fn validate(path: &Path) -> Result<Outcome, CommandError> {
    let shown = path.display();
    let text = std::fs::read_to_string(path)
        .map_err(|error| command_error(format!("{shown}: {error}")))?;
    let config: LogConfig =
        serde_json::from_str(&text).map_err(|error| command_error(format!("{shown}: {error}")))?;
    check_config(&config).map_err(|problem| command_error(format!("{shown}: {problem}")))?;
    Ok(outcome(
        format!("{shown} is valid"),
        json!({ "valid": true, "path": shown.to_string() }),
    ))
}

/// Checks that the default level and the directives of `config` parse.
///
/// # Errors
///
/// Returns a message naming the first invalid part.
pub fn check_config(config: &LogConfig) -> Result<(), String> {
    if parse_level(&config.level).is_none() {
        return Err(format!("unknown default level `{}`", config.level));
    }
    parse_directives(&config.directives)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// Checks the directives in the environment. This is the `log-directives` health check.
///
/// # Errors
///
/// Returns a message when the directives in [`LOG_ENV`] do not parse. An unset variable passes.
pub fn directives_check() -> Result<(), String> {
    match std::env::var(LOG_ENV) {
        Ok(text) => parse_directives(&text)
            .map(|_| ())
            .map_err(|error| error.to_string()),
        Err(_) => Ok(()),
    }
}

#[cfg(test)]
mod tests;
