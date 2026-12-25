//! The `ui-diary` entries of the key registry (EPIC-087). Generated from `locales/en`.

#[path = "ui_diary_1.rs"]
mod part_1;
#[path = "ui_diary_2.rs"]
mod part_2;
#[path = "ui_diary_3.rs"]
mod part_3;
#[path = "ui_diary_4.rs"]
mod part_4;
#[path = "ui_diary_5.rs"]
mod part_5;

use super::KeyEntry;

/// Total number of `ui-diary` registry entries.
const TOTAL: usize = part_1::ENTRIES.len()
    + part_2::ENTRIES.len()
    + part_3::ENTRIES.len()
    + part_4::ENTRIES.len()
    + part_5::ENTRIES.len();

/// Registry entries of the `ui-diary` area.
pub const ENTRIES: &[KeyEntry] = &crate::registry::join::<TOTAL>(&[
    part_1::ENTRIES,
    part_2::ENTRIES,
    part_3::ENTRIES,
    part_4::ENTRIES,
    part_5::ENTRIES,
]);
