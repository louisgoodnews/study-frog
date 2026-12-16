//! The context a run step needs: which run it is, its schedule effect, its state and the timing.

use studyfrog_core::plan::ScheduleEffect;
use studyfrog_core::run::RunState;
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::session::Session;

use crate::rating_timing::RatingTiming;

/// What `record_step` needs to know about the run: its identity, what it does to the schedule and
/// its lifecycle state after the step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepContext {
    /// The run.
    pub run: Uid,
    /// Whether ratings change the schedule.
    pub effect: ScheduleEffect,
    /// Lifecycle state after the step.
    pub state: RunState,
    /// For a rating: how long the answer was on screen and how long it should take to read.
    pub timing: Option<RatingTiming>,
}

/// The context of a session after a step.
pub fn step_context(session: &Session) -> StepContext {
    StepContext {
        run: session.run.uid,
        effect: session.run.plan.effect,
        state: session.run.state,
        timing: None,
    }
}
