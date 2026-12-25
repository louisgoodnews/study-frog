//! The assistant screen's update logic: connections, wiki proposals and exams. Pure.
//! The messages that only change the assistant's state are in `agent_ui/apply.rs` and `agent_ui/exam.rs`; they work
//! on the state in place. The messages that call other modules are grouped in `agent_ui/calls.rs`, also in place.
use studyfrog_agent::exam::exam_opening;
use studyfrog_agent::provider::{Message, Provider, Role, may_send};
use studyfrog_agent::wiki::parse_proposal;

pub use crate::agent_types::*;
use crate::effect::Effect;
use crate::model::ui_language::{LangState, label, label_args};
use crate::state::{Notice, NoticeKind, State};

mod apply;
mod calls;
mod exam;

/// Replaces the assistant's part of the state with what `f` makes of it. Returns no effects.
pub(crate) fn with_in_place(
    state: &mut State,
    f: impl FnOnce(AgentState) -> AgentState,
) -> Vec<Effect> {
    *state.agent = f((*state.agent).clone());
    Vec::new()
}

/// Stops the assistant's work and shows `why` as its error. Returns no effects.
pub(crate) fn fail_in_place(state: &mut State, why: String) -> Vec<Effect> {
    *state.agent = AgentState {
        busy: false,
        error: Some(why),
        ..(*state.agent).clone()
    };
    Vec::new()
}

/// Shows `text` as an info notice. Returns no effects.
pub(crate) fn notice_in_place(state: &mut State, text: String) -> Vec<Effect> {
    state.notice = Some(Notice {
        kind: NoticeKind::Info,
        text,
    });
    Vec::new()
}

/// Returns the selected connection if the assistant may run, or the message that says what to set up first.
pub(crate) fn need_provider(lang: &LangState, a: &AgentState) -> Result<Provider, String> {
    let p =
        selected_provider(a).ok_or_else(|| label(lang, "ui-agent-need-connection").into_owned())?;
    if a.folders.is_empty() {
        return Err(label(lang, "ui-agent-need-stacks").into_owned());
    }
    if !may_send(&p) {
        return Err(label_args(
            lang,
            "ui-agent-need-allow",
            &[("name", &p.name)],
        ));
    }
    Ok(p)
}

/// Handle the assistant's messages: each one goes to the group that handles it.
pub fn update(state: &mut State, msg: AgentMsg) -> Vec<Effect> {
    match msg {
        AgentMsg::Loaded(_)
        | AgentMsg::Saved(Ok(_))
        | AgentMsg::AddConnection
        | AgentMsg::Test(_)
        | AgentMsg::Ollama(_)
        | AgentMsg::Mcp(_)
        | AgentMsg::ProposalApplied(Ok(_)) => calls::connections_group(state, msg),
        AgentMsg::WikiPrepared(_) | AgentMsg::SendWiki | AgentMsg::WikiReplied(_) => {
            calls::wiki_group(state, msg)
        }
        AgentMsg::StartExam | AgentMsg::ExamSend | AgentMsg::ExamReplied(_) => {
            calls::exam_group(state, msg)
        }
        AgentMsg::ExamPrepared(Ok(ref items)) if !items.is_empty() => calls::exam_group(state, msg),
        AgentMsg::ChatSend
        | AgentMsg::ChatReplied(_)
        | AgentMsg::ProgressRequest
        | AgentMsg::ProgressBuilt(_)
        | AgentMsg::ProgressReplied(_) => calls::chat_group(state, msg),
        m => apply::apply(state, m),
    }
}

/// The text of a proposal parsed from a model's reply (used by the worker).
pub fn read_proposal(
    reply: &str,
    uids: &[String],
    stacks: &[String],
) -> Result<Box<studyfrog_agent::wiki::Proposal>, String> {
    parse_proposal(reply, uids, stacks).map(Box::new)
}
