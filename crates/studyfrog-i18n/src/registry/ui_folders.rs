//! The `ui-folders` entries of the key registry (EPIC-087). Generated from `locales/en`.

#[path = "ui_folders_1.rs"]
mod ui_folders_1;
#[path = "ui_folders_2.rs"]
mod ui_folders_2;
#[path = "ui_folders_3.rs"]
mod ui_folders_3;
#[path = "ui_folders_4.rs"]
mod ui_folders_4;
#[path = "ui_folders_5.rs"]
mod ui_folders_5;
#[path = "ui_folders_6.rs"]
mod ui_folders_6;
#[path = "ui_folders_7.rs"]
mod ui_folders_7;

use crate::registry::{KeyEntry, join};

/// The number of entries in the `ui-folders` area.
const TOTAL: usize = ui_folders_1::PART_1.len()
    + ui_folders_2::PART_2.len()
    + ui_folders_3::PART_3.len()
    + ui_folders_4::PART_4.len()
    + ui_folders_5::PART_5.len()
    + ui_folders_6::PART_6.len()
    + ui_folders_7::PART_7.len();

/// Registry entries of the `ui-folders` area.
pub const ENTRIES: &[KeyEntry] = &join::<TOTAL>(&[
    ui_folders_1::PART_1,
    ui_folders_2::PART_2,
    ui_folders_3::PART_3,
    ui_folders_4::PART_4,
    ui_folders_5::PART_5,
    ui_folders_6::PART_6,
    ui_folders_7::PART_7,
]);
