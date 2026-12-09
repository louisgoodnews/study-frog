//! The "Explain my progress" analysis of the assistant (STORY-0254). The numbers come from the open vault; the
//! prompt is sent to the connected model when one may be asked, and is always available to copy.
use studyfrog_agent::provider::{Message, Role, may_send};
use studyfrog_md::blocks::{Block, parse_blocks};
use studyfrog_service::progress_prompt::INSTRUCTIONS;

use crate::agent_types::{AgentState, ChatPurpose, selected_provider};
use crate::agent_ui::{fail_in_place, with_in_place};
use crate::effect::{Effect, EffectAssistant};
use crate::state::State;

/// The progress analysis: the copyable prompt, the model's report and what went wrong or was left out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProgressUi {
    /// The grounded prompt, once it is built.
    pub prompt: Option<String>,
    /// The model's report as Markdown.
    pub report: Option<String>,
    /// The report, parsed once when it arrives.
    pub blocks: Vec<Block>,
    /// The prompt is built or the model is answering.
    pub busy: bool,
    /// What went wrong.
    pub error: Option<String>,
    /// Why there is no report here yet (no model, or sending not allowed); the prompt can still be copied.
    pub notice: Option<String>,
}

/// Replace the progress state, keeping the rest of the screen.
fn set(state: &mut State, f: impl FnOnce(ProgressUi) -> ProgressUi) -> Vec<Effect> {
    with_in_place(state, |a| AgentState {
        progress: f(a.progress.clone()),
        ..a
    })
}

/// Ask for the analysis: build the prompt from the vault.
pub fn request(state: &mut State) -> Vec<Effect> {
    if state.agent.progress.busy {
        return Vec::new();
    }
    set(state, |_| ProgressUi {
        busy: true,
        ..ProgressUi::default()
    });
    vec![Effect::Assistant(EffectAssistant::BuildProgress)]
}

/// The reason no model can write the report, if one cannot.
fn no_model_reason(a: &AgentState) -> Option<String> {
    match selected_provider(a) {
        None => Some(
            "No model is connected, so the report is not written here. Copy the prompt into any AI chat, or connect a model on the Connections tab.".to_owned(),
        ),
        Some(p) if !may_send(&p) => Some(format!(
            "Sending text to {} is not allowed yet. Allow it on the Connections tab, or copy the prompt into any AI chat.",
            p.name
        )),
        Some(_) => None,
    }
}

/// The prompt is built: ask the model, or keep it for copying when no model may answer.
pub fn built(state: &mut State, result: Result<String, String>) -> Vec<Effect> {
    let prompt = match result {
        Ok(text) => text,
        Err(e) => {
            return set(state, |p| ProgressUi {
                busy: false,
                error: Some(e),
                ..p
            });
        }
    };
    if let Some(reason) = no_model_reason(&state.agent) {
        return set(state, |_| ProgressUi {
            prompt: Some(prompt),
            notice: Some(reason),
            ..ProgressUi::default()
        });
    }
    let Some(provider) = selected_provider(&state.agent) else {
        return fail_in_place(state, "No model selected.".to_owned());
    };
    let messages = vec![Message {
        role: Role::User,
        content: prompt.clone(),
    }];
    let mut effects = set(state, |_| ProgressUi {
        prompt: Some(prompt),
        busy: true,
        ..ProgressUi::default()
    });
    effects.push(Effect::Assistant(EffectAssistant::AgentChat {
        provider,
        system: format!("{INSTRUCTIONS}\n\nFollow those rules exactly."),
        messages,
        purpose: ChatPurpose::Progress,
    }));
    effects
}

/// The model answered with the report, or failed.
pub fn replied(state: &mut State, result: Result<String, String>) -> Vec<Effect> {
    set(state, |p| match result {
        Ok(text) => ProgressUi {
            blocks: parse_blocks(&text),
            report: Some(text),
            busy: false,
            error: None,
            ..p
        },
        Err(e) => ProgressUi {
            busy: false,
            error: Some(e),
            ..p
        },
    })
}
