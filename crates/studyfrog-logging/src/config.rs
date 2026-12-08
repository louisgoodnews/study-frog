//! Logging configuration as plain data. It serialises to JSON and loads from the environment.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// The output format of every sink.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    /// One line per event, for people.
    Human,
    /// One JSON object per line, for machines.
    Json,
}

/// How often a log file rolls over to a new file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Rotation {
    /// A new file every minute.
    Minutely,
    /// A new file every hour.
    Hourly,
    /// A new file every day.
    Daily,
    /// One file that never rolls over.
    Never,
}

/// Where and how log files are written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileConfig {
    /// Directory that holds the log files. It is created when missing.
    pub directory: PathBuf,
    /// File name prefix, for example `app` gives `app.2026-12-02`.
    pub prefix: String,
    /// How often a new file starts.
    pub rotation: Rotation,
    /// How many files are kept. Must be at least 1.
    pub keep: usize,
}

/// The whole logging configuration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogConfig {
    /// The level for events no rule matches, such as `info`.
    pub level: String,
    /// Scope directives, such as `info,my_crate::parser=debug`. Empty means none.
    pub directives: String,
    /// The format of every sink.
    pub format: Format,
    /// Whether events go to the console (stderr).
    pub console: bool,
    /// The file sink, when enabled.
    pub file: Option<FileConfig>,
    /// Field names whose values every sink prints as the placeholder, such as `token`.
    /// Matching is exact and ignores ASCII case. Empty by default.
    #[serde(default)]
    pub redact: Vec<String>,
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            directives: String::new(),
            format: Format::Human,
            console: true,
            file: None,
            redact: Vec::new(),
        }
    }
}

/// Returns `base` with its directives replaced by `value`, when a value is given.
///
/// The caller reads the environment and passes the result in, so this function stays pure.
#[must_use]
pub fn apply_env_value(base: LogConfig, value: Option<String>) -> LogConfig {
    match value {
        Some(directives) => LogConfig { directives, ..base },
        None => base,
    }
}

#[cfg(test)]
mod tests;
