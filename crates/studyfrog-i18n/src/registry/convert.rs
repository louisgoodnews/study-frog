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
    entry(
        "convert-handwriting-blank",
        "The model read no text on this page. Type the text instead.",
        "convert",
    ),
    entry(
        "convert-handwriting-failed",
        "The model could not read this page. Type the text instead.",
        "convert",
    ),
    entry(
        "convert-handwriting-kept",
        "The model read text, but you had typed some already, so your text is kept.",
        "convert",
    ),
    entry(
        "convert-handwriting-no-model",
        "The handwriting model is not installed. Type the text instead.",
        "convert",
    ),
    entry(
        "convert-handwriting-not-approved",
        "The handwriting model is not approved for use. Type the text instead.",
        "convert",
    ),
    entry(
        "convert-handwriting-read",
        "The model read this text. Check it against the handwriting before you press Save.",
        "convert",
    ),
    entry(
        "convert-handwriting-reading",
        "The model is reading the handwriting. The text appears here when it is ready.",
        "convert",
    ),
    entry("pdf-ink-select", "Select", "convert"),
    entry(
        "pdf-ink-select-hint",
        "Drag a rectangle over strokes on this page to select them for conversion.",
        "convert",
    ),
    entry("pdf-ink-convert-selection", "Convert selection", "convert"),
    entry(
        "pdf-ink-convert-selection-hint",
        "Opens a review for the selected strokes on this page, then Save makes a note.",
        "convert",
    ),
    entry(
        "pdf-ink-no-selection",
        "Select one or more strokes first.",
        "convert",
    ),
];
