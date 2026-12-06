//! Survival / 3-Heart Streak Run state machine (`EPIC-079`, `SG-FW-04`).
//!
//! Items are ordered by due/familiarity priority (`DueFirst` / `LeastFamiliar`) and escalate
//! across the run. Three misses end the run early and surface missed `Uid`s for targeted drill.

mod debrief;
mod run;
mod types;

pub use debrief::survival_debrief;
pub use run::{current_survival_item, new_survival_session, rate_survival, reveal_survival};
pub use types::{DEFAULT_HEARTS, SurvivalDebrief, SurvivalItem, SurvivalOutcome, SurvivalSession};
