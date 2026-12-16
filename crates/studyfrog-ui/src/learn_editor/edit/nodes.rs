//! Adds and removes the steps of the open learn mode, and says where each step is drawn. Pure.

use studyfrog_rehearsal::learn_graph::{LearnGraph, Node};
use studyfrog_service::learn_mode_store::kind_name;

use super::refresh;
use crate::learn_editor::LearnEditor;

/// The next node id that no node has yet: `n1`, `n2`, and so on.
fn fresh_id(g: &LearnGraph) -> String {
    (1..)
        .map(|k| format!("n{k}"))
        .find(|id| !g.nodes.iter().any(|n| &n.id == id))
        .unwrap_or_default()
}

/// Where a node is drawn: its saved place, or a grid place by its index when it has none yet.
pub fn pos_of(e: &LearnEditor, id: &str) -> [f32; 2] {
    if let Some(p) = e.layout.get(id) {
        return *p;
    }
    let index = e.graph.nodes.iter().position(|n| n.id == id).unwrap_or(0);
    let (col, row) = (index % 3, index / 3);
    [20.0 + col as f32 * 240.0, 30.0 + row as f32 * 110.0]
}

/// Add a step of the chosen kind, labelled as typed (or by its kind), at `at` when the canvas placed it.
pub(super) fn add_node(e: &mut LearnEditor, at: Option<[f32; 2]>) {
    let id = fresh_id(&e.graph);
    let label = if e.label.trim().is_empty() {
        kind_name(e.kind).to_owned()
    } else {
        e.label.trim().to_owned()
    };
    if let Some(p) = at {
        e.layout.insert(id.clone(), p);
    }
    e.graph.nodes.push(Node {
        id,
        kind: e.kind,
        label,
    });
    e.label.clear();
    refresh(e);
}

/// Remove a step, its wires and its place.
pub(super) fn remove_node(e: &mut LearnEditor, id: &str) {
    e.graph.nodes.retain(|n| n.id != id);
    e.graph.edges.retain(|w| w.from != id && w.to != id);
    e.layout.remove(id);
    if e.selected.as_deref() == Some(id) {
        e.selected = None;
    }
    // Removing wires shifts the indices of the others, so no wire stays selected.
    e.selected_wire = None;
    refresh(e);
}
