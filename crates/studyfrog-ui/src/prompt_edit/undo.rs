//! The undo history of the Builder (EPIC-095 removal and undo): the graphs before the last changes, oldest first, at most
//! `LIMIT` of them. A node's position is in its graph (DEC-0114), so a graph snapshot covers moves too. Pure: the reducer
//! captures the graph before an accepted change and restores it on Undo. No redo.

use studyfrog_core::prompt_graph::PromptGraph;

use super::types::Model;

/// The most changes that can be undone. When the history is full, the oldest state is dropped.
pub const LIMIT: usize = 50;

/// The graphs before each recorded change, oldest first, at most `LIMIT`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct History {
    /// The recorded graphs, oldest first.
    pub steps: Vec<PromptGraph>,
}

/// The graph of the model now, to record before a change.
pub fn capture(m: &Model) -> PromptGraph {
    m.graph.clone()
}

/// True when the graph differs from the one recorded before a change.
pub fn changed(before: &PromptGraph, m: &Model) -> bool {
    *before != m.graph
}

/// Records a graph in the history, dropping the oldest one when the history is full.
pub fn push(history: &mut History, step: PromptGraph) {
    if history.steps.len() >= LIMIT {
        history.steps.remove(0);
    }
    history.steps.push(step);
}

/// True when there is a change to undo.
pub fn can_undo(history: &History) -> bool {
    !history.steps.is_empty()
}

/// Undoes the last recorded change: the graph comes back, and the selection, the error and the notice are cleared.
/// Nothing is recorded. With an empty history the model is returned unchanged.
pub fn undo(mut m: Model) -> Model {
    let Some(step) = m.view.history.steps.pop() else {
        return m;
    };
    m.graph = step;
    m.view.selection = None;
    m.view.error = None;
    m.view.notice = None;
    m
}
