//! The `graph-edit` entries of the key registry: the palette, the hint and the refusal of the Builder's editing (EPIC-095
//! slice 4). Generated from `locales/en/common.ftl`.

use super::{KeyEntry, entry};

/// Registry entries of the Builder's palette and its refused change, in the `common` area.
pub const GRAPH_EDIT: &[KeyEntry] = &[
    entry("graph-edit-add", "Add a node", "common"),
    entry("graph-edit-source-library", "Library prompt", "common"),
    entry("graph-edit-source-blank", "Own text", "common"),
    entry(
        "graph-edit-blank-hint",
        "Type the text of the node",
        "common",
    ),
    entry(
        "graph-edit-hint",
        "Drag a title to move a node. Drag from an output dot to an input dot to connect them.",
        "common",
    ),
    entry(
        "graph-edit-refused",
        "The change was not made. { $why }",
        "common",
    ),
    entry(
        "graph-edit-add-hint",
        "Adds a node of this kind to the graph, from the source chosen beside it.",
        "common",
    ),
    entry(
        "graph-edit-add-condition-hint",
        "Adds a condition that checks the file type chosen beside it.",
        "common",
    ),
];
