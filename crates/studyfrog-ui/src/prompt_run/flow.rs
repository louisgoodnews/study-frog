//! The steps of a prompt run that send and receive: preparing the message, sending it and recording the reply.

use studyfrog_agent::provider::{Message, Role, may_send};
use studyfrog_service::prompts::{PROMPTS, prompt_with, run_message};

use super::types::{Attachment, MAX_TURNS, PromptRun, turns};
use crate::agent_types::{ChatPurpose, selected_provider};
use crate::effect::{Effect, EffectAssistant};
use crate::model::ui_language::{label, label_args};
use crate::state::State;

/// The request that asks the assistant to stop asking and write the file.
pub(super) const WRITE_NOW: &str =
    "Write the file now with what you have, as the CSV block in one code block.";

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
        let msg = label(&state.lang, "ui-agent-prompt-need-prompt").into_owned();
        failed(state, msg);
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
    run.draft.clear();
    Vec::new()
}

/// Send the prepared conversation to the chosen connection, if it may receive text.
pub(super) fn send(state: &mut State) -> Vec<Effect> {
    let Some(messages) = state.prompt_run.outgoing.clone() else {
        return Vec::new();
    };
    let Some(provider) = selected_provider(&state.agent) else {
        let msg = label(&state.lang, "ui-agent-need-connection").into_owned();
        failed(state, msg);
        return Vec::new();
    };
    if !may_send(&provider) {
        let why = label_args(
            &state.lang,
            "ui-agent-need-allow",
            &[("name", &provider.name)],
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
            run.draft.clear();
        }
    }
    Vec::new()
}

/// Show the learner's answer to the assistant's questions, to be sent after Send.
pub(super) fn answer(state: &mut State) -> Vec<Effect> {
    let text = state.prompt_run.draft.trim().to_owned();
    if text.is_empty() {
        let msg = label(&state.lang, "ui-agent-prompt-need-answer").into_owned();
        failed(state, msg);
        return Vec::new();
    }
    follow_up(state, text)
}

/// Show a request to write the file now with what the assistant has, to be sent after Send.
pub(super) fn write_now(state: &mut State) -> Vec<Effect> {
    follow_up(state, WRITE_NOW.to_owned())
}

/// Append a message to the conversation as it would be sent, if the turn limit allows it.
fn follow_up(state: &mut State, text: String) -> Vec<Effect> {
    if state.prompt_run.convo.is_empty() {
        let msg = label(&state.lang, "ui-agent-prompt-need-run").into_owned();
        failed(state, msg);
        return Vec::new();
    }
    if turns(&state.prompt_run) >= MAX_TURNS {
        let msg = label(&state.lang, "ui-agent-prompt-turn-limit").into_owned();
        failed(state, msg);
        return Vec::new();
    }
    let run: &mut PromptRun = &mut state.prompt_run;
    let mut messages = run.convo.clone();
    messages.push(Message {
        role: Role::User,
        content: text,
    });
    (run.outgoing, run.error) = (Some(messages), None);
    Vec::new()
}
