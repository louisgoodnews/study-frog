//! Deleting the open saved prompt and exporting the current graph as Markdown (EPIC-095 slice 7).

use super::types::{FileEffect, FileFault, FileNotice, Refusal};
use super::{failed, job, refuse};
use crate::effect::Effect;
use crate::state::State;

/// Requests deletion of the open saved prompt. The first click arms confirmation; the second deletes it.
pub(super) fn delete(state: &mut State) -> Vec<Effect> {
    let Some(name) = state.prompt_file.open.clone() else {
        return refuse(state, Refusal::NoOpenPrompt);
    };
    if !state.prompt_file.confirm_delete {
        state.prompt_file.confirm_delete = true;
        return Vec::new();
    }
    state.prompt_file.confirm_delete = false;
    state.prompt_file.notice = None;
    vec![job(FileEffect::Delete(name))]
}

/// Clears open-prompt metadata after a successful deletion and refreshes the saved-prompts list.
pub(super) fn deleted(state: &mut State, name: String) -> Vec<Effect> {
    let file = &mut state.prompt_file;
    file.open = None;
    file.clean = None;
    file.confirm = None;
    file.confirm_delete = false;
    file.name.clear();
    file.notice = Some(FileNotice::Deleted(name));
    vec![job(FileEffect::List)]
}

/// Requests Markdown export of the loaded graph.
pub(super) fn export(state: &mut State) -> Vec<Effect> {
    let Some(graph) = state.prompt_run.graph.clone() else {
        return refuse(state, Refusal::NoGraph);
    };
    state.prompt_file.notice = None;
    vec![job(FileEffect::Export(graph))]
}

/// Records the outcome of a Markdown export job.
pub(super) fn exported(state: &mut State, result: Result<Option<String>, FileFault>) -> Vec<Effect> {
    match result {
        Ok(Some(name)) => {
            state.prompt_file.notice = Some(FileNotice::Exported(name));
            Vec::new()
        }
        Ok(None) => {
            state.prompt_file.notice = Some(FileNotice::ExportCancelled);
            Vec::new()
        }
        Err(e) => failed(state, e),
    }
}
