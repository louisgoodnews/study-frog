//! Assistant messages for the exam and the chat text. They work on the state in place.
use super::*;
use crate::effect::EffectAssistant;

/// Applies one exam or chat message to the state in place and returns its effects.
pub(super) fn apply(state: &mut State, msg: AgentMsg) -> Vec<Effect> {
    match msg {
        AgentMsg::ExamCount(t) => with_in_place(state, |a| AgentState { exam_count: t, ..a }),
        AgentMsg::ExamPrepared(Err(e)) => fail_in_place(state, e),
        // The non-empty lists go to the chat in `update`, so only an empty list reaches this arm.
        AgentMsg::ExamPrepared(_) => {
            let msg = crate::model::ui_language::label(&state.lang, "ui-agent-exam-empty-stacks")
                .into_owned();
            fail_in_place(state, msg)
        }
        AgentMsg::ExamInput(t) => with_in_place(state, |a| AgentState {
            exam: ExamState { input: t, ..a.exam },
            ..a
        }),
        AgentMsg::RecordExam => record_exam(state),
        AgentMsg::ExamRecorded(Err(e)) => fail_in_place(state, e),
        AgentMsg::ExamRecorded(Ok(n)) => with_in_place(state, |a| AgentState {
            exam: ExamState {
                recorded: Some(n),
                ..a.exam
            },
            ..a
        }),
        AgentMsg::ChatInput(text) => with_in_place(state, |a| AgentState {
            chat_input: text,
            ..a
        }),
        AgentMsg::ChatClear => with_in_place(state, |a| AgentState {
            chat_messages: Vec::new(),
            ..a
        }),
        _ => unreachable!("apply sends only the exam and chat messages here"),
    }
}

/// Asks to record the exam results, once, when there are results and they are not recorded yet.
fn record_exam(state: &mut State) -> Vec<Effect> {
    match state.agent.exam.results.clone() {
        Some(r) if state.agent.exam.recorded.is_none() => {
            vec![Effect::Assistant(EffectAssistant::RecordExam(r))]
        }
        _ => Vec::new(),
    }
}
