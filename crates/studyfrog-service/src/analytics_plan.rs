//! The simulated forecast of the vault and the exam pacer of every stack with an exam or due date ahead
//! (STORY-0105), from the stored scheduler states, the review history and the run log.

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

use crate::analytics_deck::{
    card_of, folders, latest_per_item, miss_probability, new_card, new_per_day, paces, rating_mix,
};
use crate::session::{VaultSession, current_settings};

/// Days the simulated forecast covers (the screen shows 30, 90 or all 365).
pub const SIM_DAYS: usize = 365;
/// Futures simulated for the band.
pub const SIM_TRAJECTORIES: u32 = 16;

/// The exam pacer of one stack.
#[derive(Debug, Clone, PartialEq)]
pub struct StackPace {
    /// The stack.
    pub uid: Uid,
    /// Its folder.
    pub folder: String,
    /// Its title.
    pub title: String,
    /// The exam or due day (days since 1970-01-01).
    pub exam_day: i64,
    /// The plan.
    pub pace: ExamPace,
}

/// The forecast and the pacers.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Plan {
    /// Expected reviews and minutes per day for [`SIM_DAYS`] days from today.
    pub forecast: Vec<DayLoad>,
    /// The chance of a missed day the forecast assumed.
    pub miss_probability: f32,
    /// New cards a day the forecast assumed.
    pub new_per_day: f32,
    /// The rating mix of the learner.
    pub mix: Option<RatingMix>,
    /// One per stack with an exam or due date ahead.
    pub pacers: Vec<StackPace>,
    /// Workload against desired retention, for the vault and each stack.
    pub cmrr: crate::analytics_cmrr::Cmrr,
}

/// What the deck is built from.
pub struct DeckInput<'a> {
    /// Cards and questions of the index.
    pub facts: &'a [ItemFact],
    /// Paces and the pace index of each folder.
    pub paces: &'a (Vec<Pace>, HashMap<String, u16>),
    /// Items whose last rating was Again.
    pub relearning: &'a HashSet<Uid>,
    /// Stacks by folder, for their scheduler.
    pub stacks: &'a [StackRow],
    /// The vault's scheduler.
    pub scheduler: Scheduler,
    /// Local UTC offset now.
    pub offset: i32,
}

/// The pace of a folder from the deck's pace table, or 0 when the folder has none.
fn pace_index(d: &DeckInput, folder: &str) -> u16 {
    d.paces.1.get(folder).copied().unwrap_or(0)
}

/// True when the folder's own stacks in the deck are scheduled with SM-2.
fn sm2_in(d: &DeckInput, folder: &str) -> bool {
    let own = d
        .stacks
        .iter()
        .find(|s| s.folder == folder)
        .and_then(|s| s.scheduler);
    own.unwrap_or(d.scheduler) == Scheduler::Sm2
}

/// The cards of `facts` that pass `keep`: stored states from `rows`, the rest new.
pub fn deck(d: &DeckInput, rows: &[StateRow], keep: impl Fn(&ItemFact) -> bool) -> Vec<SimCard> {
    let by_item = latest_per_item(rows);
    d.facts
        .iter()
        .filter(|f| keep(f))
        .map(|f| {
            let folder = f.stack_path.clone().unwrap_or_default();
            let pace = pace_index(d, &folder);
            match by_item.get(&f.uid) {
                Some(r) => card_of(r, d.offset, d.relearning.contains(&f.uid), pace),
                None => new_card(sm2_in(d, &folder), pace),
            }
        })
        .collect()
}

/// True when a folder is the given stack or lies inside it.
fn in_stack(folder: &str, stack: &str) -> bool {
    folder == stack || folder.starts_with(&format!("{stack}/"))
}

mod exams;
pub use exams::*;
