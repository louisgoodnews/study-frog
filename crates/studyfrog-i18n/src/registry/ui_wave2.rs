//! Wave 2 UI entries of the key registry (EPIC-083, EPIC-084, EPIC-087).

#[path = "ui_wave2_01.rs"]
mod part_1;
#[path = "ui_wave2_02.rs"]
mod part_2;
#[path = "ui_wave2_03.rs"]
mod part_3;
#[path = "ui_wave2_04.rs"]
mod part_4;
#[path = "ui_wave2_05.rs"]
mod part_5;
#[path = "ui_wave2_06.rs"]
mod part_6;
#[path = "ui_wave2_07.rs"]
mod part_7;
#[path = "ui_wave2_08.rs"]
mod part_8;
#[path = "ui_wave2_09.rs"]
mod part_9;
#[path = "ui_wave2_10.rs"]
mod part_10;

use crate::registry::KeyEntry;

/// The total number of Wave 2 entries.
const TOTAL: usize = part_1::ENTRIES.len()
    + part_2::ENTRIES.len()
    + part_3::ENTRIES.len()
    + part_4::ENTRIES.len()
    + part_5::ENTRIES.len()
    + part_6::ENTRIES.len()
    + part_7::ENTRIES.len()
    + part_8::ENTRIES.len()
    + part_9::ENTRIES.len()
    + part_10::ENTRIES.len();

/// Registry entries of Wave 2 strings.
pub const ENTRIES: &[KeyEntry] = &crate::registry::join::<TOTAL>(&[
    part_1::ENTRIES,
    part_2::ENTRIES,
    part_3::ENTRIES,
    part_4::ENTRIES,
    part_5::ENTRIES,
    part_6::ENTRIES,
    part_7::ENTRIES,
    part_8::ENTRIES,
    part_9::ENTRIES,
    part_10::ENTRIES,
]);
