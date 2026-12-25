//! The `ui-calendar` entries of the key registry (EPIC-087). Generated from `locales/en`.

#[path = "ui_calendar_board.rs"]
mod board;
#[path = "ui_calendar_homework.rs"]
mod homework;
#[path = "ui_calendar_homework_2.rs"]
mod homework_2;
#[path = "ui_calendar_homework_3.rs"]
mod homework_3;
#[path = "ui_calendar_reviews.rs"]
mod reviews;
#[path = "ui_calendar_timetable.rs"]
mod timetable;
#[path = "ui_calendar_views.rs"]
mod views;

use crate::registry::KeyEntry;

/// The total number of entries in the `ui-calendar` area.
const TOTAL: usize = board::ENTRIES.len()
    + views::ENTRIES.len()
    + reviews::ENTRIES.len()
    + timetable::ENTRIES.len()
    + homework::ENTRIES.len()
    + homework_2::ENTRIES.len()
    + homework_3::ENTRIES.len();

/// Registry entries of the `ui-calendar` area.
pub const ENTRIES: &[KeyEntry] = &crate::registry::join::<TOTAL>(&[
    board::ENTRIES,
    views::ENTRIES,
    reviews::ENTRIES,
    timetable::ENTRIES,
    homework::ENTRIES,
    homework_2::ENTRIES,
    homework_3::ENTRIES,
]);
