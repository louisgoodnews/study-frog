//! The `ui-items` entries of the key registry (EPIC-087). Generated from `locales/en`.

#[path = "ui_items_1.rs"]
mod part_1;
#[path = "ui_items_2.rs"]
mod part_2;
#[path = "ui_items_3.rs"]
mod part_3;
#[path = "ui_items_4.rs"]
mod part_4;
#[path = "ui_items_5.rs"]
mod part_5;
#[path = "ui_items_6.rs"]
mod part_6;
#[path = "ui_items_7.rs"]
mod part_7;
#[path = "ui_items_8.rs"]
mod part_8;

use crate::registry::{KeyEntry, join};

/// The number of entries in the `ui-items` area.
const TOTAL: usize = part_1::PART_1.len()
    + part_2::PART_2.len()
    + part_3::PART_3.len()
    + part_4::PART_4.len()
    + part_5::PART_5.len()
    + part_6::PART_6.len()
    + part_7::PART_7.len()
    + part_8::PART_8.len();

/// Registry entries of the `ui-items` area.
pub const ENTRIES: &[KeyEntry] = &join::<TOTAL>(&[
    part_1::PART_1,
    part_2::PART_2,
    part_3::PART_3,
    part_4::PART_4,
    part_5::PART_5,
    part_6::PART_6,
    part_7::PART_7,
    part_8::PART_8,
]);
