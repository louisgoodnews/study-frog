//! The undo history of the Builder (EPIC-095 removal and undo): the states before the last changes, oldest first, at most
//! `LIMIT` of them. Pure: the reducer captures a state before an accepted change and restores it on Undo. No redo.

use std::collections::BTreeMap;

use studyfrog_core::prompt_graph::PromptGraph;

use super::types::{Model, Spot};

/// The most changes that can be undone. When the history is full, the oldest state is dropped.
pub const LIMIT: usize = 50;

/// What the editor held before a change: the graph and where the nodes were moved to.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Snapshot {
    /// The graph before the change.
    pub graph: PromptGraph,
    /// The moved spots before the change, by node id.
    pub spots: BTreeMap<String, Spot>,
}

/// The states before each recorded change, oldest first, at most `LIMIT`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct History {
    /// The recorded states, oldest first.
    pub steps: Vec<Snapshot>,
}

/// The state of the model now, as a snapshot.
pub fn capture(m: &Model) -> Snapshot {
    Snapshot {
        graph: m.graph.clone(),
        spots: m.view.spots.clone(),
    }
}

/// True when the model differs from the snapshot taken before a change: the graph or a spot.
pub fn changed(before: &Snapshot, m: &Model) -> bool {
    before.graph != m.graph || before.spots != m.view.spots
}

/// Records a state in the history, dropping the oldest one when the history is full.
pub fn push(history: &mut History, step: Snapshot) {
    if history.steps.len() >= LIMIT {
        history.steps.remove(0);
    }
    history.steps.push(step);
}

/// True when there is a change to undo.
pub fn can_undo(history: &History) -> bool {
    !history.steps.is_empty()
}

/// Undoes the last recorded change: the graph and the spots come back, and the selection, the error and the notice are
/// cleared. Nothing is recorded. With an empty history the model is returned unchanged.
pub fn undo(mut m: Model) -> Model {
    let Some(step) = m.view.history.steps.pop() else {
        return m;
    };
    m.graph = step.graph;
    m.view.spots = step.spots;
    m.view.selection = None;
    m.view.error = None;
    m.view.notice = None;
    m
}
