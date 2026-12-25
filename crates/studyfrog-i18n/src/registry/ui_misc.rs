//! The `ui-misc` entries of the key registry (EPIC-087). Generated from `locales/en`.

#[path = "ui_misc_1.rs"]
mod ui_misc_1;
#[path = "ui_misc_10.rs"]
mod ui_misc_10;
#[path = "ui_misc_2.rs"]
mod ui_misc_2;
#[path = "ui_misc_3.rs"]
mod ui_misc_3;
#[path = "ui_misc_4.rs"]
mod ui_misc_4;
#[path = "ui_misc_5.rs"]
mod ui_misc_5;
#[path = "ui_misc_6.rs"]
mod ui_misc_6;
#[path = "ui_misc_7.rs"]
mod ui_misc_7;
#[path = "ui_misc_8.rs"]
mod ui_misc_8;
#[path = "ui_misc_9.rs"]
mod ui_misc_9;

use super::KeyEntry;

/// The number of entries in the `ui-misc` area.
pub const TOTAL: usize = ui_misc_1::ENTRIES.len()
    + ui_misc_2::ENTRIES.len()
    + ui_misc_3::ENTRIES.len()
    + ui_misc_4::ENTRIES.len()
    + ui_misc_5::ENTRIES.len()
    + ui_misc_6::ENTRIES.len()
    + ui_misc_7::ENTRIES.len()
    + ui_misc_8::ENTRIES.len()
    + ui_misc_9::ENTRIES.len()
    + ui_misc_10::ENTRIES.len();

/// Registry entries of the `ui-misc` area.
pub const ENTRIES: &[KeyEntry] = &crate::registry::join::<TOTAL>(&[
    ui_misc_1::ENTRIES,
    ui_misc_2::ENTRIES,
    ui_misc_3::ENTRIES,
    ui_misc_4::ENTRIES,
    ui_misc_5::ENTRIES,
    ui_misc_6::ENTRIES,
    ui_misc_7::ENTRIES,
    ui_misc_8::ENTRIES,
    ui_misc_9::ENTRIES,
    ui_misc_10::ENTRIES,
]);
