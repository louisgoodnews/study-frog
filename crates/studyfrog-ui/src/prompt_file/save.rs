//! Saving the Builder's graph under a name (EPIC-095 slice 7): the name is checked here, and the saved copy is kept.

use studyfrog_core::prompt_graph::PromptGraph;

use super::checks::name_refusal;
use super::types::{FileEffect, FileNotice, Refusal};
use super::{job, refuse, typed};
use crate::effect::Effect;
use crate::state::State;

/// Saves the graph under the typed name, or under its own name when the box is empty. The graph in the run section takes
/// the name, so the saved copy and the graph the user sees agree.
pub(super) fn save(state: &mut State) -> Vec<Effect> {
    let Some(graph) = state.prompt_run.graph.clone() else {
        return refuse(state, Refusal::NoGraph);
    };
    let name = match typed(&state.prompt_file) {
        "" => graph.name.trim().to_owned(),
        text => text.to_owned(),
    };
    if let Some(why) = name_refusal(&name) {
        return refuse(state, why);
    }
    let mut named = graph.clone();
    named.name = name;
    if named != graph {
        state.prompt_run.outgoing = None;
    }
    state.prompt_run.graph = Some(named.clone());
    state.prompt_file.notice = None;
    vec![job(FileEffect::Save(named))]
}

/// The graph was saved: it is the saved copy now, and the open prompt; the listing is refreshed.
pub(super) fn saved(state: &mut State, graph: PromptGraph) -> Vec<Effect> {
    let file = &mut state.prompt_file;
    file.open = Some(graph.name.clone());
    file.name = graph.name.clone();
    file.confirm = None;
    file.notice = Some(FileNotice::Saved(graph.name.clone()));
    file.clean = Some(graph);
    vec![job(FileEffect::List)]
}
