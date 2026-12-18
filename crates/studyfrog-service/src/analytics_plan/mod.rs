//! The simulated forecast of the vault and the exam pacer of every stack with an exam or due date ahead
//! (STORY-0105), from the stored scheduler states, the review history and the run log.

use crate::analytics_deck::{
    card_of, folders, latest_per_item, miss_probability, new_card, new_per_day, paces, rating_mix,
};
use crate::session::{VaultSession, current_settings};
use std::collections::{HashMap, HashSet};
use studyfrog_calendar::session::EventKind;
use studyfrog_core::civil::date_to_days;
use studyfrog_core::review::Rating;
use studyfrog_core::scheduler::Scheduler;
use studyfrog_core::uid::Uid;
use studyfrog_report::exam_pacer::{ExamPace, exam_pace, pacer_input};
use studyfrog_report::forecast_sim::{DayLoad, simulate_forecast};
use studyfrog_report::sim_engine::{Pace, RatingMix, SimCard, SimSetup};
use studyfrog_srs::params::Params;
use studyfrog_store::analytics_rows::{ItemFact, StateRow, load_state_rows};
use studyfrog_store::error::StoreError;
use studyfrog_store::overview::{StackRow, load_overview};
use studyfrog_store::sessions::load_sessions;

mod pacers;
mod sim_days;

pub use pacers::*;
pub use sim_days::*;
