//! Output. Every command returns an [`Outcome`], and [`render`] prints it as text or as JSON.

use clap::ValueEnum;
use serde_json::{Value, json};

use crate::error::CommandError;

/// How the result of a command is printed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat {
    /// Human-readable text.
    Text,
    /// Machine-readable JSON.
    Json,
}

/// The result of a successful command: text for people, and data for machines.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    /// The text a person reads.
    pub text: String,
    /// The same result as JSON data.
    pub data: Value,
}

/// Builds an outcome from its text and its data.
#[must_use]
pub fn outcome(text: impl Into<String>, data: Value) -> Outcome {
    Outcome {
        text: text.into(),
        data,
    }
}

/// Renders an outcome in the chosen format.
#[must_use]
pub fn render(outcome: &Outcome, format: OutputFormat) -> String {
    match format {
        OutputFormat::Text => outcome.text.clone(),
        OutputFormat::Json => serde_json::to_string_pretty(&outcome.data).unwrap_or_default(),
    }
}

/// Renders an error in the chosen format. JSON errors are a single object with an `error` key.
#[must_use]
pub fn render_error(error: &CommandError, format: OutputFormat) -> String {
    match format {
        OutputFormat::Text => format!("error: {}", error.message),
        OutputFormat::Json => json!({ "error": error.message }).to_string(),
    }
}

#[cfg(test)]
mod tests;
