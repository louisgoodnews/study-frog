//! The optional speech downloads on the MiniLM step (STORY-0321). A click starts one download, one at a time; its answer
//! refreshes the probe, and a failure keeps the error so the next click retries. Pure: the download is an effect.

use crate::effect::Effect;
use crate::state::State;
use crate::view::wizard::types::{SpeechItem, WizardEffect};

/// The speech download messages: the user's click on one, and the answer of that download.
#[derive(Debug, Clone, PartialEq)]
pub enum SpeechMsg {
    /// The user clicked the download of speech model `index` (its place in the host's list).
    Confirm(usize),
    /// Speech model `index` finished: Ok, or why it did not.
    Fetched(usize, Result<(), String>),
}

/// Advance the speech downloads by one message.
pub fn update(state: State, msg: SpeechMsg) -> (State, Vec<Effect>) {
    match msg {
        SpeechMsg::Confirm(index) => confirm(state, index),
        SpeechMsg::Fetched(index, result) => fetched(state, index, result),
    }
}

/// Keeps the download state of each item that is still listed, and takes the files the probe found.
pub fn merge(old: &[SpeechItem], found: Vec<SpeechItem>) -> Vec<SpeechItem> {
    found
        .into_iter()
        .enumerate()
        .map(|(i, mut item)| {
            if let Some(prev) = old.get(i) {
                item.downloading = prev.downloading;
                item.error = prev.error.clone();
            }
            item
        })
        .collect()
}

/// Starts the download of an item that is not installed, when the wizard is open and no download is running.
fn confirm(mut state: State, index: usize) -> (State, Vec<Effect>) {
    let idle = state.wizard.open
        && !state.wizard.downloading
        && !state.wizard.speech.iter().any(|s| s.downloading);
    let startable = state.wizard.speech.get(index).is_some_and(|s| !s.installed);
    if !idle || !startable {
        return (state, Vec::new());
    }
    let item = &mut state.wizard.speech[index];
    item.downloading = true;
    item.error = None;
    studyfrog_logging::info!("speech model {index} download confirmed by the user");
    (
        state,
        vec![Effect::Wizard(WizardEffect::FetchSpeech(index))],
    )
}

/// Records the answer. A success probes the files again; a failure keeps its reason for the retry.
fn fetched(mut state: State, index: usize, result: Result<(), String>) -> (State, Vec<Effect>) {
    let Some(item) = state.wizard.speech.get_mut(index) else {
        return (state, Vec::new());
    };
    item.downloading = false;
    let effects = settle(item, index, result);
    (state, effects)
}

/// Writes the answer into the item: a success clears the error and asks for a fresh probe, a failure keeps its reason.
fn settle(item: &mut SpeechItem, index: usize, result: Result<(), String>) -> Vec<Effect> {
    match result {
        Ok(()) => {
            studyfrog_logging::info!("speech model {index} downloaded and its files checked");
            item.error = None;
            vec![Effect::Wizard(WizardEffect::Probe)]
        }
        Err(e) => {
            studyfrog_logging::warn!("speech model {index} download failed: {e}");
            item.error = Some(e);
            Vec::new()
        }
    }
}
