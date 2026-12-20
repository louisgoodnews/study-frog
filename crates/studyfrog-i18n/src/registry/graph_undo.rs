//! The `graph-edit` entries of the key registry for removal and undo (EPIC-095): the Delete and Undo buttons, the selection
//! hint and the notice of a graph without a trigger. Generated from `locales/en/common.ftl`.

use super::{KeyEntry, entry};

/// Registry entries of the Builder's removal and undo, in the `common` area.
pub const GRAPH_UNDO: &[KeyEntry] = &[
    entry("graph-edit-delete", "Delete the selection", "common"),
    entry("graph-edit-undo", "Undo", "common"),
    entry(
        "graph-edit-select-hint",
        "Click a node or an edge to select it. Delete removes the selection; Ctrl+Z undoes the last change.",
        "common",
    ),
    entry(
        "graph-edit-no-trigger",
        "The graph has no trigger, so it cannot run until one is added. It can still be saved as a draft.",
        "common",
    ),
    entry(
        "graph-edit-undo-hint",
        "Undoes the last change to the graph. Ctrl+Z does the same.",
        "common",
    ),
];
