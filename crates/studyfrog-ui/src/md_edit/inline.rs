//! Inline wrapping: put the selection between two markers, or a placeholder when nothing is selected.

use super::Edited;

/// Clamp a selection (start, end) to the text's bounds, ordering its two ends.
pub(crate) fn clamp(chars: &[char], (a, b): (usize, usize)) -> (usize, usize) {
    (a.min(b).min(chars.len()), a.max(b).min(chars.len()))
}

/// Wrap the selection in `open` and `close`, or the placeholder when nothing is selected.
pub(super) fn wrap(
    chars: &[char],
    sel: (usize, usize),
    (open, close): (&str, &str),
    placeholder: &str,
) -> Edited {
    let (a, b) = clamp(chars, sel);
    let inner: String = if a == b {
        placeholder.to_owned()
    } else {
        chars[a..b].iter().collect()
    };
    let head: String = chars[..a].iter().collect();
    let tail: String = chars[b..].iter().collect();
    let start = a + open.chars().count();
    let end = start + inner.chars().count();
    (format!("{head}{open}{inner}{close}{tail}"), (start, end))
}
