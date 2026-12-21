//! The `graph-canvas` entries of the key registry: the Library and Builder switch and the read-only canvas of the
//! Builder (EPIC-095 slice 3). Generated from `locales/en/common.ftl`.

use super::{KeyEntry, entry};

/// Registry entries of the Builder canvas and the Library and Builder switch, in the `common` area.
pub const GRAPH_CANVAS: &[KeyEntry] = &[
    entry("prompts-part-library", "Library", "common"),
    entry("prompts-part-builder", "Builder", "common"),
    entry(
        "graph-canvas-empty",
        "No prompt graph is loaded. Load a graph file in the Library view, then open the Builder.",
        "common",
    ),
    entry(
        "graph-canvas-hint",
        "Drag empty space to pan, scroll to zoom.",
        "common",
    ),
    entry("graph-canvas-kind-trigger", "Trigger", "common"),
    entry("graph-canvas-kind-action", "Action", "common"),
    entry("graph-canvas-kind-condition", "Condition", "common"),
    entry("graph-canvas-kind-task", "Task", "common"),
    entry("graph-canvas-blank-empty", "Empty text", "common"),
    entry("graph-canvas-rule-code", "Source code", "common"),
    entry("graph-canvas-rule-markdown", "Markdown", "common"),
    entry("graph-canvas-rule-pdf", "PDF", "common"),
    entry("graph-canvas-rule-csv", "CSV table", "common"),
    entry("graph-canvas-rule-other", "Other file", "common"),
];
