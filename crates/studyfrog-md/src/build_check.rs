//! Validators for front-matter values: single-line text, non-empty lists, timestamps and ranges.

use studyfrog_core::time::UnixMs;

use crate::error::{ParseError, ParseErrorKind};
use crate::fence::Block;
use crate::parse::{fail, key_line};
use crate::rfc3339::parse_rfc3339;

/// Characters that would break single-line values: controls and Unicode line breaks.
fn is_unsafe(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')
}

/// A parse error for `key`, pointing at its line when the block is known.
pub(crate) fn invalid(blocks: &[Block], key: &str, reason: &str) -> ParseError {
    let kind = ParseErrorKind::InvalidValue {
        key: key.to_owned(),
        reason: reason.to_owned(),
    };
    fail(key_line(blocks, key), kind)
}

/// Single-line text: no controls or Unicode line breaks.
pub(crate) fn text_ok(blocks: &[Block], key: &str, value: &str) -> Result<(), ParseError> {
    if value.chars().any(is_unsafe) {
        return Err(invalid(
            blocks,
            key,
            "must not contain control or line-break characters",
        ));
    }
    Ok(())
}

/// A list of non-empty single-line entries (absent means empty).
pub(crate) fn list(
    blocks: &[Block],
    key: &str,
    items: Option<Vec<String>>,
) -> Result<Vec<String>, ParseError> {
    let items = items.unwrap_or_default();
    for item in &items {
        if item.trim().is_empty() {
            return Err(invalid(blocks, key, "entries must not be empty"));
        }
        text_ok(blocks, key, item)?;
    }
    Ok(items)
}

/// An optional RFC 3339 timestamp.
pub(crate) fn timestamp(
    blocks: &[Block],
    key: &str,
    value: Option<String>,
) -> Result<Option<UnixMs>, ParseError> {
    value
        .map(|v| {
            parse_rfc3339(&v)
                .ok_or_else(|| invalid(blocks, key, "not an RFC 3339 timestamp (years 0000-9999)"))
        })
        .transpose()
}

/// A number in the unit interval (open at both ends when `open`).
pub(crate) fn unit_interval(
    blocks: &[Block],
    key: &str,
    value: f32,
    open: bool,
) -> Result<f32, ParseError> {
    let ok = if open {
        value > 0.0 && value < 1.0
    } else {
        (0.0..=1.0).contains(&value)
    };
    if ok {
        Ok(value)
    } else {
        Err(invalid(blocks, key, "must be between 0 and 1"))
    }
}
