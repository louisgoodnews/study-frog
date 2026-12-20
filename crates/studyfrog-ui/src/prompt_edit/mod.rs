//! Editing the prompt graph of the Builder (EPIC-095 slice 4 and removal): add, move, connect, remove, select and undo.
//! The reducer (`reduce`) is pure; `update` applies one message to the state, and keeps the edited graph in the run section.

mod reduce;
mod types;
mod undo;

#[cfg(test)]
mod tests;

pub use reduce::reduce;
pub use types::{EditMsg, EditView, Model, Notice, Selection, Spot};
pub use undo::can_undo;

use crate::effect::Effect;
use crate::state::State;

/// Applies one editing message to the graph of the run section and to the view state. Nothing happens without a graph.
/// A change to the graph drops the message prepared from the old graph, so Send cannot send a stale graph.
pub fn update(state: &mut State, msg: EditMsg) -> Vec<Effect> {
    let Some(graph) = state.prompt_run.graph.take() else {
        return Vec::new();
    };
    let before = graph.clone();
    let view = std::mem::take(&mut state.prompt_edit);
    let next = reduce(Model { graph, view }, msg);
    if next.graph != before {
        state.prompt_run.outgoing = None;
    }
    state.prompt_run.graph = Some(next.graph);
    state.prompt_edit = next.view;
    Vec::new()
}
