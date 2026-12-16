//! Recording a run: persist events and, when the plan asks for it, update the schedule.

mod context;
mod lifecycle;
mod per_stack;
mod rating;
mod record;

pub use crate::rating_timing::RatingTiming;

pub use self::context::{StepContext, step_context};
pub use self::lifecycle::{begin_run, is_over, recover_runs, start_run};
pub(crate) use self::rating::{rate_item, rate_item_in};
pub use self::record::record_step;
