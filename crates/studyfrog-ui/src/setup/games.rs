//! Phase 2 serious-game and Initial Learning state + pure update (`EPIC-079`, `EPIC-080`).
//!
//! Complies with Invariant P1 (zero inherent `impl` blocks) and P6 (`<= 250` LOC).

use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::blitz_gate::BlitzEligibility;
use studyfrog_rehearsal::encode_gate::{
    EncodeGateSession, EncodeItem, proceed_to_gate, reveal_scaffold, skip_encode_phase,
    submit_gate_result,
};
use studyfrog_rehearsal::quiz_grid::{
    QuizCell, QuizGridSession, answer_cell, pick_cell, reveal_cell,
};
use studyfrog_rehearsal::sequence::{
    SequenceSession, SequenceStep, submit_sequence, swap_sequence,
};
use studyfrog_rehearsal::survival::{
    SurvivalItem, SurvivalSession, rate_survival, reveal_survival,
};

use crate::effect::{Effect, EffectBrowse};
use crate::setup::stack_source::{StackSource, stack_source};
use crate::state::{Notice, NoticeKind, State};

fn chosen_stack(state: &State) -> Option<String> {
    match stack_source(state) {
        StackSource::Stack(folder) => Some(folder),
        StackSource::Inbox | StackSource::Nothing => None,
    }
}

pub(super) fn with_notice(state: State, text: impl Into<String>, kind: NoticeKind) -> State {
    State {
        notice: Some(Notice {
            kind,
            text: text.into(),
        }),
        ..state
    }
}

/// Which Phase 2 mode to launch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase2Kind {
    /// Initial Learning (`Encode` -> `RetrievalGate`) (`EPIC-080`).
    EncodeGate,
    /// 3-heart Survival streak run (`EPIC-079`).
    Survival,
    /// Step-ordering Sequence round (`EPIC-079`).
    Sequence,
    /// Tiered Category Quiz Grid (`EPIC-079`).
    QuizGrid,
}

/// Active Phase 2 session on the Rehearse screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Phase2Session {
    /// Initial Learning session.
    Encode(EncodeGateSession),
    /// Survival session.
    Survival(SurvivalSession),
    /// Sequence ordering session.
    Sequence(SequenceSession),
    /// Quiz Grid session.
    QuizGrid(QuizGridSession),
}

/// Loaded payload from the background worker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Phase2Loaded {
    /// Loaded `EncodeItem`s.
    Encode(Result<Vec<EncodeItem>, String>),
    /// Loaded `SurvivalItem`s.
    Survival(Result<Vec<SurvivalItem>, String>),
    /// Loaded `SequenceStep`s.
    Sequence(Result<Vec<SequenceStep>, String>),
    /// Loaded `QuizCell`s.
    QuizGrid(Result<Vec<QuizCell>, String>),
}

/// Messages for Phase 2 modes (`EPIC-079`, `EPIC-080`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Phase2Msg {
    /// Launch a Phase 2 mode for the chosen stack (or entire vault).
    Start(Phase2Kind),
    /// Worker finished loading items.
    Loaded(Phase2Loaded),
    /// Reveal scaffold answer in `EncodeGate`.
    EncodeReveal,
    /// Advance `EncodeGate` from `Scaffold` to `RetrievalGate`.
    EncodeProceed,
    /// Submit recall result at `RetrievalGate`.
    EncodeSubmit(bool),
    /// Learner agency override: skip Initial Learning (`SG-EMP-01`).
    EncodeSkip,
    /// Reveal answer in `Survival`.
    SurvivalReveal,
    /// Submit rating in `Survival`.
    SurvivalRate(bool),
    /// Swap two steps in `Sequence`.
    SequenceSwap(usize, usize),
    /// Submit `Sequence` order.
    SequenceSubmit,
    /// Pick a cell in `QuizGrid`.
    QuizPick(usize),
    /// Reveal answer for the active `QuizGrid` cell.
    QuizReveal,
    /// Submit answer for the active `QuizGrid` cell.
    QuizAnswer(bool),
    /// Launch a `PracticeOnly` targeted Flip drill for missed items.
    DrillMissed(Vec<Uid>),
    /// Check Guardrail G2 `Blitz` eligibility on current scope.
    CheckBlitz,
    /// Result of Guardrail G2 `Blitz` eligibility check.
    BlitzChecked(Result<BlitzEligibility, String>),
    /// Close the active Phase 2 mode and return to setup.
    Close,
}

