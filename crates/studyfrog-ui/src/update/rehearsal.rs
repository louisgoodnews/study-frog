//! Messages of rehearsal: the setup, the choice of answer and the run itself.

use crate::effect::Effect;
use crate::msg::{Msg, MsgRehearsal};
use crate::state::State;

/// Applies one rehearsal message, sending it to the setup, the choice or the run.
pub(super) fn rehearsal(state: State, msg: MsgRehearsal) -> (State, Vec<Effect>) {
    match msg {
        m @ (MsgRehearsal::Setup(_)
        | MsgRehearsal::SetupStep(_)
        | MsgRehearsal::PreviewReady(_)) => crate::setup::update(state, Msg::Rehearsal(m)),
        MsgRehearsal::Choice(m) => crate::run_update::choice::update(state, m),
        m @ (MsgRehearsal::StartRunClicked
        | MsgRehearsal::RunReady(_)
        | MsgRehearsal::RunAction(_)
        | MsgRehearsal::AnswerEdited(_)
        | MsgRehearsal::ItemLoaded(..)
        | MsgRehearsal::AnswerScored(..)
        | MsgRehearsal::ApplySuggestion { .. }
        | MsgRehearsal::Rerated(..)
        | MsgRehearsal::StepRecorded(_)
        | MsgRehearsal::LeaveRun) => crate::run_update::update(state, Msg::Rehearsal(m)),
    }
}
