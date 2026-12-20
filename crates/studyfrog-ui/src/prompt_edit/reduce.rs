//! The pure reducer of the Builder's editing (EPIC-095 slice 4). It holds no window and no pointer: the canvas turns its
//! pointer events into `EditMsg` values, and this function applies them.

use studyfrog_core::prompt_graph::Edge;
use studyfrog_core::prompt_graph::edit::{add_node, connect};

use super::types::{EditMsg, Model};

/// Applies one change. A refused edge leaves the graph as it was and is kept as the error; any other change clears it.
pub fn reduce(mut m: Model, msg: EditMsg) -> Model {
    m.view.error = match msg {
        EditMsg::Add { kind, source } => {
            add_node(&mut m.graph, kind, source);
            None
        }
        EditMsg::Move { id, to } => {
            if let Some(node) = m.graph.nodes.iter_mut().find(|n| n.id == id) {
                node.position = Some(to);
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
    };
    m
}
