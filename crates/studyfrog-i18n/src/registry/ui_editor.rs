//! The `ui-editor` entries of the key registry (EPIC-087). Generated from `locales/en`.

#[path = "ui_editor_1.rs"]
mod ui_editor_1;
#[path = "ui_editor_2.rs"]
mod ui_editor_2;
#[path = "ui_editor_3.rs"]
mod ui_editor_3;
#[path = "ui_editor_4.rs"]
mod ui_editor_4;
#[path = "ui_editor_5.rs"]
mod ui_editor_5;
#[path = "ui_editor_6.rs"]
mod ui_editor_6;
#[path = "ui_editor_7.rs"]
mod ui_editor_7;

use super::KeyEntry;

/// The total number of entries in the `ui-editor` area.
const TOTAL: usize = ui_editor_1::ENTRIES.len()
    + ui_editor_2::ENTRIES.len()
    + ui_editor_3::ENTRIES.len()
    + ui_editor_4::ENTRIES.len()
    + ui_editor_5::ENTRIES.len()
    + ui_editor_6::ENTRIES.len()
    + ui_editor_7::ENTRIES.len();

/// Registry entries of the `ui-editor` area.
pub const ENTRIES: &[KeyEntry] = &crate::registry::join::<TOTAL>(&[
    ui_editor_1::ENTRIES,
    ui_editor_2::ENTRIES,
    ui_editor_3::ENTRIES,
    ui_editor_4::ENTRIES,
    ui_editor_5::ENTRIES,
    ui_editor_6::ENTRIES,
    ui_editor_7::ENTRIES,
]);
