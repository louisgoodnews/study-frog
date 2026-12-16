//! The Roadmap tab of a stack: a row for each stack inside it and each item, with a bar from its first date to its next one.
//! The layout is pure and cheap; only the rows in view are drawn. Zoom sets how many pixels a day takes.

mod layout;
mod rows;
mod zoom;

pub use layout::{RoadRow, axis, bar, visible};
pub use rows::rows;
pub use zoom::{ZOOMS, Zoom, px_per_day, tick_days};
