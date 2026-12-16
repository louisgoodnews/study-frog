//! Performing the assistant's effects: connections, questions to a model, proposals and exams.
use crate::effect::{Effect, EffectAssistant};

use std::path::PathBuf;

use crate::agent_types::AgentMsg;
use crate::exec::Worker;
use crate::msg::Msg;

mod connections;
mod requests;
mod vault;

pub use connections::{allow, load, remove, save};
pub use requests::{chat, prepare_wiki};
pub use vault::{apply, prepare_exam, progress, record};

/// Wrap an assistant message as a message for the app.
fn agent(m: AgentMsg) -> Msg {
    Msg::Agent(m)
}

/// The config folder of the profile in use, if one is known.
fn dir(w: &Worker) -> Option<PathBuf> {
    w.config_dir.clone()
}

/// Perform one of the assistant's effects.
pub fn run(w: &mut Worker, effect: Effect, now_ns: i64) -> Msg {
    match effect {
        Effect::Assistant(EffectAssistant::LoadAgent) => load(w),
        Effect::Assistant(EffectAssistant::SaveConnection { provider, key }) => {
            save(w, provider, key)
        }
        Effect::Assistant(EffectAssistant::PrepareWiki { folders, pdf }) => {
            prepare_wiki(w, &folders, pdf.as_ref())
        }
        Effect::Assistant(EffectAssistant::AgentChat {
            provider,
            system,
            messages,
            purpose,
        }) => chat(w, (provider, system, messages), purpose, now_ns),
        Effect::Assistant(EffectAssistant::ApplyChanges(changes)) => apply(w, &changes, now_ns),
        Effect::Assistant(EffectAssistant::PrepareExam { folders, count }) => {
            prepare_exam(w, &folders, count)
        }
        Effect::Assistant(EffectAssistant::RecordExam(results)) => record(w, &results, now_ns),
        Effect::Assistant(EffectAssistant::BuildProgress) => progress(w, now_ns),
        other => agent(AgentMsg::Saved(Err(format!(
            "not an assistant effect: {other:?}"
        )))),
    }
}
