//! The assistant screen's update logic: connections, wiki proposals and exams. Pure.
//! The messages that only change the assistant's state are in `agent_ui/apply.rs` and `agent_ui/exam.rs`; they work
//! on the state in place. The messages that call other modules are here and take the state by value.
use studyfrog_agent::exam::exam_opening;
use studyfrog_agent::provider::{Message, Provider, Role, may_send};
use studyfrog_agent::wiki::parse_proposal;

pub use crate::agent_types::*;
use crate::effect::Effect;
use crate::state::{Notice, NoticeKind, State};

mod apply;
mod calls;
mod exam;

/// Replaces the assistant's part of the state with what `f` makes of it. Returns no effects.
pub(crate) fn with_in_place(
    state: &mut State,
    f: impl FnOnce(AgentState) -> AgentState,
) -> Vec<Effect> {
    state.agent = f(state.agent.clone());
    Vec::new()
}

/// Stops the assistant's work and shows `why` as its error. Returns no effects.
pub(crate) fn fail_in_place(state: &mut State, why: String) -> Vec<Effect> {
    state.agent = AgentState {
        busy: false,
        error: Some(why),
        ..state.agent.clone()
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

/// [`with_in_place`] for the callers that pass the state on by value.
pub(crate) fn with(state: State, f: impl FnOnce(AgentState) -> AgentState) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = with_in_place(&mut state, f);
    (state, fx)
}

/// [`fail_in_place`] for the callers that pass the state on by value.
pub(crate) fn fail(state: State, why: String) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = fail_in_place(&mut state, why);
    (state, fx)
}

/// [`notice_in_place`] for the callers that pass the state on by value.
pub(crate) fn notice(state: State, text: String) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = notice_in_place(&mut state, text);
    (state, fx)
}

pub(crate) fn need_provider(a: &AgentState) -> Result<Provider, String> {
    let p = selected_provider(a).ok_or("Choose a connection first (the Connections tab).")?;
    if a.folders.is_empty() {
        return Err("Tick the stacks the assistant may read.".to_owned());
    }
    if !may_send(&p) {
        return Err(format!(
            "Allow sending text to {} on the Connections tab first.",
            p.name
        ));
    }
    Ok(p)
}

/// Handle the assistant's messages: each one goes to the group that handles it.
pub fn update(state: State, msg: AgentMsg) -> (State, Vec<Effect>) {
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
        m => {
            let mut state = state;
            let fx = apply::apply(&mut state, m);
            (state, fx)
        }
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
