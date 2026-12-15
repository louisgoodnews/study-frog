//! The exam deadline pacer: how many new cards a day and how many reviews a stack needs so that nine in ten of
//! its cards are remembered on the exam day, with the last days kept for consolidation (STORY-0105). Pure.

use studyfrog_core::memory::MemState;
use studyfrog_core::review::Rating;
use studyfrog_srs::fsrs::{next_state, retrievability};
use studyfrog_srs::params::Params;

use crate::sim_engine::{
    Pace, RatingMix, SimCard, SimSetup, day_total, pace_default, recall_on, rollout, stability_of,
    trajectory_seed,
};

mod constants;
mod futures;
mod input;
mod pace;
mod types;

pub use constants::{PACER_TRAJECTORIES, READY_SHARE};
use futures::one_future;
pub use input::pacer_input;
pub use pace::exam_pace;
pub use types::{ExamPace, PacerInput};
