//! Opening a saved prompt in the Builder, and renaming the open one (EPIC-095 slice 7). Unsaved changes are asked about first.

use studyfrog_core::prompt_graph::PromptGraph;

use super::checks::{has_unsaved, name_refusal};
use super::types::{FileEffect, FileNotice, Refusal};
use super::{job, refuse, typed};
use crate::effect::Effect;
use crate::state::State;

/// Opens the saved prompt, unless the graph has unsaved changes: then the first Open asks, and the same Open again
/// discards them.
pub(super) fn open(state: &mut State, name: String) -> Vec<Effect> {
    let unsaved = has_unsaved(state.prompt_run.graph.as_ref(), state.prompt_file.clean.as_ref());
    if unsaved && state.prompt_file.confirm.as_deref() != Some(name.as_str()) {
        state.prompt_file.confirm = Some(name);
        return refuse(state, Refusal::Unsaved);
    }
    state.prompt_file.confirm = None;
    state.prompt_file.notice = None;
    vec![job(FileEffect::Open(name))]
}

/// The saved prompt was read: it replaces the graph, and the Builder's edit view starts afresh, as a loaded graph does.
pub(super) fn opened(state: &mut State, name: String, mut graph: PromptGraph) -> Vec<Effect> {
    graph.name = name.clone();
    state.prompt_run.outgoing = None;
    state.prompt_run.branches.clear();
    state.prompt_run.branch_ask = None;
    state.prompt_edit = Default::default();
    state.prompt_run.graph = Some(graph.clone());
    let file = &mut state.prompt_file;
    file.open = Some(name.clone());
    file.name = name.clone();
    file.clean = Some(graph);
    file.confirm = None;
    file.notice = Some(FileNotice::Opened(name));
    Vec::new()
}

/// Renames the open saved prompt to the typed name. Refused without an open prompt, with unsaved changes (the file would
/// not hold them), or for a name that is not usable; a taken name is refused by the service.
pub(super) fn rename(state: &mut State) -> Vec<Effect> {
    let Some(old) = state.prompt_file.open.clone() else {
        return refuse(state, Refusal::NoOpenPrompt);
    };
    let new = typed(&state.prompt_file).to_owned();
    if let Some(why) = name_refusal(&new) {
        return refuse(state, why);
    }
    if has_unsaved(state.prompt_run.graph.as_ref(), state.prompt_file.clean.as_ref()) {
        return refuse(state, Refusal::RenameUnsaved);
    }
    if new == old {
        return Vec::new();
    }
    state.prompt_file.notice = None;
    vec![job(FileEffect::Rename(old, new))]
}

/// The open saved prompt has the new name, in the graph of the run section and in its saved copy too.
pub(super) fn renamed(state: &mut State, new: String) -> Vec<Effect> {
    if let Some(graph) = state.prompt_run.graph.as_mut() {
        graph.name = new.clone();
    }
    let file = &mut state.prompt_file;
    if let Some(clean) = file.clean.as_mut() {
        clean.name = new.clone();
    }
    file.open = Some(new.clone());
    file.name = new.clone();
    file.notice = Some(FileNotice::Renamed(new));
    vec![job(FileEffect::List)]
}
