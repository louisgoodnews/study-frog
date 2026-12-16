//! The steps of a prompt run that send and receive: preparing the message, sending it and recording the reply.

use studyfrog_agent::provider::{Message, Role, may_send};
use studyfrog_service::prompts::{PROMPTS, prompt_with, run_message};

use super::types::Attachment;
use crate::agent_types::{ChatPurpose, selected_provider};
use crate::effect::{Effect, EffectAssistant};
use crate::state::State;

/// The system prompt that every prompt run sends with its messages.
const SYSTEM: &str = "You are a careful assistant that follows the user's instructions exactly.";

/// Record a failure for the user and clear the busy flag.
pub(super) fn failed(state: &mut State, why: impl Into<String>) {
    state.prompt_run.busy = false;
    state.prompt_run.error = Some(why.into());
}

/// Build the message that would be sent for the chosen prompt and the attached file, and wait for Send.
pub(super) fn prepared(state: &mut State, file: Attachment) -> Vec<Effect> {
    let Some(source) = PROMPTS
        .iter()
        .find(|p| Some(p.id) == state.prompt_run.prompt)
    else {
        failed(state, "Choose a prompt first.");
        return Vec::new();
    };
    let picks = crate::prompts_ui::pick_refs(&state.prompts_view.picks);
    let content = run_message(&prompt_with(source, &picks), &file.0, &file.1);
    let run = &mut state.prompt_run;
    run.outgoing = Some(vec![Message {
        role: Role::User,
        content,
    }]);
    (run.convo, run.reply, run.file, run.busy, run.error) =
        (Vec::new(), None, Some(file), false, None);
    Vec::new()
}

/// Send the prepared conversation to the chosen connection, if it may receive text.
pub(super) fn send(state: &mut State) -> Vec<Effect> {
    let Some(messages) = state.prompt_run.outgoing.clone() else {
        return Vec::new();
    };
    let Some(provider) = selected_provider(&state.agent) else {
        failed(state, "Choose a connection first (the Connections tab).");
        return Vec::new();
    };
    if !may_send(&provider) {
        let why = format!(
            "Allow sending text to {} on the Connections tab first.",
            provider.name
        );
        failed(state, why);
        return Vec::new();
    }
    let run = &mut state.prompt_run;
    (run.convo, run.outgoing, run.busy, run.error) = (messages.clone(), None, true, None);
    vec![Effect::Assistant(EffectAssistant::AgentChat {
        provider,
        system: SYSTEM.to_owned(),
        messages,
        purpose: ChatPurpose::Prompt,
    })]
}

/// Record the assistant's answer in the conversation, or the failure.
pub(super) fn replied(state: &mut State, result: Result<String, String>) -> Vec<Effect> {
    match result {
        Err(e) => failed(state, e),
        Ok(text) => {
            let run = &mut state.prompt_run;
            run.convo.push(Message {
                role: Role::Assistant,
                content: text.clone(),
            });
            (run.reply, run.busy, run.error) = (Some(text), false, None);
        }
    }
    Vec::new()
}
