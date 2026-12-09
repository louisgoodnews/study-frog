//! Rehearsal messages: the setup, the choice of answer and the run itself.

use super::bridge::in_place;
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
        ) => in_place(state, |s| crate::setup::update(s, Msg::Rehearsal(m))),
        Msg::Rehearsal(MsgRehearsal::Choice(m)) => {
            in_place(state, |s| crate::run_update::choice::update(s, m))
        }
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
        ) => in_place(state, |s| crate::run_update::update(s, Msg::Rehearsal(m))),
        Msg::Rehearsal(MsgRehearsal::Speech(event)) => {
            in_place(state, |s| crate::speech_choice::ptt::update(s, event))
        }
        Msg::Rehearsal(MsgRehearsal::ReadAloud(event)) => in_place(state, |s| {
            crate::speech_choice::read_aloud::update(s, event)
        }),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
