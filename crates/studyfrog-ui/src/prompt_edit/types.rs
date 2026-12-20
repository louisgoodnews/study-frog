//! The state and messages of the Builder's editing (EPIC-095 slice 4 and removal): where the user moved each node, the
//! selection, the last refused change, the notice, and the undo history. The graph itself stays in the run section
//! (`prompt_run.graph`), so a run uses what the Builder shows.

use std::collections::BTreeMap;

use studyfrog_core::prompt_graph::validate::GraphError;
use studyfrog_core::prompt_graph::{Edge, NodeKind, NodeSource, PromptGraph};

use super::undo::History;

/// A node's top-left corner in whole world units. Whole units keep the messages comparable (`Eq`).
pub type Spot = (i32, i32);

/// What the user has selected on the canvas: a node by id, or an edge by value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    /// The node with this id.
    Node(String),
    /// The edge equal to this one.
    Edge(Edge),
}

/// A notice shown above the canvas until the next change. It is not an error: the change was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    /// The graph has no trigger now, so it cannot run until one is added.
    NoTrigger,
}

/// What the editor keeps beyond the graph: where nodes were moved to, the selection, the last refused change, the notice,
/// and the states to undo to.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EditView {
    /// Where the user moved each node, by node id. A node not listed sits where the layout puts it.
    pub spots: BTreeMap<String, Spot>,
    /// The last change that was refused, shown above the canvas until the next change.
    pub error: Option<GraphError>,
    /// The node or edge the user selected, if any.
    pub selection: Option<Selection>,
    /// The notice of the last change, if it left a note for the user.
    pub notice: Option<Notice>,
    /// The states before the last changes, for Undo.
    pub history: History,
}

/// The reducer's state: the graph and the view state, together.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Model {
    /// The graph being edited.
    pub graph: PromptGraph,
    /// The view state: moved nodes, selection, the last refused change and the undo history.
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
    /// Remove the node with this id, every edge that touches it, and its spot.
    RemoveNode(String),
    /// Remove this edge.
    RemoveEdge(Edge),
    /// Select a node or an edge, or nothing. A selection is not a change and is not undone.
    Select(Option<Selection>),
    /// Undo the last change: the state before it comes back. Nothing is recorded.
    Undo,
}
