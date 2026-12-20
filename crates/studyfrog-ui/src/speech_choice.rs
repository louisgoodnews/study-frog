//! The speech-to-text model the user chose (STORY-0320, DEC-0035): read from the app settings, and the model in use
//! after the fallback rule. Pure: the presence of the model files is read by the wizard's probe, not here.

pub mod notice;
pub mod notice_view;
pub mod ptt;
pub mod ptt_level;
pub mod ptt_timer;
pub mod read_aloud;
pub mod read_exec;
pub mod read_view;

use std::path::Path;

use studyfrog_core::settings::AppSettings;
use studyfrog_speech::choice::{Resolved, SpeechModel, chosen_from, model_name, resolve};
use studyfrog_speech::stt_model::present_in;

use crate::effect::{Effect, EffectVault};
use crate::state::State;

/// The model the user chose; the recommended one when nothing is saved.
pub fn chosen_of(app: &AppSettings) -> SpeechModel {
    chosen_from(app.speech_model.as_deref())
}

/// The models whose files are present under `models_root`, found by the wizard's probe (STORY-0320).
pub fn present_models(models_root: &Path) -> Vec<SpeechModel> {
    [SpeechModel::Parakeet, SpeechModel::Whisper]
        .into_iter()
        .filter(|m| present_in(models_root, *m))
        .collect()
}

/// The model in use: the chosen one when its files are present, else the fallback; `None` when neither is present.
pub fn in_use(state: &State) -> Option<Resolved> {
    let present = &state.wizard.speech_present;
    resolve(chosen_of(&state.app), |m| present.contains(&m))
}

/// Remember the model the user chose, in place, and return the effect that saves the app settings.
pub fn set(state: &mut State, model: SpeechModel) -> Vec<Effect> {
    let app = AppSettings {
        speech_model: Some(model_name(model).to_owned()),
        ..state.app.clone()
    };
    let effects = vec![Effect::Vault(EffectVault::SaveAppSettings(app.clone()))];
    state.app = app;
    effects
}
