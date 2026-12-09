//! The wizard's message dispatch (STORY-0212, TASK-0299): routes each `WizardMsg` to the module that handles it.
//! Opening and closing live in `update::lifecycle`, moves between steps in `update::navigate`, and the MiniLM
//! download in `update::minilm`. Pure: probes and downloads are effects, and the executor answers with a message.

mod lifecycle;
mod minilm;
mod navigate;

pub use lifecycle::first_boot;

use studyfrog_config::wizard as flow;

use crate::effect::Effect;
use crate::state::State;
use crate::view::wizard::installed::installed_of;
use crate::view::wizard::pull;
use crate::view::wizard::types::{Probe, WizardMsg};

/// Advance the wizard by one message, by value. Kept for the callers not yet converted to `apply`.
pub fn update(mut state: State, msg: WizardMsg) -> (State, Vec<Effect>) {
    let effects = apply(&mut state, msg);
    (state, effects)
}

/// Advance the wizard by one message in place and return its effects.
pub fn apply(state: &mut State, msg: WizardMsg) -> Vec<Effect> {
    match msg {
        WizardMsg::Start => {
            studyfrog_logging::info!("setup wizard reopened from Settings");
            lifecycle::begin(state)
        }
        WizardMsg::Next => navigate::move_by(state, flow::next, "next"),
        WizardMsg::Previous => navigate::move_by(state, flow::previous, "previous"),
        WizardMsg::Skip => navigate::skip(state),
        WizardMsg::Goto(step) => navigate::goto(state, step),
        WizardMsg::Finish => lifecycle::finish(state),
        WizardMsg::ConfirmMinilm => minilm::confirm_minilm(state),
        WizardMsg::Probed(probe) => probed(state, probe),
        WizardMsg::Fetched(result) => minilm::fetched(state, result),
        WizardMsg::ConfirmPull => pull::confirm_pull(state),
        WizardMsg::Pulled(result) => pull::pulled(state, result),
        WizardMsg::Speech(msg) => crate::view::wizard::speech::apply(state, msg),
    }
}

/// Store what the probe found: the MiniLM files, the plan, and the speech models.
fn probed(state: &mut State, probe: Probe) -> Vec<Effect> {
    state.wizard.minilm_installed = probe.minilm_installed;
    state.wizard.plan = probe.plan;
    state.wizard.speech = crate::view::wizard::speech::merge(&state.wizard.speech, probe.speech);
    state.wizard.speech_present = probe.speech_present;
    studyfrog_debugging::dump("ui.wizard", "installed", &installed_of(state));
    Vec::new()
}
