//! Describing the operators of a field in words, for messages to the user.

use crate::query::Field;

use super::capabilities::takes_in;
use super::ops::{op_symbol, ops_allowed};

/// The operators of a field in words: "`=`, `!=` or `IN`".
pub fn describe_ops(f: Field) -> String {
    let mut parts: Vec<String> = ops_allowed(f)
        .iter()
        .map(|o| format!("`{}`", op_symbol(*o)))
        .collect();
    if takes_in(f) {
        parts.push("`IN`".to_owned());
    }
    match parts.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        _ => parts.join(""),
    }
}
