//! The `picture` entries for resizing, annotating, and replacing edited pictures (EPIC-094).
//! Their English text lives in `locales/en/common.ftl`.

use super::{KeyEntry, entry};

/// Registry entries of the picture editor's resize and annotation controls.
pub const PICTURE_EDIT: &[KeyEntry] = &[
    entry("picture-edit-actions", "Edit picture…", "picture"),
    entry(
        "picture-edit-actions-hint",
        "Opens crop, rotate, resize, and annotate actions for this picture.",
        "picture",
    ),
    entry("picture-resize", "Resize the picture", "picture"),
    entry(
        "picture-resize-hint",
        "Saves a resized copy of the picture. The original is kept.",
        "picture",
    ),
    entry("picture-resize-width", "Width (px)", "picture"),
    entry("picture-resize-height", "Height (px)", "picture"),
    entry("picture-resize-keep-aspect", "Keep proportions", "picture"),
    entry(
        "picture-resize-filter-lanczos",
        "Smooth (Lanczos)",
        "picture",
    ),
    entry(
        "picture-resize-filter-nearest",
        "Sharp pixels (nearest)",
        "picture",
    ),
    entry("picture-resize-confirm", "Save a resized copy", "picture"),
    entry(
        "picture-resize-save-hint",
        "Saves a resized copy of the picture in the vault.",
        "picture",
    ),
    entry(
        "picture-resize-cancel-hint",
        "Closes resize mode without saving.",
        "picture",
    ),
    entry("picture-annotate", "Annotate a copy", "picture"),
    entry(
        "picture-annotate-hint",
        "Draw boxes, arrows, or text labels, then save a copy. The original is kept.",
        "picture",
    ),
    entry("picture-annotate-box", "Box", "picture"),
    entry("picture-annotate-arrow", "Arrow", "picture"),
    entry("picture-annotate-text", "Text", "picture"),
    entry("picture-annotate-label", "Label", "picture"),
    entry("picture-annotate-undo", "Undo mark", "picture"),
    entry(
        "picture-annotate-undo-hint",
        "Removes the last mark you added.",
        "picture",
    ),
    entry("picture-annotate-clear", "Clear marks", "picture"),
    entry(
        "picture-annotate-clear-hint",
        "Clears all marks on the picture.",
        "picture",
    ),
    entry("picture-annotate-confirm", "Save annotated copy", "picture"),
    entry(
        "picture-annotate-save-hint",
        "Saves a new marked copy of the picture in the vault.",
        "picture",
    ),
    entry(
        "picture-annotate-cancel-hint",
        "Closes annotation mode without saving.",
        "picture",
    ),
    entry(
        "picture-use-copy",
        "Use this copy in the open item",
        "picture",
    ),
    entry(
        "picture-use-copy-hint",
        "Replaces the picture path in the open item editor with this edited copy.",
        "picture",
    ),
    entry("picture-edited-notice", "Saved copy: { $path }", "picture"),
];
