//! The ratings of a diary entry: the standard 1 to 5 scales and the custom scores kept as unknown keys.

use std::collections::BTreeMap;

use studyfrog_core::diary::RatingValue;

use crate::build_check::invalid;
use crate::doc::RawEntry;
use crate::error::ParseError;
use crate::fence::Block;
use crate::raw::RawFront;

/// The standard rating scales that are present in the front matter, each between 1 and 5.
pub(crate) fn parse_standard_ratings(
    raw: &RawFront,
    blocks: &[Block],
) -> Result<BTreeMap<String, RatingValue>, ParseError> {
    let scales: [(&str, Option<u8>); 13] = [
        ("performance", raw.performance),
        ("success", raw.success),
        ("confidence", raw.confidence),
        ("effort", raw.effort),
        ("focus", raw.focus),
        ("energy", raw.energy),
        ("difficulty", raw.difficulty),
        ("satisfaction", raw.satisfaction),
        ("understanding", raw.understanding),
        ("mood", raw.mood),
        ("stress", raw.stress),
        ("motivation", raw.motivation),
        ("sleep", raw.sleep),
    ];
    let mut ratings = BTreeMap::new();
    for (name, val) in scales {
        if let Some(score) = val {
            if !(1..=5).contains(&score) {
                return Err(invalid(blocks, name, "rating must be between 1 and 5"));
            }
            ratings.insert(name.to_owned(), RatingValue::Int(i64::from(score)));
        }
    }
    Ok(ratings)
}

/// The custom ratings written as unknown `key: value` lines: integers or plain text.
pub(crate) fn extract_custom_ratings(extra: &[RawEntry]) -> BTreeMap<String, RatingValue> {
    let mut custom = BTreeMap::new();
    for entry in extra {
        if let Some((k, v)) = entry.text.split_once(':') {
            let k = k.trim();
            let v = v.lines().next().unwrap_or(v).trim();
            if !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                if let Ok(n) = v.parse::<i64>() {
                    custom.insert(k.to_owned(), RatingValue::Int(n));
                } else if !v.is_empty() && !v.starts_with('[') && !v.starts_with('{') {
                    let clean = v.trim_matches(|c| c == '"' || c == '\'');
                    custom.insert(k.to_owned(), RatingValue::Text(clean.to_owned()));
                }
            }
        }
    }
    custom
}
