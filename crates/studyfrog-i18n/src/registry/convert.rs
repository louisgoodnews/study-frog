//! The `convert` entries of the key registry (STORY-0329). Generated from `locales/en`.

use super::{KeyEntry, entry};

/// Registry entries of the `convert` area: the buttons that present the item on screen in the other format.
pub const CONVERT: &[KeyEntry] = &[
    entry("convert-to-question", "Make a question", "convert"),
    entry(
        "convert-to-question-hint",
        "Presents this card as a question: you type the answer. The item keeps its history.",
        "convert",
    ),
    entry("convert-to-card", "Make a card", "convert"),
    entry(
        "convert-to-card-hint",
        "Presents this question as a card: you flip to see the answer. The item keeps its history.",
        "convert",
    ),
    entry("fit-heading", "Format fit", "convert"),
    entry(
        "fit-hint",
        "First tries by format for this item, so far. Accuracy is shown once a format has enough scored first tries.",
        "convert",
    ),
    entry(
        "fit-none",
        "No scored first tries for this item yet.",
        "convert",
    ),
];
