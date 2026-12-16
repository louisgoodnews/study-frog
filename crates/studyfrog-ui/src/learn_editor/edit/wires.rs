//! Adds and removes the wires of the open learn mode. Pure.

use studyfrog_rehearsal::learn_graph::Edge;

use super::refresh;
use crate::learn_editor::LearnEditor;

/// Remove the wire with this index, if there is one.
pub(super) fn remove_wire(e: &mut LearnEditor, i: usize) {
    if i < e.graph.edges.len() {
        e.graph.edges.remove(i);
    }
    e.selected_wire = None;
    refresh(e);
}

/// Add the wire from the chosen start to the chosen end, with the chosen condition.
pub(super) fn add_wire(e: &mut LearnEditor) {
    if !e.from.is_empty() && !e.to.is_empty() {
        let when = (!e.when.is_empty()).then(|| e.when.clone());
        e.graph.edges.push(Edge {
            from: e.from.clone(),
            to: e.to.clone(),
            when,
        });
        refresh(e);
    }
}