pub(super) fn put_session(state: State, session: Option<Phase2Session>) -> State {
    let mut rehearse = state.rehearse.clone();
    rehearse.phase2 = session.map(Box::new);
    State { rehearse, ..state }
}

fn map_encode(state: State, f: impl FnOnce(&EncodeGateSession) -> EncodeGateSession) -> State {
    let next = match state.rehearse.phase2.as_deref() {
        Some(Phase2Session::Encode(s)) => Phase2Session::Encode(f(s)),
        _ => return state,
    };
    put_session(state, Some(next))
}

fn map_survival(state: State, f: impl FnOnce(&SurvivalSession) -> SurvivalSession) -> State {
    let next = match state.rehearse.phase2.as_deref() {
        Some(Phase2Session::Survival(s)) => Phase2Session::Survival(f(s)),
        _ => return state,
    };
    put_session(state, Some(next))
}

fn map_sequence(state: State, f: impl FnOnce(&SequenceSession) -> SequenceSession) -> State {
    let next = match state.rehearse.phase2.as_deref() {
        Some(Phase2Session::Sequence(s)) => Phase2Session::Sequence(f(s)),
        _ => return state,
    };
    put_session(state, Some(next))
}

fn map_quiz(state: State, f: impl FnOnce(&QuizGridSession) -> QuizGridSession) -> State {
    let next = match state.rehearse.phase2.as_deref() {
        Some(Phase2Session::QuizGrid(s)) => Phase2Session::QuizGrid(f(s)),
        _ => return state,
    };
    put_session(state, Some(next))
}

/// Apply one `Phase2Msg` to `State`.
pub fn update(state: State, msg: Phase2Msg) -> (State, Vec<Effect>) {
    match msg {
        Phase2Msg::Start(kind) => {
            let stack = chosen_stack(&state);
            (
                state,
                vec![Effect::Browse(EffectBrowse::LoadPhase2(kind, stack))],
            )
        }
        Phase2Msg::Loaded(payload) => super::games_load::loaded(state, payload),
        Phase2Msg::EncodeReveal => (map_encode(state, reveal_scaffold), Vec::new()),
        Phase2Msg::EncodeProceed => (map_encode(state, proceed_to_gate), Vec::new()),
        Phase2Msg::EncodeSubmit(ok) => {
            (map_encode(state, |s| submit_gate_result(s, ok)), Vec::new())
        }
        Phase2Msg::EncodeSkip => {
            let next = map_encode(state, skip_encode_phase);
            (put_session(next, None), Vec::new())
        }
        Phase2Msg::SurvivalReveal => (map_survival(state, reveal_survival), Vec::new()),
        Phase2Msg::SurvivalRate(ok) => (map_survival(state, |s| rate_survival(s, ok)), Vec::new()),
        Phase2Msg::SequenceSwap(a, b) => {
            (map_sequence(state, |s| swap_sequence(s, a, b)), Vec::new())
        }
        Phase2Msg::SequenceSubmit => (map_sequence(state, submit_sequence), Vec::new()),
        Phase2Msg::QuizPick(idx) => (map_quiz(state, |s| pick_cell(s, idx)), Vec::new()),
        Phase2Msg::QuizReveal => (map_quiz(state, reveal_cell), Vec::new()),
        Phase2Msg::QuizAnswer(ok) => (map_quiz(state, |s| answer_cell(s, ok)), Vec::new()),
        Phase2Msg::DrillMissed(uids) => {
            let clean = put_session(state, None);
            if uids.is_empty() {
                (clean, Vec::new())
            } else {
                crate::reports::drill(clean, uids)
            }
        }
        Phase2Msg::CheckBlitz => {
            let stack = chosen_stack(&state);
            (state, vec![Effect::Browse(EffectBrowse::CheckBlitz(stack))])
        }
        Phase2Msg::BlitzChecked(res) => match res {
            Ok(BlitzEligibility::Allowed {
                learned_count,
                excluded_new_count,
            }) => {
                let text = format!(
                    "Blitz ready: {learned_count} learned item(s) eligible ({excluded_new_count} unseen excluded by Guardrail G2)."
                );
                (with_notice(state, text, NoticeKind::Info), Vec::new())
            }
            Ok(BlitzEligibility::Refused { reason }) => {
                (with_notice(state, reason, NoticeKind::Info), Vec::new())
            }
            Err(e) => (with_notice(state, e, NoticeKind::Error), Vec::new()),
        },
        Phase2Msg::Close => (put_session(state, None), Vec::new()),
    }
}
