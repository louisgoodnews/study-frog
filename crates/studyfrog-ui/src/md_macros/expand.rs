//! Expanding a typed macro: finding the complete macro before the caret and writing its expansion.

use super::base::Expansion;
use super::table::MACROS;

/// The macro that ends at `caret` (in characters) with a closing brace, with the range it covers (start, end in
/// characters) and what it writes. `None` when the text before the caret is not a complete, known macro.
pub fn macro_before(text: &str, caret: usize) -> Option<((usize, usize), Expansion)> {
    let chars: Vec<char> = text.chars().collect();
    if caret == 0 || caret > chars.len() || chars[caret - 1] != '}' {
        return None;
    }
    let open = chars[..caret - 1]
        .iter()
        .rposition(|c| matches!(c, '{' | '}' | '\n'))?;
    if chars[open] != '{' {
        return None;
    }
    let inner: String = chars[open + 1..caret - 1].iter().collect();
    // STORY-0144: '#' prefix suppresses expansion (e.g. {#code})
    if inner.starts_with('#') {
        return None;
    }
    let (name, arg) = match inner.split_once(':') {
        Some((n, a)) => (n, Some(a)),
        None => (inner.as_str(), None),
    };
    let found = MACROS
        .iter()
        .find(|m| m.name.eq_ignore_ascii_case(name.trim()))?;
    Some(((open, caret), (found.expand)(arg)?))
}

/// Put the expansion where the macro was typed: lines of its own get blank lines around them. Returns the new
/// text and the selection.
pub fn expand_in(text: &str, range: (usize, usize), e: &Expansion) -> (String, (usize, usize)) {
    let chars: Vec<char> = text.chars().collect();
    let head: String = chars[..range.0].iter().collect();
    let tail: String = chars[range.1..].iter().collect();
    let on_own_line = head.is_empty() || head.ends_with('\n');
    let lead = if e.own_lines && !on_own_line {
        "\n\n"
    } else {
        ""
    };
    let gap = if e.own_lines && !tail.starts_with('\n') && !tail.is_empty() {
        "\n"
    } else {
        ""
    };
    let start = range.0 + lead.chars().count();
    (
        format!("{head}{lead}{}{gap}{tail}", e.text),
        (start + e.select.0, start + e.select.1),
    )
}
