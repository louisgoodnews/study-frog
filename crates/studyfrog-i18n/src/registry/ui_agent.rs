//! The `ui-agent` entries of the key registry (EPIC-087). Generated from `locales/en`.

#[path = "ui_agent_01.rs"]
mod part_01;
#[path = "ui_agent_02.rs"]
mod part_02;
#[path = "ui_agent_03.rs"]
mod part_03;
#[path = "ui_agent_04.rs"]
mod part_04;
#[path = "ui_agent_05.rs"]
mod part_05;
#[path = "ui_agent_06.rs"]
mod part_06;
#[path = "ui_agent_07.rs"]
mod part_07;
#[path = "ui_agent_08.rs"]
mod part_08;
#[path = "ui_agent_09.rs"]
mod part_09;
#[path = "ui_agent_10.rs"]
mod part_10;
#[path = "ui_agent_11.rs"]
mod part_11;
#[path = "ui_agent_12.rs"]
mod part_12;
#[path = "ui_agent_13.rs"]
mod part_13;
#[path = "ui_agent_14.rs"]
mod part_14;
#[path = "ui_agent_15.rs"]
mod part_15;

use crate::registry::KeyEntry;

/// The total number of entries in the `ui-agent` area.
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

/// Registry entries of the `ui-agent` area.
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
