//! Guided tutorials as a pure state machine: each step opens the screen it describes and is done when
//! the user has done what it asks, which is read from the state (a count grew since the step began).

use crate::state::Screen;
use studyfrog_core::uid::Uid;

mod flow;
mod progress;
/// The tutorial's first steps.
mod steps;

pub use flow::update;
pub(crate) use flow::{answered_in_place, apply};
pub use progress::{current, facts, met, offered, sync};
pub use steps::FIRST_STEPS;

/// What a step waits for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    /// One more stack.
    Stack,
    /// One more item.
    Item,
    /// A rating in a rehearsal.
    Rating,
    /// One more planned session.
    Session,
}

/// One step of a tutorial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// What to do, short.
    pub title: &'static str,
    /// How to do it.
    pub text: &'static str,
    /// The screen the step opens.
    pub screen: Screen,
    /// What makes it done.
    pub goal: Goal,
}

/// The counts the steps compare.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Facts {
    /// Stacks in the vault.
    pub stacks: usize,
    /// Items in the vault.
    pub items: usize,
    /// The run showing, and the ratings given in it.
    pub ratings: (Option<Uid>, usize),
    /// Planned sessions (`None` until the calendar has been read).
    pub sessions: Option<usize>,
}

/// A tutorial under way.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Tutorial {
    /// The step showing (0-based).
    pub step: usize,
    /// The counts when the step began.
    pub start: Facts,
    /// The user has done what the step asks.
    pub done: bool,
}

/// What the user did with the tutorial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TutorialMsg {
    /// Start the first-run tutorial (again).
    Start,
    /// Go to the screen of the step showing.
    Show,
    /// Go on to the next step.
    Next,
    /// End the tutorial.
    Stop,
}
