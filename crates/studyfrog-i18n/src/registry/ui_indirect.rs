//! Indirect and plural UI entries of the key registry (EPIC-087).

#[path = "ui_indirect_1.rs"]
mod part_1;
#[path = "ui_indirect_2.rs"]
mod part_2;
#[path = "ui_indirect_3.rs"]
mod part_3;
#[path = "ui_indirect_4.rs"]
mod part_4;
#[path = "ui_indirect_5.rs"]
mod part_5;
#[path = "ui_indirect_6.rs"]
mod part_6;
#[path = "ui_indirect_7.rs"]
mod part_7;
#[path = "ui_indirect_8.rs"]
mod part_8;
#[path = "ui_indirect_9.rs"]
mod part_9;

use crate::registry::KeyEntry;

/// The total number of indirect and plural entries.
const TOTAL: usize = part_1::ENTRIES.len()
    + part_2::ENTRIES.len()
    + part_3::ENTRIES.len()
    + part_4::ENTRIES.len()
    + part_5::ENTRIES.len()
    + part_6::ENTRIES.len()
    + part_7::ENTRIES.len()
    + part_8::ENTRIES.len()
    + part_9::ENTRIES.len();

/// Registry entries of the indirect and plural UI strings.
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
]);
