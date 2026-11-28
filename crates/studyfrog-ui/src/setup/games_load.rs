//! Worker payload handling for Phase 2 serious-game and Initial Learning sessions.

use studyfrog_rehearsal::encode_gate::new_encode_gate;
use studyfrog_rehearsal::quiz_grid::new_quiz_grid;
use studyfrog_rehearsal::sequence::new_sequence_session;
use studyfrog_rehearsal::survival::new_survival_session;

use crate::effect::Effect;
use crate::setup::games::{Phase2Loaded, Phase2Session, put_session, with_notice};
use crate::state::{NoticeKind, State};

/// Handle loaded items from the background worker.
pub(super) fn loaded(state: State, payload: Phase2Loaded) -> (State, Vec<Effect>) {
    match payload {
        Phase2Loaded::Encode(Ok(items)) if items.is_empty() => (
            with_notice(
                state,
                "No cards, questions, or notes available for Initial Learning in this scope.",
                NoticeKind::Info,
            ),
            Vec::new(),
        ),
        Phase2Loaded::Encode(Ok(items)) => (
            put_session(state, Some(Phase2Session::Encode(new_encode_gate(items)))),
            Vec::new(),
        ),
        Phase2Loaded::Survival(Ok(items)) if items.is_empty() => (
            with_notice(
                state,
                "Need at least 1 card or question in scope for Survival.",
                NoticeKind::Info,
            ),
            Vec::new(),
        ),
        Phase2Loaded::Survival(Ok(items)) => (
            put_session(
                state,
                Some(Phase2Session::Survival(new_survival_session(items))),
            ),
            Vec::new(),
        ),
        Phase2Loaded::Sequence(Ok(steps)) if steps.len() < 2 => (
            with_notice(
                state,
                "Need at least 2 distinct items in scope for Sequence.",
                NoticeKind::Info,
            ),
            Vec::new(),
        ),
        Phase2Loaded::Sequence(Ok(steps)) => (
            put_session(
                state,
                Some(Phase2Session::Sequence(new_sequence_session(steps))),
            ),
            Vec::new(),
        ),
        Phase2Loaded::QuizGrid(Ok(cells)) if cells.is_empty() => (
            with_notice(
                state,
                "Need at least 1 card or question in scope for Quiz Grid.",
                NoticeKind::Info,
            ),
            Vec::new(),
        ),
        Phase2Loaded::QuizGrid(Ok(cells)) => (
            put_session(state, Some(Phase2Session::QuizGrid(new_quiz_grid(cells)))),
            Vec::new(),
        ),
        Phase2Loaded::Encode(Err(e))
        | Phase2Loaded::Survival(Err(e))
        | Phase2Loaded::Sequence(Err(e))
        | Phase2Loaded::QuizGrid(Err(e)) => (with_notice(state, e, NoticeKind::Error), Vec::new()),
    }
}
