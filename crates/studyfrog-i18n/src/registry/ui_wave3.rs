//! Wave 3 UI entries of the key registry (EPIC-087 final sweep).

#[path = "ui_wave3_01.rs"]
mod part_01;
#[path = "ui_wave3_02.rs"]
mod part_02;
#[path = "ui_wave3_03.rs"]
mod part_03;
#[path = "ui_wave3_04.rs"]
mod part_04;
#[path = "ui_wave3_05.rs"]
mod part_05;
#[path = "ui_wave3_06.rs"]
mod part_06;
#[path = "ui_wave3_07.rs"]
mod part_07;

use crate::registry::KeyEntry;

/// The total number of Wave 3 entries.
const TOTAL: usize = part_01::ENTRIES.len()
    + part_02::ENTRIES.len()
    + part_03::ENTRIES.len()
    + part_04::ENTRIES.len()
    + part_05::ENTRIES.len()
    + part_06::ENTRIES.len()
    + part_07::ENTRIES.len();

/// Registry entries of Wave 3 strings.
pub const ENTRIES: &[KeyEntry] = &crate::registry::join::<TOTAL>(&[
    part_01::ENTRIES,
    part_02::ENTRIES,
    part_03::ENTRIES,
    part_04::ENTRIES,
    part_05::ENTRIES,
    part_06::ENTRIES,
    part_07::ENTRIES,
]);
