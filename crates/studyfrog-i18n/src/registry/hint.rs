//! The `hint` and `rating` entries of the key registry: the collapsible hint of a rehearsal item and the rating
//! names it uses (STORY-0326).

use super::{KeyEntry, entry};

/// Registry entries of the rehearsal hint, which lives in the `common` file.
pub const HINT: &[KeyEntry] = &[
    entry("hint-toggle", "Hint", "hint"),
    entry("hint-saved-as", "Saved as { $rating }", "hint"),
    entry("hint-opened", "Hint opened", "hint"),
    entry(
        "hint-review",
        "Hint opened: rated { $pressed }, saved as { $saved }",
        "hint",
    ),
    entry(
        "hint-changed-note",
        "The rating was saved as you chose. A hint lowers the rating only for the rating pressed during rehearsal.",
        "hint",
    ),
    entry("rating-again", "Again", "rating"),
    entry("rating-hard", "Hard", "rating"),
    entry("rating-good", "Good", "rating"),
    entry("rating-easy", "Easy", "rating"),
];
