//! The `ui-settings` entries of the key registry (EPIC-087). Generated from `locales/en`.

#[path = "ui_settings_1.rs"]
mod part_1;
#[path = "ui_settings_2.rs"]
mod part_2;
#[path = "ui_settings_3.rs"]
mod part_3;
#[path = "ui_settings_4.rs"]
mod part_4;
#[path = "ui_settings_5.rs"]
mod part_5;
#[path = "ui_settings_6.rs"]
mod part_6;
#[path = "ui_settings_7.rs"]
mod part_7;
#[path = "ui_settings_8.rs"]
mod part_8;

use super::KeyEntry;

/// Total number of `ui-settings` registry entries.
const TOTAL: usize = part_1::ENTRIES.len()
    + part_2::ENTRIES.len()
    + part_3::ENTRIES.len()
    + part_4::ENTRIES.len()
    + part_5::ENTRIES.len()
    + part_6::ENTRIES.len()
    + part_7::ENTRIES.len()
    + part_8::ENTRIES.len();

/// Registry entries of the `ui-settings` area.
pub const ENTRIES: &[KeyEntry] = &crate::registry::join::<TOTAL>(&[
    part_1::ENTRIES,
    part_2::ENTRIES,
    part_3::ENTRIES,
    part_4::ENTRIES,
    part_5::ENTRIES,
    part_6::ENTRIES,
    part_7::ENTRIES,
    part_8::ENTRIES,
]);
