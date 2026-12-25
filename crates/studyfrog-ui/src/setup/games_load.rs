//! Worker payload handling for Phase 2 serious-game and Initial Learning sessions.

use studyfrog_rehearsal::encode_gate::new_encode_gate;
use studyfrog_rehearsal::quiz_grid::new_quiz_grid;
use studyfrog_rehearsal::sequence::new_sequence_session;
use studyfrog_rehearsal::survival::new_survival_session;

use crate::model::ui_language::label;
use crate::setup::games::{Phase2Loaded, Phase2Session, put_session, with_notice};
use crate::state::{NoticeKind, State};

/// Handle loaded items from the background worker, in place.
pub(super) fn loaded(state: &mut State, payload: Phase2Loaded) {
    match payload {
        Phase2Loaded::Encode(Ok(items)) if items.is_empty() => {
            let msg = label(&state.lang, "games-phase2-no-initial").into_owned();
            with_notice(state, msg, NoticeKind::Info);
        }
        Phase2Loaded::Encode(Ok(items)) => {
            put_session(state, Some(Phase2Session::Encode(new_encode_gate(items))))
        }
        Phase2Loaded::Survival(Ok(items)) if items.is_empty() => {
            let msg = label(&state.lang, "games-phase2-need-survival").into_owned();
            with_notice(state, msg, NoticeKind::Info);
        }
        Phase2Loaded::Survival(Ok(items)) => put_session(
            state,
            Some(Phase2Session::Survival(new_survival_session(items))),
        ),
        Phase2Loaded::Sequence(Ok(steps)) if steps.len() < 2 => {
            let msg = label(&state.lang, "games-phase2-need-sequence").into_owned();
            with_notice(state, msg, NoticeKind::Info);
        }
        Phase2Loaded::Sequence(Ok(steps)) => put_session(
            state,
            Some(Phase2Session::Sequence(new_sequence_session(steps))),
        ),
        Phase2Loaded::QuizGrid(Ok(cells)) if cells.is_empty() => {
            let msg = label(&state.lang, "games-phase2-need-quiz").into_owned();
            with_notice(state, msg, NoticeKind::Info);
        }
        Phase2Loaded::QuizGrid(Ok(cells)) => {
            put_session(state, Some(Phase2Session::QuizGrid(new_quiz_grid(cells))))
        }
        Phase2Loaded::Encode(Err(e))
        | Phase2Loaded::Survival(Err(e))
        | Phase2Loaded::Sequence(Err(e))
        | Phase2Loaded::QuizGrid(Err(e)) => with_notice(state, e, NoticeKind::Error),
    }
}
