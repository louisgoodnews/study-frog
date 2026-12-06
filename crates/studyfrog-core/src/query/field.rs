//! The fields a query can name.

/// A field of an item that a query can name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// Title and body together.
    Text,
    /// The title.
    Title,
    /// Note, card or question.
    Type,
    /// The effective status.
    Status,
    /// The stack, with the stacks below it.
    Stack,
    /// The subjects of the item's stack.
    Subject,
    /// The teachers of those subjects.
    Teacher,
    /// A tag.
    Tag,
    /// The effective priority.
    Priority,
    /// The effective difficulty.
    Difficulty,
    /// Familiarity, 0 to 1.
    Familiarity,
    /// The next review.
    Due,
    /// How many reviews the item has.
    Reviews,
    /// When it was created.
    Created,
    /// When it was last updated.
    Updated,
    /// The file's path in the vault.
    Path,
    /// The item's key (`FLASHCARD_500`).
    Key,
}
