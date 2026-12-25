//! Simple chat conversation with the connected model.
use crate::effect::EffectAssistant;

use studyfrog_agent::provider::{Message, Role};

use crate::agent_types::{AgentState, ChatPurpose, selected_provider};
use crate::agent_ui::{fail_in_place, with_in_place};
use crate::effect::Effect;
use crate::model::ui_language::{label, label_args};
use crate::state::State;

/// The system message that frames every conversation with the study assistant.
const SYSTEM_PROMPT: &str = "You are StudyFrog's study assistant. Help the user learn, explore concepts, write summaries and flashcards, and clarify difficult topics. Respond clearly and concisely.";

/// Send the current chat input as a new user message.
pub fn send_chat_message(state: &mut State) -> Vec<Effect> {
    let input = state.agent.chat_input.trim().to_owned();
    if input.is_empty() || state.agent.chat_busy {
        return Vec::new();
    }
    let Some(provider) = selected_provider(&state.agent) else {
        let msg = label(&state.lang, "ui-agent-chat-choose-model").into_owned();
        return fail_in_place(state, msg);
    };
    let mut messages = state.agent.chat_messages.clone();
    messages.push(Message {
        role: Role::User,
        content: input,
    });
    let system = crate::mcp_tool_calls::with_tools(state, SYSTEM_PROMPT.to_owned());
    with_in_place(state, |a| AgentState {
        chat_busy: true,
        chat_input: String::new(),
        chat_messages: messages.clone(),
        ..a
    });
    vec![Effect::Assistant(EffectAssistant::AgentChat {
        provider,
        system,
        messages,
        purpose: ChatPurpose::Chat,
    })]
}

/// The model replied to a chat message.
pub fn chat_replied(state: &mut State, result: Result<String, String>) -> Vec<Effect> {
    match result {
        Ok(reply) => {
            let mut messages = state.agent.chat_messages.clone();
            messages.push(Message {
                role: Role::Assistant,
                content: reply,
            });
            with_in_place(state, |a| AgentState {
                chat_busy: false,
                chat_messages: messages,
                error: None,
                ..a
            })
        }
        Err(e) => {
            let mut messages = state.agent.chat_messages.clone();
            messages.push(Message {
                role: Role::Assistant,
                content: label_args(&state.lang, "ui-agent-chat-error-reply", &[("error", &e)]),
            });
            with_in_place(state, |a| AgentState {
                chat_busy: false,
                chat_messages: messages,
                error: Some(e),
                ..a
            })
        }
    }
}
