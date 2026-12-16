//! The words that name the columns and the kinds, and matching a cell against them.

/// The words that name the front column.
pub(super) const FRONT: [&str; 6] = ["front", "question", "term", "prompt", "q", "word"];
/// The words that name the back column.
pub(super) const BACK: [&str; 6] = [
    "back",
    "answer",
    "definition",
    "a",
    "meaning",
    "translation",
];
/// The words that name the title column.
pub(super) const TITLE: [&str; 2] = ["title", "name"];
/// The words that name the tags column.
pub(super) const TAGS: [&str; 2] = ["tags", "tag"];
/// The words that name the stack column.
pub(super) const STACK: [&str; 4] = ["stack", "deck", "folder", "category"];
/// The words that name the also-in column.
pub(super) const ALSO_IN: [&str; 4] = ["also_in", "also in", "alsoin", "references"];
/// The words that name the kind column.
pub(super) const KIND: [&str; 2] = ["kind", "type"];
/// The words that name the answer type column (single or multiple choice).
pub(super) const ANSWER_TYPE: [&str; 3] = ["answer_type", "answer type", "answertype"];

/// Whether the cell is one of the words, ignoring case and surrounding spaces.
pub(super) fn named(cell: &str, names: &[&str]) -> bool {
    names.iter().any(|n| cell.trim().eq_ignore_ascii_case(n))
}

/// The position of the first header cell that is one of the words.
pub(super) fn find(head: &[String], names: &[&str]) -> Option<usize> {
    head.iter().position(|h| named(h, names))
}
