//! The answer of `wizard status` and of `wizard step` (STORY-0212): whether the wizard is open, the step it is on and
//! each step's status (current, done, skipped or pending). Pure.

use serde_json::{Value, json};
use studyfrog_config::wizard::{self as flow, STEPS, Status, Step};

use crate::state::State;
use crate::view::wizard::installed::installed_of;
use crate::view::wizard::types::{flow_of, name_of};

/// The wizard's state: `open`, the current step and every step with its status.
pub fn status_json(state: &State) -> Result<Value, String> {
    let installed = installed_of(state);
    let current = flow_of(&state.wizard);
    let steps: Vec<Value> = STEPS
        .into_iter()
        .map(|step| {
            json!({
                "step": name_of(step),
                "title": title_word(step),
                "status": status_word(flow::status(step, &installed, &current)),
            })
        })
        .collect();
    studyfrog_logging::debug!("wizard status answered, open={}", state.wizard.open);
    Ok(json!({
        "open": state.wizard.open,
        "current": name_of(flow::current(&current)),
        "steps": steps,
        "speech": speech_value(state),
        "chosen_speech_model": studyfrog_speech::choice::model_name(crate::speech_choice::chosen_of(&state.app)),
        "minilm": { "downloading": state.wizard.downloading, "error": state.wizard.download_error },
        "ollama_pull": { "pulling": state.wizard.pulling, "error": state.wizard.pull_error },
    }))
}

/// The speech downloads the wizard lists, in the order `wizard speech download <index>` takes.
fn speech_value(state: &State) -> Vec<Value> {
    state
        .wizard
        .speech
        .iter()
        .enumerate()
        .map(|(index, item)| {
            json!({
                "index": index,
                "title": item.plan.title,
                "installed": item.installed,
                "downloading": item.downloading,
                "error": item.error,
            })
        })
        .collect()
}

/// Returns the wire name of a wizard step status: current, done, skipped or pending.
fn status_word(status: Status) -> &'static str {
    match status {
        Status::Current => "current",
        Status::Done => "done",
        Status::Skipped => "skipped",
        Status::Pending => "pending",
    }
}

/// The step's title in the control protocol: English, as the protocol has always written it.
fn title_word(step: Step) -> &'static str {
    match step {
        Step::Vault => "Vault",
        Step::LocalModel => "Local model",
        Step::RemoteProvider => "Remote provider",
        Step::Minilm => "MiniLM",
        Step::Summary => "Summary",
    }
}
