//! Moving between the wizard's steps (STORY-0212, TASK-0299): next, previous, skip and jump to a step. Each move
//! logs the step it leaves, and runs what the step needs when the user arrives.

use studyfrog_config::wizard::{self as flow, Step, Wizard};

use super::lifecycle::open_flow;
use crate::agent_types::ollama::OllamaMsg;
use crate::effect::Effect;
use crate::state::State;
use crate::view::wizard::types::{WizardEffect, name_of};

/// What a step needs when the user comes to it: the Ollama check on the local-model step, the MiniLM probe on its own.
pub(super) fn entered(state: State, step: Step) -> (State, Vec<Effect>) {
    match step {
        Step::LocalModel if !state.agent.ollama.busy => {
            crate::agent_types::ollama::update(state, OllamaMsg::Refresh)
        }
        Step::Minilm => (state, vec![Effect::Wizard(WizardEffect::Probe)]),
        _ => (state, Vec::new()),
    }
}

/// Move one step by `by`, which is `flow::next` or `flow::previous`; `how` names the move in the log.
pub(super) fn move_by(state: State, by: fn(&Wizard) -> Wizard, how: &str) -> (State, Vec<Effect>) {
    let Some(before) = open_flow(&state) else {
        return (state, Vec::new());
    };
    note_leaving(&state, &before, how);
    let next = by(&before);
    set_flow(state, next, how)
}

/// Skip the current optional step. The vault and the summary cannot be skipped.
pub(super) fn skip(state: State) -> (State, Vec<Effect>) {
    let Some(before) = open_flow(&state) else {
        return (state, Vec::new());
    };
    let step = flow::current(&before);
    if matches!(step, Step::Vault | Step::Summary) {
        return (state, Vec::new());
    }
    note_leaving(&state, &before, "skip");
    studyfrog_logging::info!("step {} skipped", name_of(step));
    let next = flow::skip(&before);
    set_flow(state, next, "skip")
}

/// Jump straight to `step`, as chosen from the stepper.
pub(super) fn goto(state: State, step: Step) -> (State, Vec<Effect>) {
    let Some(before) = open_flow(&state) else {
        return (state, Vec::new());
    };
    note_leaving(&state, &before, "goto");
    let next = flow::goto(&before, step);
    set_flow(state, next, "goto")
}

/// The user leaves the MiniLM step without a download: that is a decline, and it is logged as one.
pub(super) fn note_leaving(state: &State, before: &Wizard, how: &str) {
    let step = flow::current(before);
    if step == Step::Minilm && !state.wizard.minilm_installed {
        studyfrog_logging::info!("MiniLM download declined ({})", how);
    }
    studyfrog_debugging::check(
        "ui.wizard",
        !(step == Step::Minilm && state.wizard.downloading),
        "left the MiniLM step while its download runs",
    );
}

/// Store the new flow, log the step it reaches, and run that step's arrival work.
fn set_flow(mut state: State, next: Wizard, how: &str) -> (State, Vec<Effect>) {
    let step = flow::current(&next);
    studyfrog_logging::info!("step is now {} ({})", name_of(step), how);
    studyfrog_debugging::count("ui.wizard.step_changed");
    state.wizard.flow = Some(next);
    entered(state, step)
}
