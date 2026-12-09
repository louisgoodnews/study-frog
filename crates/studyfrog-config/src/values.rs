//! Shared value helpers: float text and validation.

use studyfrog_core::presentation::{Presentation, presentation_from_name};
use studyfrog_core::scheduler::{Scheduler, scheduler_from_name};

use crate::error::{ConfigError, config_error, line_of_key};

/// Shortest decimal text of an `f32` that is also a valid TOML float.
pub fn float_text(x: f32) -> String {
    let text = x.to_string();
    if text.contains(['.', 'e', 'E']) {
        text
    } else {
        format!("{text}.0")
    }
}

/// A scheduler name, or an error pointing at `key`.
pub fn scheduler_value(text: &str, name: &str, key: &str) -> Result<Scheduler, ConfigError> {
    scheduler_from_name(name).ok_or_else(|| {
        config_error(
            line_of_key(text, key),
            format!("{key} must be \"fsrs\" or \"sm2\""),
        )
    })
}

/// A presentation word (`text` or `text-diagram`), or an error pointing at `key`.
pub fn presentation_value(text: &str, name: &str, key: &str) -> Result<Presentation, ConfigError> {
    presentation_from_name(name).ok_or_else(|| {
        config_error(
            line_of_key(text, key),
            format!("{key} must be \"text\" or \"text-diagram\""),
        )
    })
}

/// A retention strictly between 0 and 1, or an error pointing at `key`.
pub fn retention_value(text: &str, value: f64, key: &str) -> Result<f32, ConfigError> {
    if value > 0.0 && value < 1.0 {
        Ok(value as f32)
    } else {
        Err(config_error(
            line_of_key(text, key),
            format!("{key} must be between 0 and 1 (exclusive)"),
        ))
    }
}

/// A TOML basic string with every character that needs it escaped.
pub fn toml_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `value` if it is inside `range`, else an error naming the key and its line.
pub(crate) fn in_range(
    text: &str,
    key: &str,
    value: Option<u32>,
    range: std::ops::RangeInclusive<u32>,
) -> Result<Option<u32>, ConfigError> {
    match value {
        Some(v) if !range.contains(&v) => Err(config_error(
            line_of_key(text, key),
            format!(
                "{key} must be between {} and {}, not {v}",
                range.start(),
                range.end()
            ),
        )),
        other => Ok(other),
    }
}
