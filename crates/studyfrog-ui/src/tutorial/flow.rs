//! Moving through a tutorial: starting, showing, advancing and stopping it, and recording that the offer was answered.

use crate::effect::{Effect, EffectVault};
use crate::state::{Screen, State};

use super::progress::facts;
use super::{FIRST_STEPS, Tutorial, TutorialMsg};

/// Start the step `step` of the tutorial: record the counts it starts from, and open the screen it describes.
fn begin(state: &mut State, step: usize) -> Vec<Effect> {
    let Some(s) = FIRST_STEPS.get(step) else {
        return stop(state);
    };
    state.help.tutorial = Some(Tutorial {
        step,
        start: facts(state),
        done: false,
    });
    crate::nav::navigate_in_place(state, s.screen)
}

/// End the tutorial and drop its progress.
fn stop(state: &mut State) -> Vec<Effect> {
    state.help.tutorial = None;
    Vec::new()
}

/// Handle what the user did with the tutorial.
pub fn update(state: &mut State, msg: TutorialMsg) -> Vec<Effect> {
    apply(state, msg)
}

/// Applies what the user did with the tutorial to the state and returns its effects.
pub(crate) fn apply(state: &mut State, msg: TutorialMsg) -> Vec<Effect> {
    let step = state.help.tutorial.as_ref().map(|t| t.step);
    match (msg, step) {
        (TutorialMsg::Start, _) if state.vault.is_some() => begin(state, 0),
        (TutorialMsg::Show, Some(i)) => {
            let screen = FIRST_STEPS.get(i).map_or(Screen::Home, |s| s.screen);
            crate::nav::navigate_in_place(state, screen)
        }
        (TutorialMsg::Next, Some(i)) => begin(state, i + 1),
        (TutorialMsg::Stop, _) => stop(state),
        _ => Vec::new(),
    }
}

/// The user answered the offer (started or declined it): it is not offered again. The caller saves the
/// app settings that remember it.
pub(crate) fn answered_in_place(state: &mut State) -> Vec<Effect> {
    state.app.tutorial_offered = true;
    vec![Effect::Vault(EffectVault::SaveAppSettings(
        state.app.clone(),
    ))]
}
