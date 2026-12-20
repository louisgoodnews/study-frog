//! The pure reducer of the Builder's editing (EPIC-095 slice 4 and removal). It holds no window and no pointer: the canvas
//! turns its pointer events into `EditMsg` values, and this function applies them.

use studyfrog_core::prompt_graph::edit::{add_node, connect, remove_edge, remove_node};
use studyfrog_core::prompt_graph::validate::GraphError;
use studyfrog_core::prompt_graph::{Edge, NodeKind, PromptGraph};

use super::types::{EditMsg, Model, Notice, Selection};
use super::undo;

/// Applies one message. A refused change leaves the graph as it was, is kept as the error, and records nothing to undo.
/// An accepted change clears the error and the notice, and records the state before it if it changed something.
pub fn reduce(m: Model, msg: EditMsg) -> Model {
    match msg {
        EditMsg::Undo => undo::undo(m),
        EditMsg::Select(sel) => with_selection(m, sel),
        msg => change(m, msg),
    }
}

/// Keeps the selection. A selection is not a change: nothing is recorded.
fn with_selection(mut m: Model, sel: Option<Selection>) -> Model {
    m.view.selection = sel;
    m
}

/// Applies a change that may be undone, and records the state before it when it was accepted and changed something.
fn change(mut m: Model, msg: EditMsg) -> Model {
    let before = undo::capture(&m);
    m.view.notice = None;
    m.view.error = apply(&mut m, msg);
    if m.view.error.is_none() && undo::changed(&before, &m) {
        undo::push(&mut m.view.history, before);
    }
    if !selection_exists(&m) {
        m.view.selection = None;
    }
    m
}

/// Applies one change to the graph and the view. Returns the refusal, if the change was refused.
fn apply(m: &mut Model, msg: EditMsg) -> Option<GraphError> {
    match msg {
        EditMsg::Add { kind, source } => {
            add_node(&mut m.graph, kind, source);
            None
        }
        EditMsg::Move { id, to } => {
            if m.graph.nodes.iter().any(|n| n.id == id) {
                m.view.spots.insert(id, to);
            }
            None
        }
        EditMsg::Connect { from, to } => {
            let edge = Edge {
                from: from.0,
                from_port: from.1,
                to: to.0,
                to_port: to.1,
            };
            connect(&mut m.graph, edge).err()
        }
        EditMsg::RemoveNode(id) => {
            remove_node_here(m, &id);
            None
        }
        EditMsg::RemoveEdge(edge) => {
            remove_edge(&mut m.graph, &edge);
            None
        }
        EditMsg::Select(_) | EditMsg::Undo => None,
    }
}

/// Removes a node, its spot and its edges. A removal that leaves the graph with no trigger leaves a notice.
fn remove_node_here(m: &mut Model, id: &str) {
    if !remove_node(&mut m.graph, id) {
        return;
    }
    m.view.spots.remove(id);
    if !has_trigger(&m.graph) {
        m.view.notice = Some(Notice::NoTrigger);
    }
}

/// True when the graph has at least one trigger node.
fn has_trigger(graph: &PromptGraph) -> bool {
    graph.nodes.iter().any(|n| n.kind == NodeKind::Trigger)
}

/// True when the selected node or edge is still in the graph, or nothing is selected.
fn selection_exists(m: &Model) -> bool {
    match &m.view.selection {
        None => true,
        Some(Selection::Node(id)) => m.graph.nodes.iter().any(|n| &n.id == id),
        Some(Selection::Edge(edge)) => m.graph.edges.contains(edge),
    }
}
