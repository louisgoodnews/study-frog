//! Additional UI areas of the key registry, split into one module per area (EPIC-087).

/// Registry entries for the `ui-agent` area.
#[path = "ui_agent.rs"]
pub mod ui_agent;
/// Registry entries for the `ui-calendar` area.
#[path = "ui_calendar.rs"]
pub mod ui_calendar;
/// Registry entries for the `ui-diary` area.
#[path = "ui_diary.rs"]
pub mod ui_diary;
/// Registry entries for the `ui-editor` area.
#[path = "ui_editor.rs"]
pub mod ui_editor;
/// Registry entries for the `ui-folders` area.
#[path = "ui_folders.rs"]
pub mod ui_folders;
/// Registry entries for the `ui-games` area.
#[path = "ui_games.rs"]
pub mod ui_games;
/// Registry entries for the indirect and plural UI strings.
#[path = "ui_indirect.rs"]
pub mod ui_indirect;
/// Registry entries for the `ui-items` area.
#[path = "ui_items.rs"]
pub mod ui_items;
/// Registry entries for the `ui-misc` area.
#[path = "ui_misc.rs"]
pub mod ui_misc;
/// Registry entries for the `ui-modals` area.
#[path = "ui_modals.rs"]
pub mod ui_modals;
/// Registry entries for the `ui-pdf` area.
#[path = "ui_pdf.rs"]
pub mod ui_pdf;
/// Registry entries for the `ui-reports` area.
#[path = "ui_reports.rs"]
pub mod ui_reports;
/// Registry entries for the `ui-settings` area.
#[path = "ui_settings.rs"]
pub mod ui_settings;
/// Registry entries for Repair Wave 2 (EPIC-083, EPIC-084, EPIC-087).
#[path = "ui_wave2.rs"]
pub mod ui_wave2;
/// Registry entries for Repair Wave 3 (EPIC-087 final sweep).
#[path = "ui_wave3.rs"]
pub mod ui_wave3;
/// Registry entries for Repair Wave 4 (EPIC-087 final key allocation).
#[path = "ui_wave4.rs"]
pub mod ui_wave4;
/// Registry entries for Repair Wave 5 (EPIC-087 final polish).
#[path = "ui_wave5.rs"]
pub mod ui_wave5;

use super::KeyEntry;

/// The number of entries in the 17 UI area modules.
pub const TOTAL: usize = ui_diary::ENTRIES.len()
    + ui_folders::ENTRIES.len()
    + ui_items::ENTRIES.len()
    + ui_games::ENTRIES.len()
    + ui_pdf::ENTRIES.len()
    + ui_calendar::ENTRIES.len()
    + ui_agent::ENTRIES.len()
    + ui_reports::ENTRIES.len()
    + ui_modals::ENTRIES.len()
    + ui_editor::ENTRIES.len()
    + ui_settings::ENTRIES.len()
    + ui_misc::ENTRIES.len()
    + ui_indirect::ENTRIES.len()
    + ui_wave2::ENTRIES.len()
    + ui_wave3::ENTRIES.len()
    + ui_wave4::ENTRIES.len()
    + ui_wave5::ENTRIES.len();

/// Every entry of the 17 UI area modules, joined at compile time.
pub const ENTRIES: &[KeyEntry] = &crate::registry::join::<TOTAL>(&[
    ui_diary::ENTRIES,
    ui_folders::ENTRIES,
    ui_items::ENTRIES,
    ui_games::ENTRIES,
    ui_pdf::ENTRIES,
    ui_calendar::ENTRIES,
    ui_agent::ENTRIES,
    ui_reports::ENTRIES,
    ui_modals::ENTRIES,
    ui_editor::ENTRIES,
    ui_settings::ENTRIES,
    ui_misc::ENTRIES,
    ui_indirect::ENTRIES,
    ui_wave2::ENTRIES,
    ui_wave3::ENTRIES,
    ui_wave4::ENTRIES,
    ui_wave5::ENTRIES,
]);
