//! The MiniLM download on the wizard's MiniLM step (STORY-0212, TASK-0299): the click that starts it, and the result
//! that ends it. The download itself is an effect; the executor answers with `Fetched`. The state is changed in place.

use crate::effect::Effect;
use crate::state::State;
use crate::view::wizard::types::WizardEffect;

/// The user confirms the MiniLM download. It starts only when the wizard is open, a plan exists, and no download runs.
pub fn confirm_minilm(state: &mut State) -> Vec<Effect> {
    let w = &state.wizard;
    if !w.open || w.downloading || w.minilm_installed || w.plan.is_none() {
        return Vec::new();
    }
    state.wizard.downloading = true;
    state.wizard.download_error = None;
    studyfrog_logging::info!("MiniLM download confirmed by the user");
    vec![Effect::Wizard(WizardEffect::FetchMinilm)]
}

/// The download ended. On success the files are checked again by a probe; on failure the error is shown.
pub fn fetched(state: &mut State, result: Result<(), String>) -> Vec<Effect> {
    state.wizard.downloading = false;
    match result {
        Ok(()) => {
            studyfrog_logging::info!("MiniLM download finished and its files checked");
            state.wizard.download_error = None;
            vec![Effect::Wizard(WizardEffect::Probe)]
        }
        Err(e) => {
            log_fetch_failed(&e);
            state.wizard.download_error = Some(e);
            Vec::new()
        }
    }
}

/// Logs a failed MiniLM download. One log call per function keeps `fetched` simple.
fn log_fetch_failed(why: &str) {
    studyfrog_logging::warn!("MiniLM download failed: {why}");
}
