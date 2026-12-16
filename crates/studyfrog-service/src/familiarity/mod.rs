//! Familiarity in scheduling: after a rating, the next due date is put where the item's familiarity says
//! (`docs/research/familiarity-and-fsrs.md`). The stored memory state is never touched.

mod after;
mod exam;
mod retime;

pub(crate) use exam::pick_exam;
pub use retime::{retime_fsrs, retime_sm2};
