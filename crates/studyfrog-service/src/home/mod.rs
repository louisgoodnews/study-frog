//! The home screen: what is ready today, how the streak stands, what is planned, and what happened
//! recently. Read from the index and the stored schedule only.

mod helpers;
mod summary;
mod types;

pub use summary::home_summary;
pub use types::{HomeSummary, StackDue, TodaySession, UPCOMING_DAYS, Upcoming};
