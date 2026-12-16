//! Phase 2 serious-game and Initial Learning state + pure update (`EPIC-079`, `EPIC-080`).
//!
//! Complies with Invariant P1 (zero inherent `impl` blocks) and P6 (`<= 250` LOC).

use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::blitz_gate::BlitzEligibility;
use studyfrog_rehearsal::encode_gate::{EncodeGateSession, EncodeItem};
use studyfrog_rehearsal::quiz_grid::{QuizCell, QuizGridSession};
use studyfrog_rehearsal::sequence::{SequenceSession, SequenceStep};
use studyfrog_rehearsal::survival::{SurvivalItem, SurvivalSession};

use crate::effect::Effect;
use crate::setup::stack_source::{StackSource, stack_source};
use crate::state::{Notice, NoticeKind, State};

/// Applying phase-two messages of the games setup.
mod apply;
use apply::apply;

mod map;
use map::{map_encode, map_quiz, map_sequence, map_survival};

/// The stack the setup has chosen, or nothing when the inbox or no stack is chosen.
fn chosen_stack(state: &State) -> Option<String> {
    match stack_source(state) {
        StackSource::Stack(folder) => Some(folder),
        StackSource::Inbox | StackSource::Nothing => None,
    }
}

/// Shows `text` as the notice of the screen, with its kind.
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

/// Stores the phase-two session, or clears it when `session` is none.
pub(super) fn put_session(state: &mut State, session: Option<Phase2Session>) {
    state.rehearse.phase2 = session.map(Box::new);
}

/// Apply one `Phase2Msg` to `State`. The drill calls the reports module, so it is handled here; the rest
/// work on the state in place in `apply`.
pub fn update(state: &mut State, msg: Phase2Msg) -> Vec<Effect> {
    match msg {
        Phase2Msg::DrillMissed(uids) if !uids.is_empty() => {
            put_session(state, None);
            crate::reports::drill(state, uids)
        }
        msg => apply(state, msg),
    }
}

/// The helper for a message that changes the session and has no effects of its own.
fn map_done(change: impl FnOnce()) -> Vec<Effect> {
    change();
    Vec::new()
}
