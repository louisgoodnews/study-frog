//! The picture placeholders of Markdown text (EPIC-093): a picture that is missing, outside the vault or
//! unreadable. Their English text is in the `common` file of the English catalogue.

use super::{KeyEntry, entry};

/// Registry entries of the picture placeholders.
pub const PICTURE: &[KeyEntry] = &[
    entry("picture-named", "[picture: { $name }]", "picture"),
    entry("picture-loading", "[loading picture: { $name }]", "picture"),
    entry(
        "picture-failed",
        "[picture: { $name } could not be shown]",
        "picture",
    ),
    entry(
        "picture-outside-hint",
        "Only pictures inside the vault are shown.",
        "picture",
    ),
    entry(
        "picture-outside-text",
        "[picture: { $path }] Only pictures inside the vault are shown.",
        "picture",
    ),
    entry(
        "picture-rotate-right",
        "Save a copy turned right",
        "picture",
    ),
    entry("picture-rotate-left", "Save a copy turned left", "picture"),
    entry("picture-crop", "Crop the picture", "picture"),
    entry(
        "picture-crop-hint",
        "Drag over the picture to choose the part to keep.",
        "picture",
    ),
    entry("picture-crop-confirm", "Save a cropped copy", "picture"),
    entry("picture-crop-cancel", "Cancel", "picture"),
    entry(
        "picture-rotate-right-hint",
        "Saves a copy of the picture turned a quarter turn to the right. The original is kept.",
        "picture",
    ),
    entry(
        "picture-rotate-left-hint",
        "Saves a copy of the picture turned a quarter turn to the left. The original is kept.",
        "picture",
    ),
    entry(
        "picture-crop-confirm-hint",
        "Saves the chosen part as a new copy. The original is kept.",
        "picture",
    ),
    entry(
        "picture-crop-cancel-hint",
        "Ends the crop without saving anything.",
        "picture",
    ),
];
