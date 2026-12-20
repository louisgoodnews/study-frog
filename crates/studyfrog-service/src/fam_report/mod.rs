//! The familiarity report: the spread of values, the least familiar items per stack and per subject, and the value of one
//! item over time. Each row says which inputs drove its value.

mod explain;
mod grouping;
mod report;
mod scored;
mod types;

pub(crate) use explain::{drivers, percent};
pub(crate) use grouping::group;
pub(crate) use report::item_percents;
pub use report::familiarity_report;
pub(crate) use scored::{Scored, in_scored, score_all};
pub use types::{FamGroup, FamReport, FamRow};
