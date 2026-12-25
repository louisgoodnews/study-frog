//! The columns of the library list: the column kinds, their stored words and headings, the field each sorts by,
//! and the text that stores the choice.
use studyfrog_core::query::Field;

/// A column of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Column {
    /// The title (always shown).
    Title,
    /// Note, card or question.
    Type,
    /// The status.
    Status,
    /// The priority.
    Priority,
    /// The difficulty.
    Difficulty,
    /// Familiarity as a percentage.
    Familiarity,
    /// The stack.
    Stack,
    /// The other stacks that reference the item.
    AlsoIn,
    /// The subjects.
    Subjects,
    /// The tags.
    Tags,
    /// How many reviews.
    Reviews,
    /// The next review.
    Due,
    /// When it was created.
    Created,
    /// When it was last updated.
    Updated,
    /// The file's path.
    Path,
    /// The item's key (`FLASHCARD_12`).
    Key,
}

/// Every column, with its stored word and its Fluent heading key.
pub const COLUMNS: [(Column, &str, &str); 16] = [
    (Column::Title, "title", "ui-editor-title-label"),
    (Column::Key, "key", "ui-items-props-key-label"),
    (Column::Type, "type", "folders-col-type"),
    (Column::Status, "status", "ui-items-props-status-label"),
    (
        Column::Priority,
        "priority",
        "ui-items-props-priority-label",
    ),
    (
        Column::Difficulty,
        "difficulty",
        "ui-items-props-difficulty-label",
    ),
    (
        Column::Familiarity,
        "familiarity",
        "ui-items-learning-familiarity",
    ),
    (Column::Stack, "stack", "ui-items-roadmap-kind-stack"),
    (Column::AlsoIn, "also_in", "ui-modals-csv-col-also-in"),
    (
        Column::Subjects,
        "subjects",
        "ui-items-props-subjects-label",
    ),
    (Column::Tags, "tags", "ui-modals-tags"),
    (Column::Reviews, "reviews", "reports-exp-tile-reviews"),
    (Column::Due, "due", "calendar-homework-form-due"),
    (Column::Created, "created", "library-col-created"),
    (Column::Updated, "updated", "library-col-updated"),
    (Column::Path, "path", "library-col-path"),
];

/// The columns shown until the user chooses others.
pub const DEFAULT_COLUMNS: [Column; 6] = [
    Column::Title,
    Column::Key,
    Column::Type,
    Column::Status,
    Column::Priority,
    Column::Due,
];

/// The Fluent heading key of a column.
pub fn column_label(c: Column) -> &'static str {
    COLUMNS
        .iter()
        .find(|(x, _, _)| *x == c)
        .map_or("", |(_, _, l)| l)
}

/// The columns named in a stored list (`title,type,status`); unknown words are ignored and the title is always there.
pub fn columns_from_text(text: &str) -> Vec<Column> {
    let mut out = vec![Column::Title];
    for word in text.split(',').map(str::trim) {
        let found = COLUMNS
            .iter()
            .find(|(_, w, _)| *w == word)
            .map(|(c, _, _)| *c);
        if let Some(c) = found.filter(|c| !out.contains(c)) {
            out.push(c);
        }
    }
    out
}

/// The columns as the text to store, in the order of [`COLUMNS`].
pub fn columns_to_text(columns: &[Column]) -> String {
    let words: Vec<&str> = COLUMNS
        .iter()
        .filter(|(c, _, _)| columns.contains(c))
        .map(|(_, w, _)| *w)
        .collect();
    words.join(",")
}

/// The field a column sorts by; `None` for a column that cannot be sorted.
pub fn column_field(c: Column) -> Option<Field> {
    Some(match c {
        Column::Title => Field::Title,
        Column::Type => Field::Type,
        Column::Status => Field::Status,
        Column::Priority => Field::Priority,
        Column::Difficulty => Field::Difficulty,
        Column::Familiarity => Field::Familiarity,
        Column::Stack => Field::Stack,
        Column::Reviews => Field::Reviews,
        Column::Due => Field::Due,
        Column::Created => Field::Created,
        Column::Updated => Field::Updated,
        Column::Path => Field::Path,
        Column::Key => Field::Key,
        Column::AlsoIn | Column::Subjects | Column::Tags => return None,
    })
}
