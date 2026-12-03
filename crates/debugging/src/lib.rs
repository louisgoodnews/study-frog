//! A debugging toolkit for finding and explaining faults.
//!
//! It writes crash reports for panics, checks invariants in debug builds, times named operations,
//! exposes snapshots of component state, and runs health checks. Nothing here changes program
//! behaviour while it is switched off. Scope timers, soft checks, value dumps and counters come
//! from StudyFrog's former `studyfrog-debug` crate. The choice of approach is recorded in
//! `docs/decisions/DEC-0023-adopt-the-template-standard-crates.md`.

#![forbid(unsafe_code)]

mod counts;
mod crash;
mod dump;
mod health;
mod hook;
mod invariant;
mod registry;
mod scope_timer;
mod soft_check;
mod timing;

pub use counts::{count, counts};
pub use crash::{CrashReport, file_name, list, render, write};
pub use dump::{MAX_CHARS, dump, truncate_chars};
pub use health::{Check, CheckOutcome, all_passed, run_checks};
pub use hook::{HookSettings, install, report_of};
pub use registry::{Provider, Registry, Snapshot, register, snapshot_all};
pub use scope_timer::{Timer, checkpoint, elapsed_us, log_elapsed, timed};
pub use soft_check::check;
pub use timing::{format_timing, time_it};
