//! Requests to a model: the wiki context for a proposal, one chat turn, and the tool call it asks for.
use studyfrog_agent::provider::{Message, Provider};
use studyfrog_service::agent::{Ask, ask};
use studyfrog_service::agent_pdf::wiki_context_with_pdf;

use super::{agent, dir};
use crate::agent_types::{AgentMsg, ChatPurpose};
use crate::exec::Worker;
use crate::msg::Msg;

/// What a wiki request over these stacks would send.
pub fn prepare_wiki(w: &Worker, folders: &[String], pdf: Option<&(String, usize, usize)>) -> Msg {
    let result = match &w.session {
        Some(s) => wiki_context_with_pdf(s, folders, pdf.map(|(p, a, b)| (p.as_str(), *a, *b)))
            .map(Box::new)
            .map_err(|e| e.to_string()),
        None => Err("no vault is open".to_owned()),
    };
    agent(AgentMsg::WikiPrepared(result))
}

/// One question to a model; the answer is read according to its purpose.
pub fn chat(
    w: &Worker,
    (provider, system, messages): (Provider, String, Vec<Message>),
    purpose: ChatPurpose,
    now_ns: i64,
) -> Msg {
    let reply = match (w.transport, dir(w)) {
        (Some(transport), Some(config_dir)) => {
            let log = w.state_dir.clone();
            let ctx = Ask {
                config_dir: &config_dir,
                log_dir: log.as_deref(),
                now_ms: now_ns / 1_000_000,
            };
            ask(transport, &provider, ctx, &system, &messages)
        }
        (None, _) => Err("This build cannot reach the network.".to_owned()),
        (_, None) => Err("there is no config folder".to_owned()),
    };
    if let Some(asked) = tool_request(&reply, (&provider, &system, &messages), &purpose) {
        return asked;
    }
    match purpose {
        ChatPurpose::Chat => agent(AgentMsg::ChatReplied(reply)),
        ChatPurpose::Exam => agent(AgentMsg::ExamReplied(reply)),
        ChatPurpose::Case => Msg::Case(crate::setup::case::CaseMsg::ModelReplied(reply)),
        ChatPurpose::Progress => agent(AgentMsg::ProgressReplied(reply)),
        ChatPurpose::Prompt => Msg::Prompts(crate::prompts_ui::PromptsMsg::Run(
            crate::prompt_run::PromptRunMsg::Replied(reply),
        )),
        ChatPurpose::Wiki(uids, stacks) => {
            agent(AgentMsg::WikiReplied(reply.and_then(|t| {
                crate::agent_ui::read_proposal(&t, &uids, &stacks)
            })))
        }
    }
}

/// When tools were offered and the reply asks for one: the request, with the conversation to go on.
fn tool_request(
    reply: &Result<String, String>,
    (provider, system, messages): (&Provider, &str, &[Message]),
    purpose: &ChatPurpose,
) -> Option<Msg> {
    let text = reply
        .as_ref()
        .ok()
        .filter(|_| system.contains("\"tool_call\""))?;
    let call = studyfrog_agent::mcp_client_chat::parse_tool_call(text)?;
    let mut messages = messages.to_vec();
    messages.push(Message {
        role: studyfrog_agent::provider::Role::Assistant,
        content: text.clone(),
    });
    let cont = crate::agent_mcp_types::ChatCont {
        provider: provider.clone(),
        system: system.to_owned(),
        messages,
        purpose: purpose.clone(),
    };
    let pending = crate::agent_mcp_types::PendingCall { call, cont };
    Some(agent(AgentMsg::Mcp(
        crate::agent_mcp_types::McpMsg::ToolRequested(Box::new(pending)),
    )))
}
