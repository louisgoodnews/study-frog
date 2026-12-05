//! Starting the learn-mode editor: opening the saved layout for a new or existing graph.

use super::{LearnEditor, LearnEffect};
use crate::effect::Effect;
use crate::modal::Modal;
use crate::state::State;
use studyfrog_rehearsal::learn_graph::LearnGraph;

/// Start the open mode: only a saved mode with no reasons can run. The dialog closes; the run view takes over.
pub(super) fn start(state: &mut State) -> Vec<Effect> {
    let file = match state.modal.as_ref() {
        Some(Modal::LearnEditor(e)) if e.reasons.is_empty() => e.file.clone(),
        _ => None,
    };
    match file {
        Some(file) => {
            state.modal = None;
            state.rehearse.starting = true;
            vec![Effect::Learn(LearnEffect::Start(file))]
        }
        None => {
            if let Some(Modal::LearnEditor(e)) = state.modal.as_mut() {
                e.notice = Some("Save the mode before it can run.".to_owned());
            }
            Vec::new()
        }
    }
}

/// The run of a learn mode is made: it begins, or the error is shown.
pub(super) fn started(
    state: State,
    result: Result<(studyfrog_core::run::Run, LearnGraph), String>,
) -> (State, Vec<Effect>) {
    match result {
        Ok((run, graph)) => {
            let started = crate::msg::rehearsal::StartedRun {
                run,
                formats: Default::default(),
            };
            crate::run_update::begin_run(state, started, Some(graph))
        }
        Err(why) => {
            let mut state = state;
            state.rehearse.starting = false;
            crate::run_update::error(state, format!("Could not start the run: {why}"))
        }
    }
}
