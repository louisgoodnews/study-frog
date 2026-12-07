//! Redaction of sensitive values, so that they cannot reach a log sink in plain form.

mod fields;
mod json;
mod names;

use std::fmt;

pub(crate) use fields::RedactingFields;
pub(crate) use json::RedactingJson;

/// The text printed in place of a redacted value.
pub const PLACEHOLDER: &str = "<redacted>";

/// Wraps a value so that both `Display` and `Debug` print [`PLACEHOLDER`] instead of it.
///
/// Log the wrapper rather than the value: `info!(token = %Redacted(secret))`.
#[derive(Clone, PartialEq, Eq)]
pub struct Redacted<T>(pub T);

impl<T> fmt::Display for Redacted<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(PLACEHOLDER)
    }
}

impl<T> fmt::Debug for Redacted<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(PLACEHOLDER)
    }
}

#[cfg(test)]
mod tests;
