//! Familiarity: how well the user knows an item, from 0.0 to 1.0 (`docs/specs/familiarity.md`). Pure: the history
//! and the clock are arguments, nothing is stored.

use studyfrog_core::event::Difficulty;
use studyfrog_core::priority::Priority;
use studyfrog_core::review::{Rating, rating_value};
use studyfrog_core::time::UnixMs;

pub use crate::familiarity_types::{
    FamContext, FamEvent, FamParams, Familiarity, fam_params_default,
};

mod constants;
mod events;
mod factors;
mod item;
mod stack;

use constants::MS_PER_DAY;
use events::{at_of, sort_key};
use factors::{decay, exam_share, hinted, mark_factor, rated, speed};
pub use item::familiarity;
pub use stack::stack_familiarity;
