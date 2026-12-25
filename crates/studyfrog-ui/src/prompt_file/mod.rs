//! The Builder's saved prompts (EPIC-095 slice 7): save the graph under a name, open a saved prompt in its place, and
//! rename the open one. `update` changes the state and asks for the file work as effects; the worker does the files and
//! sends the results back as `FileMsg` values.

mod checks;
mod manage;
mod save;
mod steps;
mod types;

#[cfg(test)]
mod tests;

pub use types::{FileEffect, FileFault, FileMsg, FileNotice, PromptFile, Refusal};

use crate::effect::Effect;
use crate::state::State;

use manage::{delete, deleted, export, exported};
use save::{save, saved};
use steps::{open, opened, rename, renamed};

/// Applies one message of the Builder's toolbar, or the result of a file job, and returns the jobs to do.
pub fn update(state: &mut State, msg: FileMsg) -> Vec<Effect> {
    match msg {
        FileMsg::Name(name) => {
            state.prompt_file.name = name;
            Vec::new()
        }
        FileMsg::Refresh => vec![job(FileEffect::List)],
        FileMsg::Save => save(state),
        FileMsg::Open(name) => open(state, name),
        FileMsg::Rename => rename(state),
        FileMsg::Delete => delete(state),
        FileMsg::Export => export(state),
        FileMsg::Listed(Ok(list)) => {
            state.prompt_file.list = list;
            Vec::new()
        }
        FileMsg::Listed(Err(e)) => failed(state, e),
        FileMsg::Saved(Ok(graph)) => saved(state, graph),
        FileMsg::Saved(Err(e)) => failed(state, e),
        FileMsg::Opened(name, Ok(graph)) => opened(state, name, graph),
        FileMsg::Opened(_, Err(e)) => failed(state, e),
        FileMsg::Renamed(Ok(new)) => renamed(state, new),
        FileMsg::Renamed(Err(e)) => failed(state, e),
        FileMsg::Deleted(Ok(name)) => deleted(state, name),
        FileMsg::Deleted(Err(e)) => failed(state, e),
        FileMsg::Exported(result) => exported(state, result),
    }
}

/// The effect of one file job.
fn job(effect: FileEffect) -> Effect {
    Effect::PromptFile(effect)
}

/// Sets the notice of a refused step and asks for no file work.
fn refuse(state: &mut State, why: Refusal) -> Vec<Effect> {
    state.prompt_file.notice = Some(FileNotice::Refused(why));
    Vec::new()
}

/// Shows a failed step's reason.
fn failed(state: &mut State, e: FileFault) -> Vec<Effect> {
    state.prompt_file.notice = Some(FileNotice::Failed(e));
    Vec::new()
}

/// The name typed, trimmed; the box's text is what Save and Rename use.
fn typed(file: &PromptFile) -> &str {
    file.name.trim()
}
