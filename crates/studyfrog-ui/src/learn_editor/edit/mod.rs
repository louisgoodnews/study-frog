//! Edits to the open learn mode (STORY-0198): the graph's nodes and wires, the canvas layout, the refusals after
//! each edit, and what a save asks for. Pure; see `learn_editor` for the state and the messages.
//!
//! `nodes` edits the steps, `wires` edits the wires, and `dispatch` applies each message.

mod dispatch;
mod nodes;
mod wires;

use studyfrog_rehearsal::learn_graph::{check, reason};
use studyfrog_service::learn_mode_store::Layout;

use crate::learn_editor::LearnEditor;
use crate::view::help::tr;

pub(crate) use dispatch::apply;
pub use nodes::pos_of;

/// Recompute the refusals after an edit.
fn refresh(e: &mut LearnEditor) {
    let mut reasons = Vec::new();
    if e.graph.name.trim().is_empty() {
        reasons.push(tr("ui-editor-learn-need-name"));
    }
    reasons.extend(check(&e.graph).iter().map(reason));
    e.reasons = reasons;
}

/// The layout restricted to the steps the graph still has.
fn layout_of(e: &LearnEditor) -> Layout {
    e.layout
        .iter()
        .filter(|(id, _)| e.graph.nodes.iter().any(|n| &n.id == *id))
        .map(|(id, p)| (id.clone(), *p))
        .collect()
}
