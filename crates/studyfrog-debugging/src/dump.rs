//! Value dumps: the `Debug` text of a value, logged at debug level and cut to a fixed length.

use std::fmt::Debug;

use studyfrog_logging::debug;

/// The longest dump text, in characters. Longer text ends in an ellipsis.
pub const MAX_CHARS: usize = 2000;

/// Logs the `Debug` text of `value` at debug level for `area`, labelled `label`. The text is
/// formatted only when debug events are on.
pub fn dump<T: Debug>(area: &str, label: &str, value: &T) {
    debug!(
        area,
        value = truncate_chars(&format!("{value:?}"), MAX_CHARS),
        "{label}"
    );
}

/// `text` cut to at most `max` characters (not bytes); a cut text ends in `…`.
#[must_use]
pub fn truncate_chars(text: &str, max: usize) -> String {
    if max == 0 {
        return String::new();
    }
    if text.chars().count() <= max {
        return text.to_string();
    }
    match text.char_indices().nth(max - 1) {
        Some((end, _)) => format!("{}\u{2026}", &text[..end]),
        None => text.to_string(),
    }
}

#[cfg(test)]
mod tests;
