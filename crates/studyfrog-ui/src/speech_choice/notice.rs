//! The first-use notice for voice (DEC-0101 item 7): shown once, and the push-to-talk and read-aloud controls wait
//! until the learner has acknowledged it. The acknowledgement is saved in the app settings.

use studyfrog_core::settings::AppSettings;

use crate::effect::{Effect, EffectVault};
use crate::state::State;

/// Whether the notice is still to be shown, so voice controls must not start yet.
pub fn needed(app: &AppSettings) -> bool {
    !app.speech_notice_acknowledged
}

/// Records the acknowledgement in place and returns the effect that saves the app settings.
pub fn acknowledge(state: &mut State) -> Vec<Effect> {
    state.app.speech_notice_acknowledged = true;
    vec![Effect::Vault(EffectVault::SaveAppSettings(state.app.clone()))]
}
