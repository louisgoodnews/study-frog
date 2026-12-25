//! Opening and closing the wizard (STORY-0212, TASK-0299): the first-boot start, a reopen from Settings, and the
//! close when the user finishes. Pure: the checks that run on open are effects. The state is changed in place.

use studyfrog_config::wizard::{self as flow, Wizard};

use super::navigate::{entered, note_leaving};
use crate::effect::{Effect, EffectAssistant};
use crate::state::State;
use crate::view::wizard::types::{WizardEffect, flow_of, name_of};

/// The wizard after the first vault is chosen: the vault was the only thing remembered before (STORY-0212).
pub fn first_boot(state: &mut State) -> Vec<Effect> {
    studyfrog_logging::info!("first boot: the first vault is chosen, the setup wizard starts");
    begin(state)
}

/// Open the wizard at its first optional step, in place. The checks start here (the MiniLM files, the Ollama
/// service and the saved connections), so the steps show what is really set up.
pub fn begin(state: &mut State) -> Vec<Effect> {
    open_at(state, flow::Step::LocalModel)
}

/// Open the wizard directly at `step`, probe installed models/connections, and run that step's arrival work.
pub fn open_at(state: &mut State, step: flow::Step) -> Vec<Effect> {
    let start = flow::start();
    let target = if step == flow::Step::Vault {
        flow::current(&start)
    } else {
        step
    };
    state.wizard.open = true;
    state.wizard.flow = Some(flow::goto(&start, target));
    studyfrog_logging::info!("setup wizard opened at step {}", name_of(target));
    studyfrog_debugging::checkpoint("ui.wizard", "opened");
    let mut effects = vec![
        Effect::Wizard(WizardEffect::Probe),
        Effect::Assistant(EffectAssistant::LoadAgent),
    ];
    for effect in entered(state, target) {
        if !effects.contains(&effect) {
            effects.push(effect);
        }
    }
    effects
}

/// The flow while the wizard is open; `None` when it is closed, so a message then changes nothing.
pub(super) fn open_flow(state: &State) -> Option<Wizard> {
    state.wizard.open.then(|| flow_of(&state.wizard))
}

/// Close the wizard. The step it closed on is logged, and a download still running is noted by `note_leaving`.
pub fn finish(state: &mut State) -> Vec<Effect> {
    let Some(before) = open_flow(state) else {
        return Vec::new();
    };
    note_leaving(state, &before, "finish");
    studyfrog_logging::info!(
        "setup wizard closed at step {}",
        name_of(flow::current(&before))
    );
    state.wizard.open = false;
    state.wizard.flow = None;
    Vec::new()
}
