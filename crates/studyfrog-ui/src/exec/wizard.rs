//! The setup wizard's effects (STORY-0212, STORY-0321): the probe of the MiniLM and speech files and plans, and the
//! downloads, which are sent only after the user's click. The network library belongs to the application; the host
//! passes the fetch in.

use std::path::Path;

use studyfrog_slm::models::{MODEL_FILES, MODEL_NAME, missing_files};

use studyfrog_service::ollama::pull::{pull_outcome, pull_request};

use crate::exec::Worker;
use crate::msg::Msg;
use crate::view::wizard::speech::SpeechMsg;
use crate::view::wizard::types::{Probe, SpeechItem, WizardEffect, WizardMsg};

/// Perform one wizard effect; the answer is a wizard message.
pub fn run(w: &Worker, effect: WizardEffect) -> Vec<Msg> {
    let msg = match effect {
        WizardEffect::Probe => probe(w),
        WizardEffect::FetchMinilm => fetch(w),
        WizardEffect::PullModel(name) => pull(w, &name),
        WizardEffect::FetchSpeech(index) => fetch_speech(w, index),
    };
    vec![Msg::Wizard(msg)]
}

/// Checks which models are installed and reads the speech models present, returning the result to the setup wizard; it also verifies that the MiniLM plan lists the files the loader reads.
fn probe(w: &Worker) -> WizardMsg {
    let minilm_dir = w.models_dir.as_ref().map(|dir| dir.join(MODEL_NAME));
    let minilm_installed = minilm_dir
        .as_deref()
        .is_some_and(|dir| missing_files(dir).is_empty());
    let plan = w.model_host.map(|host| (host.minilm_plan)());
    studyfrog_debugging::check(
        "ui.wizard",
        plan.as_ref()
            .is_none_or(|p| p.files.len() == MODEL_FILES.len()),
        "the MiniLM plan lists other files than the loader reads",
    );
    studyfrog_logging::debug!("probe: MiniLM installed={}", minilm_installed);
    WizardMsg::Probed(Probe {
        minilm_installed,
        plan,
        speech: speech_items(w),
        speech_present: w
            .models_dir
            .as_deref()
            .map(crate::speech_choice::present_models)
            .unwrap_or_default(),
    })
}

/// The speech downloads with whether each one's files are already in the models folder (STORY-0321).
fn speech_items(w: &Worker) -> Vec<SpeechItem> {
    let (Some(host), Some(dir)) = (w.model_host, w.models_dir.as_ref()) else {
        return Vec::new();
    };
    (host.speech_plans)()
        .into_iter()
        .map(|view| SpeechItem {
            installed: installed_in(&dir.join(&view.folder), &view.plan.files),
            plan: view.plan,
            ..SpeechItem::default()
        })
        .collect()
}

/// Every listed file is in `dir` at its expected size. The digests are checked when a file is written, not on every
/// probe, so a probe stays cheap.
fn installed_in(dir: &Path, files: &[(String, u64)]) -> bool {
    files.iter().all(|(name, bytes)| {
        std::fs::metadata(dir.join(name)).is_ok_and(|m| m.is_file() && m.len() == *bytes)
    })
}

/// Downloads the MiniLM model into the models folder and returns the outcome, or the reason it cannot.
fn fetch(w: &Worker) -> WizardMsg {
    let _timer = studyfrog_debugging::timed("ui.wizard", "minilm download");
    let result = match (w.model_host, w.models_dir.as_ref()) {
        (Some(host), Some(dir)) => (host.fetch_minilm)(&dir.join(MODEL_NAME), true),
        (None, _) => Err("this build cannot download models".to_owned()),
        (Some(_), None) => Err("no folder for models is known".to_owned()),
    };
    studyfrog_logging::info!("MiniLM download ended, ok={}", result.is_ok());
    WizardMsg::Fetched(result)
}

/// Downloads speech model `index` after its click; the answer names the index so the right row is updated.
fn fetch_speech(w: &Worker, index: usize) -> WizardMsg {
    let _timer = studyfrog_debugging::timed("ui.wizard", "speech download");
    let result = match (w.model_host, w.models_dir.as_ref()) {
        (Some(host), Some(dir)) => (host.fetch_speech)(index, dir, true),
        (None, _) => Err("this build cannot download models".to_owned()),
        (Some(_), None) => Err("no folder for models is known".to_owned()),
    };
    WizardMsg::Speech(SpeechMsg::Fetched(index, result))
}

/// Ask the local Ollama service to pull `name` (one request; the answer comes when it has finished).
fn pull(w: &Worker, name: &str) -> WizardMsg {
    let _timer = studyfrog_debugging::timed("ui.wizard", "model download");
    let result = match w.transport {
        Some(transport) => transport(&pull_request(name)).and_then(|answer| pull_outcome(&answer)),
        None => Err("This build cannot reach the network.".to_owned()),
    };
    studyfrog_logging::info!("model download ended, ok={}", result.is_ok());
    WizardMsg::Pulled(result)
}
