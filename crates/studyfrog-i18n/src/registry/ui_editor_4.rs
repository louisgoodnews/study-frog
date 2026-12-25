//! The `ui-editor` entries of the key registry, part 4 (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-editor` area (part 4).
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-editor-extract-sync", "Sync cards", "ui-editor"),
    entry(
        "ui-editor-extract-sync-hint",
        "Makes the cards in this note match what the note says.",
        "ui-editor",
    ),
    entry(
        "ui-editor-extract-title",
        "Extract / Sync cards",
        "ui-editor",
    ),
    entry(
        "ui-editor-extract-close",
        "Close the extraction",
        "ui-editor",
    ),
    entry(
        "ui-editor-extract-close-hint",
        "Closes the extraction panel.",
        "ui-editor",
    ),
    entry("ui-editor-extract-working", "Working…", "ui-editor"),
    entry(
        "ui-editor-extract-done",
        "Done: { $created } created, { $updated } updated.",
        "ui-editor",
    ),
    entry("ui-editor-extract-undo", "Undo the sync", "ui-editor"),
    entry(
        "ui-editor-extract-undo-hint",
        "Undoes the last sync of the cards in this note.",
        "ui-editor",
    ),
    entry("ui-editor-learn-canvas-heading", "Canvas", "ui-editor"),
    entry("ui-editor-learn-canvas-connect", "Connect", "ui-editor"),
    entry(
        "ui-editor-learn-canvas-connect-hint",
        "While this is on, click one step and then another to draw a wire between them. The condition is the one chosen in the form.",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-canvas-delete",
        "Delete selected",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-canvas-delete-hint",
        "Removes the selected wire, or else the selected step with its wires.",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-canvas-hint-start",
        "Click the step the wire starts from.",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-canvas-hint-end",
        "From { $from }: click the step the wire ends at.",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-canvas-hint-wire",
        "The wire is selected. Delete selected removes it.",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-canvas-hint-default",
        "Click empty space to add a step. Drag a step to move it.",
        "ui-editor",
    ),
    entry("ui-editor-learn-heading", "Learn modes", "ui-editor"),
    entry("ui-editor-learn-close", "Close", "ui-editor"),
    entry(
        "ui-editor-learn-close-hint",
        "Closes the learn-mode editor; a saved mode stays saved.",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-intro",
        "A learn mode is a graph of steps. A practice-only run follows it and keeps its own log; it changes no schedule.",
        "ui-editor",
    ),
    entry("ui-editor-learn-save", "Save mode", "ui-editor"),
    entry(
        "ui-editor-learn-save-hint",
        "Saves the mode into the vault. Disabled while the points below are open.",
        "ui-editor",
    ),
    entry("ui-editor-learn-start", "Start a run", "ui-editor"),
    entry(
        "ui-editor-learn-start-hint",
        "Runs the saved copy of this mode as a practice-only run: it changes no schedule.",
        "ui-editor",
    ),
    entry("ui-editor-learn-stored", "Stored modes", "ui-editor"),
    entry("ui-editor-learn-new-mode", "New mode", "ui-editor"),
    entry(
        "ui-editor-learn-new-mode-hint",
        "Starts an empty mode. Save it to keep it.",
        "ui-editor",
    ),
    entry("ui-editor-learn-none-saved", "None saved yet.", "ui-editor"),
    entry("ui-editor-learn-name", "Name", "ui-editor"),
    entry("ui-editor-learn-nodes", "Nodes", "ui-editor"),
];
