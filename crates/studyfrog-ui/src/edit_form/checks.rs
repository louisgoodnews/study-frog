//! Checks the text the form takes in: a single line for the title and tags, and the tags it names.

use crate::view::help::{tr, tr_args};

/// Fails when the text has a line break or other control character, for a field that must stay on one line.
pub(super) fn single_line(what: &str, text: &str) -> Result<(), String> {
    if text
        .chars()
        .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
    {
        return Err(tr_args("ui-editor-val-single-line", &[("what", what)]));
    }
    Ok(())
}

/// The tags a comma-separated text names, trimmed and without empty ones; each must be a single line.
pub(super) fn tags_of(text: &str) -> Result<Vec<String>, String> {
    let tags: Vec<String> = text
        .split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .collect();
    let tag_label = tr("ui-editor-val-field-tag");
    tags.iter().try_for_each(|t| single_line(&tag_label, t))?;
    Ok(tags)
}
