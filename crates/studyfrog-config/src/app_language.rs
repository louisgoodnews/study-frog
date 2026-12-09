//! The `language` key of `app.toml` (TASK-0371): `auto` or a language tag, checked for form only. Whether a catalogue
//! exists for the tag is decided when the language is loaded, where a missing one falls back to English.

use crate::error::{ConfigError, config_error, line_of_key};

/// True for a language tag in BCP 47 form: a 2- or 3-letter language, then subtags of 1 to 8 letters or digits.
pub fn is_language_tag(tag: &str) -> bool {
    let mut parts = tag.split('-');
    let primary = parts.next().unwrap_or_default();
    let primary_ok =
        matches!(primary.len(), 2 | 3) && primary.bytes().all(|b| b.is_ascii_alphabetic());
    primary_ok
        && parts.all(|p| (1..=8).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// The stored setting: `None` for `auto` (or no key), else the tag. An unknown value is an error naming the key.
pub fn parse(text: &str, value: Option<String>) -> Result<Option<String>, ConfigError> {
    match value.as_deref() {
        None | Some("auto") => Ok(None),
        Some(tag) if is_language_tag(tag) => Ok(value),
        Some(tag) => Err(config_error(
            line_of_key(text, "language"),
            format!(
                "language must be \"auto\" or a language tag such as \"en\" or \"de-AT\", not \"{tag}\""
            ),
        )),
    }
}
