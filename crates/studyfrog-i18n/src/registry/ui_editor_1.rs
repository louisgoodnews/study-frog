//! The `ui-editor` entries of the key registry, part 1 (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-editor` area (part 1).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-editor-canvas-absent",
        "{ $title } has no canvas yet. Nothing is saved until you change the canvas.",
        "ui-editor",
    ),
    entry("ui-editor-canvas-create", "Create canvas", "ui-editor"),
    entry(
        "ui-editor-canvas-create-hint",
        "Starts an empty canvas for this stack. Nothing is saved until you change it.",
        "ui-editor",
    ),
    entry(
        "ui-editor-canvas-unreadable",
        "This canvas cannot be read, so it is not shown or changed.",
        "ui-editor",
    ),
    entry("ui-editor-canvas-this-stack", "This stack", "ui-editor"),
    entry(
        "ui-editor-canvas-empty-hint",
        "FrogCanvas not initialized. Select a stack with a canvas to begin.",
        "ui-editor",
    ),
    entry("ui-editor-canvas-title", "FrogCanvas", "ui-editor"),
    entry(
        "ui-editor-canvas-counts",
        "{ $nodes } nodes · { $edges } edges · { $frames } frames",
        "ui-editor",
    ),
    entry("ui-editor-canvas-reset-view", "Reset View", "ui-editor"),
    entry(
        "ui-editor-canvas-reset-view-hint",
        "Puts the view back the way it was at the start.",
        "ui-editor",
    ),
    entry("ui-editor-canvas-zoom-out-hint", "Zooms out.", "ui-editor"),
    entry("ui-editor-canvas-zoom-in-hint", "Zooms in.", "ui-editor"),
    entry(
        "ui-editor-canvas-zoom-percent",
        "{ $percent }%",
        "ui-editor",
    ),
    entry("ui-editor-canvas-cancel-link", "Cancel link", "ui-editor"),
    entry(
        "ui-editor-canvas-cancel-link-hint",
        "Stops linking. Click another node to link to it, or empty canvas to cancel.",
        "ui-editor",
    ),
    entry("ui-editor-canvas-link", "Link", "ui-editor"),
    entry(
        "ui-editor-canvas-link-hint",
        "Links the selected node to the next node you click.",
        "ui-editor",
    ),
    entry("ui-editor-canvas-delete", "Delete", "ui-editor"),
    entry(
        "ui-editor-canvas-delete-hint",
        "Deletes the selected node and the links to it.",
        "ui-editor",
    ),
    entry("ui-editor-canvas-add-note", "Add note", "ui-editor"),
    entry(
        "ui-editor-canvas-add-note-hint",
        "Adds a note at the centre of the view.",
        "ui-editor",
    ),
    entry(
        "ui-editor-canvas-preview-title",
        "Card Preview",
        "ui-editor",
    ),
    entry("ui-editor-canvas-preview-id", "ID: { $id }", "ui-editor"),
    entry(
        "ui-editor-canvas-preview-open",
        "Open in Editor",
        "ui-editor",
    ),
    entry(
        "ui-editor-canvas-preview-open-hint",
        "Opens this in the Markdown editor.",
        "ui-editor",
    ),
    entry("ui-editor-canvas-preview-close", "Close", "ui-editor"),
    entry(
        "ui-editor-canvas-preview-close-hint",
        "Closes this.",
        "ui-editor",
    ),
    entry("ui-editor-graph-section-map", "Map", "ui-editor"),
    entry(
        "ui-editor-graph-section-map-hint",
        "Shows the items as a drawn graph.",
        "ui-editor",
    ),
    entry("ui-editor-graph-section-list", "List", "ui-editor"),
    entry(
        "ui-editor-graph-section-list-hint",
        "Shows the items as a list you can read and open.",
        "ui-editor",
    ),
    entry("ui-editor-graph-loading", "Loading the graph…", "ui-editor"),
];
