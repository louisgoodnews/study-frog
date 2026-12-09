//! Assistant messages that call other modules. Each takes the state by value. They are split into small groups because
//! a debug build reserves stack space for every call's result in one function: one function for all of them overflows.
use super::*;

/// Connections, their test and the Ollama and MCP panels, and the proposal's result when it is applied.
/// The test, Ollama and MCP steps call their modules by value and stay here; the connection steps are
/// applied in place by [`connections_apply`].
pub(super) fn connections_group(state: State, msg: AgentMsg) -> (State, Vec<Effect>) {
    match msg {
        AgentMsg::Test(m) => crate::agent_conn_test::update(state, m),
        AgentMsg::Ollama(m) => crate::agent_types::ollama::update(state, m),
        AgentMsg::Mcp(m) => crate::mcp_ui::update(state, m),
        AgentMsg::ProposalApplied(Ok(done)) => crate::mcp_ui::applied(state, *done),
        other => {
            let mut state = state;
            let fx = connections_apply(&mut state, other);
            (state, fx)
        }
    }
}

/// Applies the connection steps to the state and returns their effects.
fn connections_apply(state: &mut State, msg: AgentMsg) -> Vec<Effect> {
    match msg {
        AgentMsg::Loaded(c) => {
            crate::agent_conn::loaded(state, c);
            Vec::new()
        }
        AgentMsg::Saved(Ok(c)) => {
            crate::agent_conn::loaded(state, c);
            state.agent = AgentState {
                form: AgentState::default().form,
                error: None,
                ..state.agent.clone()
            };
            Vec::new()
        }
        AgentMsg::AddConnection => crate::agent_conn::add_connection(state),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}

/// The wiki proposal: the reply to its preparation and the request that sends it.
pub(super) fn wiki_group(state: State, msg: AgentMsg) -> (State, Vec<Effect>) {
    match msg {
        AgentMsg::WikiPrepared(r) => {
            let mut state = state;
            with_in_place(&mut state, |a| AgentState { busy: false, ..a });
            crate::agent_run::prepared(state, r)
        }
        AgentMsg::SendWiki => send_wiki(state),
        AgentMsg::WikiReplied(r) => crate::agent_run::wiki_replied(state, r),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}

/// The exam: starting it, its questions, the answers and their reply.
pub(super) fn exam_group(state: State, msg: AgentMsg) -> (State, Vec<Effect>) {
    match msg {
        AgentMsg::StartExam => crate::agent_run::start_exam(state),
        AgentMsg::ExamPrepared(Ok(items)) => {
            let mut state = state;
            with_in_place(&mut state, |a| AgentState {
                exam: ExamState {
                    items,
                    ..ExamState::default()
                },
                ..a
            });
            exam_chat(
                state,
                vec![Message {
                    role: Role::User,
                    content: exam_opening(),
                }],
            )
        }
        AgentMsg::ExamSend => {
            let text = state.agent.exam.input.trim().to_owned();
            if text.is_empty() || state.agent.busy {
                return (state, Vec::new());
            }
            let mut messages = state.agent.exam.chat.clone();
            messages.push(Message {
                role: Role::User,
                content: text,
            });
            let mut state = state;
            with_in_place(&mut state, |a| AgentState {
                exam: ExamState {
                    input: String::new(),
                    ..a.exam
                },
                ..a
            });
            exam_chat(state, messages)
        }
        AgentMsg::ExamReplied(r) => crate::agent_run::exam_replied(state, r),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}

/// The chat with the assistant, and the progress report.
pub(super) fn chat_group(state: State, msg: AgentMsg) -> (State, Vec<Effect>) {
    match msg {
        AgentMsg::ChatSend => chat_send(state),
        AgentMsg::ChatReplied(r) => crate::agent_chat::chat_replied(state, r),
        AgentMsg::ProgressRequest => crate::agent_types::progress::request(state),
        AgentMsg::ProgressBuilt(r) => crate::agent_types::progress::built(state, r),
        AgentMsg::ProgressReplied(r) => crate::agent_types::progress::replied(state, r),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}

/// The wiki request, applied in place and handed back by value to its group.
fn send_wiki(state: State) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = crate::agent_run::send_wiki(&mut state);
    (state, fx)
}

/// An exam turn, applied in place and handed back by value to its group.
fn exam_chat(state: State, messages: Vec<Message>) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = crate::agent_run::chat(&mut state, messages);
    (state, fx)
}

/// The chat message, applied in place and handed back by value to its group.
fn chat_send(state: State) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = crate::agent_chat::send_chat_message(&mut state);
    (state, fx)
}
