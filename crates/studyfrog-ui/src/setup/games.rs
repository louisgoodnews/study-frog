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

pub(super) fn with_notice(state: &mut State, text: impl Into<String>, kind: NoticeKind) {
    state.notice = Some(Notice {
        kind,
        text: text.into(),
    });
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

pub(super) fn put_session(state: &mut State, session: Option<Phase2Session>) {
    state.rehearse.phase2 = session.map(Box::new);
}

fn map_encode(state: &mut State, f: impl FnOnce(&EncodeGateSession) -> EncodeGateSession) {
    let next = match state.rehearse.phase2.as_deref() {
        Some(Phase2Session::Encode(s)) => Phase2Session::Encode(f(s)),
        _ => return,
    };
    put_session(state, Some(next));
}

fn map_survival(state: &mut State, f: impl FnOnce(&SurvivalSession) -> SurvivalSession) {
    let next = match state.rehearse.phase2.as_deref() {
        Some(Phase2Session::Survival(s)) => Phase2Session::Survival(f(s)),
        _ => return,
    };
    put_session(state, Some(next));
}

fn map_sequence(state: &mut State, f: impl FnOnce(&SequenceSession) -> SequenceSession) {
    let next = match state.rehearse.phase2.as_deref() {
        Some(Phase2Session::Sequence(s)) => Phase2Session::Sequence(f(s)),
        _ => return,
    };
    put_session(state, Some(next));
}

fn map_quiz(state: &mut State, f: impl FnOnce(&QuizGridSession) -> QuizGridSession) {
    let next = match state.rehearse.phase2.as_deref() {
        Some(Phase2Session::QuizGrid(s)) => Phase2Session::QuizGrid(f(s)),
        _ => return,
    };
    put_session(state, Some(next));
}

/// Apply one `Phase2Msg` to `State`. The drill calls the reports module by value, so it is handled here; the rest
/// work on the state in place in `apply`.
pub fn update(state: State, msg: Phase2Msg) -> (State, Vec<Effect>) {
    match msg {
        Phase2Msg::DrillMissed(uids) if !uids.is_empty() => {
            let mut state = state;
            put_session(&mut state, None);
            crate::reports::drill(state, uids)
        }
        msg => {
            let mut state = state;
            let fx = apply(&mut state, msg);
            (state, fx)
        }
    }
}

/// Applies one Phase 2 message to the state in place and returns its effects.
fn apply(state: &mut State, msg: Phase2Msg) -> Vec<Effect> {
    match msg {
        Phase2Msg::Start(kind) => vec![Effect::Browse(EffectBrowse::LoadPhase2(
            kind,
            chosen_stack(state),
        ))],
        Phase2Msg::Loaded(payload) => {
            super::games_load::loaded(state, payload);
            Vec::new()
        }
        Phase2Msg::EncodeReveal => map_done(|| map_encode(state, reveal_scaffold)),
        Phase2Msg::EncodeProceed => map_done(|| map_encode(state, proceed_to_gate)),
        Phase2Msg::EncodeSubmit(ok) => {
            map_encode(state, |s| submit_gate_result(s, ok));
            Vec::new()
        }
        Phase2Msg::EncodeSkip => {
            map_encode(state, skip_encode_phase);
            put_session(state, None);
            Vec::new()
        }
        Phase2Msg::SurvivalReveal => map_done(|| map_survival(state, reveal_survival)),
        Phase2Msg::SurvivalRate(ok) => {
            map_survival(state, |s| rate_survival(s, ok));
            Vec::new()
        }
        Phase2Msg::SequenceSwap(a, b) => {
            map_sequence(state, |s| swap_sequence(s, a, b));
            Vec::new()
        }
        Phase2Msg::SequenceSubmit => map_done(|| map_sequence(state, submit_sequence)),
        Phase2Msg::QuizPick(idx) => map_done(|| map_quiz(state, |s| pick_cell(s, idx))),
        Phase2Msg::QuizReveal => map_done(|| map_quiz(state, reveal_cell)),
        Phase2Msg::QuizAnswer(ok) => map_done(|| map_quiz(state, |s| answer_cell(s, ok))),
        Phase2Msg::DrillMissed(_) => {
            put_session(state, None);
            Vec::new()
        }
        Phase2Msg::CheckBlitz => vec![Effect::Browse(EffectBrowse::CheckBlitz(chosen_stack(
            state,
        )))],
        Phase2Msg::BlitzChecked(res) => {
            match res {
                Ok(BlitzEligibility::Allowed {
                    learned_count,
                    excluded_new_count,
                }) => with_notice(
                    state,
                    format!(
                        "Blitz ready: {learned_count} learned item(s) eligible ({excluded_new_count} unseen excluded by Guardrail G2)."
                    ),
                    NoticeKind::Info,
                ),
                Ok(BlitzEligibility::Refused { reason }) => {
                    with_notice(state, reason, NoticeKind::Info)
                }
                Err(e) => with_notice(state, e, NoticeKind::Error),
            }
            Vec::new()
        }
        Phase2Msg::Close => {
            put_session(state, None);
            Vec::new()
        }
    }
}

/// The helper for a message that changes the session and has no effects of its own.
fn map_done(change: impl FnOnce()) -> Vec<Effect> {
    change();
    Vec::new()
}
