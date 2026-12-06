//! Reads the plain fields of a client's arguments: dates, ratings and stack folders.

use serde_json::Value;
use studyfrog_core::civil::parse_date;

use crate::wiki::line_of;

/// The text under `key` when it is a `YYYY-MM-DD` date.
pub(super) fn date_of(v: &Value, key: &str) -> Result<String, String> {
    let text = line_of(v, key).ok_or_else(|| format!("\"{key}\" is missing"))?;
    parse_date(&text)
        .map(|_| text.clone())
        .ok_or_else(|| format!("\"{key}\" is not a date YYYY-MM-DD: {text}"))
}

/// The `ratings` object as (scale, value) pairs; each value must be from 1 to 5.
pub(super) fn ratings_of(v: &Value) -> Result<Vec<(String, u8)>, String> {
    let Some(map) = v.get("ratings").and_then(Value::as_object) else {
        return Ok(Vec::new());
    };
    map.iter()
        .map(|(scale, n)| {
            let n = n.as_u64().filter(|n| (1..=5).contains(n));
            let clean =
                !scale.is_empty() && scale.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            match (n, clean) {
                (Some(n), true) => Ok((scale.clone(), u8::try_from(n).unwrap_or(5))),
                _ => Err(format!(
                    "the rating \"{scale}\" must be a scale name with a value from 1 to 5"
                )),
            }
        })
        .collect()
}

/// The non-empty, trimmed strings of the list under `key`.
pub(super) fn folders_of(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .collect()
}
