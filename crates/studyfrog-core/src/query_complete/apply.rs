//! Applying a suggestion to the query text it was made for.

use super::completion::Completion;

/// The text with the completion applied.
pub fn apply(text: &str, c: &Completion) -> String {
    let head: String = text.chars().take(c.from).collect();
    let space = if c.text == "(" || head.is_empty() || head.ends_with(' ') || head.ends_with('(') {
        ""
    } else {
        " "
    };
    let tail = if c.text == "(" { "" } else { " " };
    format!("{head}{space}{}{tail}", c.text)
}
