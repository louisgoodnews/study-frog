//! The run state machine: `Idle -> Running <-> Paused -> Finished | Aborted`.
//! `step` validates first and mutates second, so a refused input leaves the session unchanged.

mod control;
mod convert;
mod countdown;
mod hint;
mod rate;
mod record;
mod transition;

use studyfrog_core::run::RunState;

use crate::exam::{exam_refusal, takes_answers};
use crate::input::{Action, Input, StepError, StepOutput};
use crate::session::{ItemPhase, Session, answered_typed, current_item};

use countdown::{time_up, timed_out};
use transition::apply;

/// Apply one input.
pub fn step(session: &mut Session, input: Input) -> Result<StepOutput, StepError> {
    if input.t_ms < session.last_t_ms {
        return Err(StepError::TimeWentBackwards);
    }
    if let Some(refused) = exam_refusal(session, &input.action) {
        return Err(refused);
    }
    validate(session, &input.action)?;
    session.last_t_ms = input.t_ms;
    if timed_out(session, input.t_ms) {
        return Ok(time_up(session, input.t_ms));
    }
    Ok(apply(session, input))
}

/// Check that `action` is allowed in the session's current run state and item phase.
fn validate(s: &Session, action: &Action) -> Result<(), StepError> {
    match (s.run.state, action) {
        (RunState::Finished | RunState::Aborted, _) => Err(StepError::Ended),
        (RunState::Idle, Action::Start | Action::Abort) => Ok(()),
        (RunState::Idle, _) => Err(StepError::NotStarted),
        (_, Action::Start) => Err(StepError::AlreadyStarted),
        (RunState::Paused, Action::Resume | Action::Abort | Action::Tick) => Ok(()),
        (RunState::Paused, _) => Err(StepError::Paused),
        (_, Action::Resume) => Err(StepError::NotPaused),
        (_, Action::Pause | Action::Abort | Action::Tick) => Ok(()),
        (_, Action::Flip | Action::Skip) => {
            require_phase(s, ItemPhase::Shown, StepError::NotAwaitingReveal)
        }
        (_, Action::SubmitAnswer(_)) => require_answer_mode(s),
        (_, Action::Rate(_)) => require_phase(s, ItemPhase::Revealed, StepError::NotRevealed),
        (_, Action::Mark(_)) if s.phase == ItemPhase::NoItem => Err(StepError::NoItemShown),
        (_, Action::Mark(_)) => Ok(()),
        (_, Action::Convert(_)) => require_phase(s, ItemPhase::Shown, StepError::NotAwaitingReveal),
        (_, Action::OpenHint) => require_phase(s, ItemPhase::Shown, StepError::HintAfterReveal),
    }
}

/// Fail with `err` unless the session is in the item phase `want`.
fn require_phase(s: &Session, want: ItemPhase, err: StepError) -> Result<(), StepError> {
    if s.phase == want { Ok(()) } else { Err(err) }
}

/// Accept an answer only in a typed mode, and only while the item awaits its reveal.
fn require_answer_mode(s: &Session) -> Result<(), StepError> {
    let typed = current_item(s).map_or(takes_answers(s.run.mode), |i| answered_typed(s, i));
    if !typed {
        return Err(StepError::WrongMode);
    }
    require_phase(s, ItemPhase::Shown, StepError::NotAwaitingReveal)
}
