//! Reads the transcript from the recognizer's standard output. The CLI prints one JSON object per file, with a `text`
//! field. Only standard output is read here: the CLI's standard error is a separate pipe, so it cannot cut a line.

use serde_json::Value;

/// The transcript in the last JSON object of `stdout` that has a string `text` field, trimmed.
/// `None` when no such object is there, which the caller reports as a failed run.
pub fn parse_text(stdout: &str) -> Option<String> {
    stdout
        .lines()
        .rev()
        .map(str::trim)
        .filter(|line| line.starts_with('{'))
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find_map(|value| {
            value
                .get("text")?
                .as_str()
                .map(|text| text.trim().to_string())
        })
}
