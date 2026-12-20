//! The state and messages of the Builder's editing (EPIC-095 slice 4): where the user moved each node, and the last refused
//! change. The graph itself stays in the run section (`prompt_run.graph`), so a run uses what the Builder shows.

use std::collections::BTreeMap;

use studyfrog_core::prompt_graph::validate::GraphError;
use studyfrog_core::prompt_graph::{NodeKind, NodeSource, PromptGraph};

/// A node's top-left corner in whole world units. Whole units keep the messages comparable (`Eq`).
pub type Spot = (i32, i32);

/// What the editor keeps beyond the graph: where nodes were moved to, and the last refused change.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EditView {
    /// Where the user moved each node, by node id. A node not listed sits where the layout puts it.
    pub spots: BTreeMap<String, Spot>,
    /// The last change that was refused, shown above the canvas until the next change.
    pub error: Option<GraphError>,
}

/// The reducer's state: the graph and the view state, together.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Model {
    /// The graph being edited.
    pub graph: PromptGraph,
    /// The view state: moved nodes and the last refused change.
    pub view: EditView,
}

/// What the user does on the Builder canvas or its palette.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditMsg {
    /// Add a node of this kind and content, at the end of the graph.
    Add {
        /// What the node does.
        kind: NodeKind,
        /// The library prompt, the typed text, or the file-type rule of the node.
        source: NodeSource,
    },
    /// Move a node so that its top-left corner is at `to`, in whole world units.
    Move {
        /// The id of the node.
        id: String,
        /// The new top-left corner.
        to: Spot,
    },
    /// Connect an output port to an input port. Each end is the node's id and the port's index.
    Connect {
        /// The output port the edge leaves: node id and port index.
        from: (String, usize),
        /// The input port the edge enters: node id and port index.
        to: (String, usize),
    },
}
