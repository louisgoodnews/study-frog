//! Assistant messages that only change the state: the tabs, the connections, the wiki pages and the proposal review.
//! They work on the state in place. The exam and chat messages are in `exam.rs`.
use super::*;
use crate::agent_mcp_types::AgentEffect;
use crate::effect::EffectAssistant;

/// Applies one assistant message to the state in place and returns its effects.
pub(super) fn apply(state: &mut State, msg: AgentMsg) -> Vec<Effect> {
    match msg {
        AgentMsg::Saved(Err(e)) => fail_in_place(state, e),
        AgentMsg::Tab(tab) => with_in_place(state, |a| AgentState { tab, ..a }),
        AgentMsg::Select(n) => with_in_place(state, |a| AgentState {
            selected: Some(n),
            pending: None,
            ..a
        }),
        AgentMsg::Folder(f, on) => with_in_place(state, |a| {
            let mut folders: Vec<String> = a.folders.iter().filter(|x| **x != f).cloned().collect();
            if on {
                folders.push(f);
            }
            AgentState { folders, ..a }
        }),
        AgentMsg::Form(e) => with_in_place(state, |a| crate::agent_conn::form_edit(a, e)),
        AgentMsg::RemoveConnection(n) => vec![Effect::Agent(AgentEffect::RemoveConnection(n))],
        AgentMsg::Allow(n, on) => vec![Effect::Agent(AgentEffect::AllowConnection(n, on))],
        AgentMsg::Instruction(t) => with_in_place(state, |a| AgentState {
            instruction: t,
            ..a
        }),
        AgentMsg::UsePdfPages(path, first, last) => with_in_place(state, |a| AgentState {
            pdf_pages: Some((path, first, last)),
            tab: AgentTab::Wiki,
            ..a
        }),
        AgentMsg::UseHelpPages(on) => with_in_place(state, |a| AgentState {
            help_pages: on,
            tab: AgentTab::Wiki,
            ..a
        }),
        AgentMsg::ClearPdfPages => with_in_place(state, |a| AgentState {
            pdf_pages: None,
            ..a
        }),
        AgentMsg::PrepareWiki => prepare_wiki(state),
        AgentMsg::Accept(i, on) => with_in_place(state, |a| {
            let reviewing = a.reviewing.clone().map(|mut r| {
                if let Some(slot) = r.accepted.get_mut(i) {
                    *slot = on;
                }
                r
            });
            AgentState { reviewing, ..a }
        }),
        AgentMsg::ApplyProposal => apply_proposal(state),
        AgentMsg::ProposalApplied(Err(e)) => fail_in_place(state, e),
        AgentMsg::Discard => with_in_place(state, |a| AgentState {
            pending: None,
            reviewing: None,
            error: None,
            ..a
        }),
        m @ (AgentMsg::ExamCount(_)
        | AgentMsg::ExamPrepared(_)
        | AgentMsg::ExamInput(_)
        | AgentMsg::RecordExam
        | AgentMsg::ExamRecorded(_)
        | AgentMsg::ChatInput(_)
        | AgentMsg::ChatClear) => super::exam::apply(state, m),
        _ => unreachable!("update sends the messages that call other modules here"),
    }
}

/// Starts a wiki proposal when the connection and the stacks allow it.
fn prepare_wiki(state: &mut State) -> Vec<Effect> {
    match need_provider(&state.lang, &state.agent) {
        Err(e) => fail_in_place(state, e),
        Ok(_) => {
            let folders = state.agent.folders.clone();
            let pdf = state.agent.pdf_pages.clone();
            with_in_place(state, |a| AgentState {
                busy: true,
                error: None,
                ..a
            });
            vec![Effect::Assistant(EffectAssistant::PrepareWiki {
                folders,
                pdf,
            })]
        }
    }
}

/// Applies the accepted changes of a proposal, if any are accepted.
fn apply_proposal(state: &mut State) -> Vec<Effect> {
    let changes = state
        .agent
        .reviewing
        .as_ref()
        .map(accepted_changes)
        .filter(|c| !c.is_empty());
    match changes {
        Some(changes) => {
            with_in_place(state, |a| AgentState { busy: true, ..a });
            vec![Effect::Assistant(EffectAssistant::ApplyChanges(changes))]
        }
        None => {
            let msg = crate::model::ui_language::label(&state.lang, "ui-agent-wiki-accept-one")
                .into_owned();
            fail_in_place(state, msg)
        }
    }
}
