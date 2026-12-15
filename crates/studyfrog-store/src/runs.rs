//! Persistence of rehearsal runs and their append-only event log.

mod codec;
mod events;
mod insert;
mod state;

pub(crate) use codec::corrupt;
pub(crate) use codec::uid_of;
pub use events::append_events;
pub use events::append_events_numbered;
pub use insert::insert_run;
pub use state::abort_unfinished_runs;
pub use state::set_run_state;

pub use crate::run_load::{load_events, load_run};
