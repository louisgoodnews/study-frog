//! Rehearsal messages: the setup, the choice of answer and the run itself.

use crate::effect::Effect;
use crate::msg::{Msg, MsgRehearsal};
use crate::state::State;

/// Routes a rehearsal message to the setup, the choice or the run.
pub(super) fn rehearsal_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Rehearsal(
            m @ (MsgRehearsal::Setup(_)
            | MsgRehearsal::SetupStep(_)
            | MsgRehearsal::PreviewReady(_)),
        ) => crate::setup::update(state, Msg::Rehearsal(m)),
        Msg::Rehearsal(MsgRehearsal::Choice(m)) => crate::run_update::choice::update(state, m),
        Msg::Rehearsal(
            m @ (MsgRehearsal::StartRunClicked
            | MsgRehearsal::RunReady(_)
            | MsgRehearsal::RunAction(_)
            | MsgRehearsal::AnswerEdited(_)
            | MsgRehearsal::ItemLoaded(..)
            | MsgRehearsal::AnswerScored(..)
            | MsgRehearsal::ApplySuggestion { .. }
            | MsgRehearsal::Rerated(..)
            | MsgRehearsal::StepRecorded(_)
            | MsgRehearsal::LeaveRun),
        ) => crate::run_update::update(state, Msg::Rehearsal(m)),
        Msg::Rehearsal(MsgRehearsal::Speech(event)) => {
            crate::speech_choice::ptt::update(state, event)
        }
        Msg::Rehearsal(MsgRehearsal::ReadAloud(event)) => {
            crate::speech_choice::read_aloud::update(state, event)
        }
        Msg::Rehearsal(MsgRehearsal::SpeechNoticeAcknowledged) => {
            crate::speech_choice::notice::acknowledge(state)
        }
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
