//! Wave 2 UI entries of the key registry (EPIC-083, EPIC-084, EPIC-087).

#[path = "ui_wave2_01.rs"]
mod part_01;
#[path = "ui_wave2_02.rs"]
mod part_02;
#[path = "ui_wave2_03.rs"]
mod part_03;
#[path = "ui_wave2_04.rs"]
mod part_04;
#[path = "ui_wave2_05.rs"]
mod part_05;
#[path = "ui_wave2_06.rs"]
mod part_06;
#[path = "ui_wave2_07.rs"]
mod part_07;
#[path = "ui_wave2_08.rs"]
mod part_08;
#[path = "ui_wave2_09.rs"]
mod part_09;
#[path = "ui_wave2_10.rs"]
mod part_10;
#[path = "ui_wave2_11.rs"]
mod part_11;
#[path = "ui_wave2_12.rs"]
mod part_12;
#[path = "ui_wave2_13.rs"]
mod part_13;
#[path = "ui_wave2_14.rs"]
mod part_14;
#[path = "ui_wave2_15.rs"]
mod part_15;

use crate::registry::KeyEntry;

/// The total number of Wave 2 entries.
const TOTAL: usize = part_01::ENTRIES.len()
    + part_02::ENTRIES.len()
    + part_03::ENTRIES.len()
    + part_04::ENTRIES.len()
    + part_05::ENTRIES.len()
    + part_06::ENTRIES.len()
    + part_07::ENTRIES.len()
    + part_08::ENTRIES.len()
    + part_09::ENTRIES.len()
    + part_10::ENTRIES.len()
    + part_11::ENTRIES.len()
    + part_12::ENTRIES.len()
    + part_13::ENTRIES.len()
    + part_14::ENTRIES.len()
    + part_15::ENTRIES.len();

/// Registry entries of Wave 2 strings.
pub const ENTRIES: &[KeyEntry] = &crate::registry::join::<TOTAL>(&[
    part_01::ENTRIES,
    part_02::ENTRIES,
    part_03::ENTRIES,
    part_04::ENTRIES,
    part_05::ENTRIES,
    part_06::ENTRIES,
    part_07::ENTRIES,
    part_08::ENTRIES,
    part_09::ENTRIES,
    part_10::ENTRIES,
    part_11::ENTRIES,
    part_12::ENTRIES,
    part_13::ENTRIES,
    part_14::ENTRIES,
    part_15::ENTRIES,
]);
