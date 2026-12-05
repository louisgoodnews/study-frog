//! The setup wizard's model downloads (STORY-0212, STORY-0321): the MiniLM and speech plans the wizard shows before its
//! click, and the fetches those clicks start. The network library is linked here, not in the UI crate.

use std::path::Path;

use studyfrog_net::model_fetch::fetch_confirmed;
use studyfrog_net::model_plan::{Plan, minilm_plan};
use studyfrog_net::speech_plan::speech_offers;
use studyfrog_ui::host::{ModelHost, PlanView, SpeechView};

/// What this binary offers the setup wizard.
pub fn model_host() -> ModelHost {
    ModelHost {
        minilm_plan: minilm_view,
        fetch_minilm: fetch,
        speech_plans: speech_views,
        fetch_speech,
    }
}

/// The MiniLM plan in the form the wizard shows: title, source host, each file with its expected size, and its licence.
fn minilm_view() -> PlanView {
    view_of(
        minilm_plan(),
        "Model card (not yet recorded in ATTRIBUTIONS.md).",
    )
}

/// The speech downloads in the form the wizard shows, in the order of `speech_offers`.
fn speech_views() -> Vec<SpeechView> {
    speech_offers()
        .into_iter()
        .map(|offer| SpeechView {
            plan: view_of(offer.plan, offer.licence),
            folder: offer.folder.to_string(),
        })
        .collect()
}

/// A plan as the wizard shows it.
fn view_of(plan: Plan, licence: &str) -> PlanView {
    PlanView {
        title: plan.title,
        source_host: plan.source_host,
        files: plan
            .files
            .into_iter()
            .map(|f| (f.name, f.expected_bytes))
            .collect(),
        licence: licence.to_string(),
    }
}

/// Downloads MiniLM into `dir` when `confirmed` is true (the user's click). Each file is checked against its digest.
fn fetch(dir: &Path, confirmed: bool) -> Result<(), String> {
    fetch_confirmed(&minilm_plan(), dir, |_| confirmed, |_, _| {})
}

/// Downloads speech model `index` into its folder under `models_dir` when `confirmed` is true.
fn fetch_speech(index: usize, models_dir: &Path, confirmed: bool) -> Result<(), String> {
    let offer = speech_offers()
        .into_iter()
        .nth(index)
        .ok_or_else(|| "unknown speech model".to_string())?;
    fetch_confirmed(
        &offer.plan,
        &models_dir.join(offer.folder),
        |_| confirmed,
        |_, _| {},
    )
}
