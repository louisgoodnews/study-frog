//! What a field accepts: whether it takes `IN`, can be empty, or can be sorted.

use crate::query::Field;

/// Whether the field takes `IN`.
pub fn takes_in(f: Field) -> bool {
    matches!(
        f,
        Field::Type
            | Field::Status
            | Field::Stack
            | Field::Subject
            | Field::Teacher
            | Field::Tag
            | Field::Priority
            | Field::Difficulty
            | Field::Key
    )
}

/// Whether the field can be empty.
pub fn can_be_empty(f: Field) -> bool {
    matches!(
        f,
        Field::Subject
            | Field::Teacher
            | Field::Tag
            | Field::Difficulty
            | Field::Familiarity
            | Field::Due
            | Field::Created
            | Field::Updated
            | Field::Key
    )
}

/// Whether a result can be sorted by the field.
pub fn can_sort(f: Field) -> bool {
    !matches!(
        f,
        Field::Text | Field::Subject | Field::Teacher | Field::Tag
    )
}
