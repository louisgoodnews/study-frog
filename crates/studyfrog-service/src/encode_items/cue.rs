//! Short cue text cut from the start of an answer, used as the hint of an Encode item.

/// The first eight words of `text`, followed by `...` when the text has more words.
pub(super) fn first_clause(text: &str) -> String {
    let trimmed = text.trim();
    let end = trimmed
        .char_indices()
        .take(10)
        .last()
        .map(|(i, c)| i + c.len_utf8())
        .unwrap_or(trimmed.len());
    let words: Vec<&str> = trimmed.split_whitespace().take(8).collect();
    if words.is_empty() {
        trimmed[..end].to_owned()
    } else if trimmed.split_whitespace().count() > 8 {
        format!("{}...", words.join(" "))
    } else {
        words.join(" ")
    }
}
