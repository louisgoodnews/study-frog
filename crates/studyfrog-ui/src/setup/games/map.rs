//! Replaces the open phase-two session with the same kind of session after a change. Pure: a change
//! to any other kind of session does nothing.

use studyfrog_rehearsal::encode_gate::EncodeGateSession;
use studyfrog_rehearsal::quiz_grid::QuizGridSession;
use studyfrog_rehearsal::sequence::SequenceSession;
use studyfrog_rehearsal::survival::SurvivalSession;

use super::{Phase2Session, put_session};
use crate::state::State;

/// Changes the open Initial Learning session with `f`; does nothing for another kind.
pub(super) fn map_encode(
    state: &mut State,
    f: impl FnOnce(&EncodeGateSession) -> EncodeGateSession,
) {
    let next = match state.rehearse.phase2.as_deref() {
        Some(Phase2Session::Encode(s)) => Phase2Session::Encode(f(s)),
        _ => return,
    };
    put_session(state, Some(next));
}

/// Changes the open Survival session with `f`; does nothing for another kind.
pub(super) fn map_survival(state: &mut State, f: impl FnOnce(&SurvivalSession) -> SurvivalSession) {
    let next = match state.rehearse.phase2.as_deref() {
        Some(Phase2Session::Survival(s)) => Phase2Session::Survival(f(s)),
        _ => return,
    };
    put_session(state, Some(next));
}

/// Changes the open Sequence session with `f`; does nothing for another kind.
pub(super) fn map_sequence(state: &mut State, f: impl FnOnce(&SequenceSession) -> SequenceSession) {
    let next = match state.rehearse.phase2.as_deref() {
        Some(Phase2Session::Sequence(s)) => Phase2Session::Sequence(f(s)),
        _ => return,
    };
    put_session(state, Some(next));
}

/// Changes the open Quiz Grid session with `f`; does nothing for another kind.
pub(super) fn map_quiz(state: &mut State, f: impl FnOnce(&QuizGridSession) -> QuizGridSession) {
    let next = match state.rehearse.phase2.as_deref() {
        Some(Phase2Session::QuizGrid(s)) => Phase2Session::QuizGrid(f(s)),
        _ => return,
    };
    put_session(state, Some(next));
}
