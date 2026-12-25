//! The `ui-editor` entries of the key registry, part 7 (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-editor` area (part 7).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-editor-md-macros-intro",
        "Type one; it turns into Markdown at the closing brace.",
        "ui-editor",
    ),
    entry(
        "ui-editor-md-macros-hint",
        "Macros you can type: the name, then the closing brace, turns into Markdown.",
        "ui-editor",
    ),
    entry(
        "ui-editor-md-macros-a11y",
        "Macros for { $name }",
        "ui-editor",
    ),
    entry("ui-editor-md-picture", "Picture", "ui-editor"),
    entry(
        "ui-editor-md-picture-hint",
        "Adds a picture here.",
        "ui-editor",
    ),
    entry(
        "ui-editor-md-picture-a11y",
        "Add a picture to { $name }",
        "ui-editor",
    ),
    entry(
        "ui-editor-md-picture-file-hint",
        "Add a picture from a file",
        "ui-editor",
    ),
    entry("ui-editor-preview-contents", "Contents", "ui-editor"),
    entry(
        "ui-editor-preview-no-headings",
        "This note has no headings yet.",
        "ui-editor",
    ),
    entry(
        "ui-editor-preview-scroll-hint",
        "Scrolls to this heading.",
        "ui-editor",
    ),
    entry(
        "ui-editor-occlusion-make",
        "Make this an image occlusion card",
        "ui-editor",
    ),
    entry(
        "ui-editor-occlusion-make-hint",
        "Hide parts of the picture and ask for them one by one",
        "ui-editor",
    ),
    entry(
        "ui-editor-occlusion-heading",
        "Image occlusion",
        "ui-editor",
    ),
    entry(
        "ui-editor-occlusion-intro",
        "Drag on the picture to hide a part; drag a box to move it, its lower right corner to resize it.",
        "ui-editor",
    ),
    entry(
        "ui-editor-occlusion-mode-hide-all",
        "Hide all, guess one",
        "ui-editor",
    ),
    entry(
        "ui-editor-occlusion-mode-hide-one",
        "Hide one, guess one",
        "ui-editor",
    ),
    entry(
        "ui-editor-occlusion-stop",
        "Stop using occlusion",
        "ui-editor",
    ),
    entry(
        "ui-editor-occlusion-stop-hint",
        "Stops using the picture mask for this card.",
        "ui-editor",
    ),
    entry(
        "ui-editor-occlusion-count",
        "{ $count } mask(s). Click one to label or delete it.",
        "ui-editor",
    ),
    entry(
        "ui-editor-occlusion-mask-label",
        "Label of mask { $number }",
        "ui-editor",
    ),
    entry(
        "ui-editor-occlusion-mask-hint",
        "what it hides",
        "ui-editor",
    ),
    entry(
        "ui-editor-occlusion-mask-delete",
        "Delete mask { $number }",
        "ui-editor",
    ),
    entry(
        "ui-editor-occlusion-mask-delete-hint",
        "Deletes this picture mask.",
        "ui-editor",
    ),
];
