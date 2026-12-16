//! The report explorer: how the user did on the whole vault, on one stack or on one item, over a
//! period, with the stacks and items one level down.

mod by_subject;
mod crumbs;
mod items;
mod rows;
mod run;

pub use crate::explore_types::{Explorer, Period, ReviewLine, Row, RowKind, Scope};
pub use run::{CHART_DAYS, MAX_HISTORY, explore};
