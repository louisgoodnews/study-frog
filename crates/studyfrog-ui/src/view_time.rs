//! How long the item page is open and active, turned into recorded views. Pure: the clock is `state.now`.
//!
//! A visit starts when an item opens on the item page and ends when another item, another screen or no
//! item is shown. Time counts only while the user is active: once nothing has been touched for
//! [`IDLE_SECS`], the clock stops until the next input. Visits shorter than [`MIN_VIEW_MS`] are dropped.

mod clock;
mod limits;
mod types;
mod visit;

pub use clock::{activity, tick};
pub use limits::{IDLE_SECS, MAX_STEP_SECS, MIN_VIEW_MS};
pub use types::{ViewRecord, ViewTracker};
pub use visit::sync;
