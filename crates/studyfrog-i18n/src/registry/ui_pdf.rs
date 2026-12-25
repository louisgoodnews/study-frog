//! The `ui-pdf` entries of the key registry (EPIC-087). Generated from `locales/en`.

#[path = "ui_pdf_1.rs"]
mod ui_pdf_1;
#[path = "ui_pdf_2.rs"]
mod ui_pdf_2;
#[path = "ui_pdf_3.rs"]
mod ui_pdf_3;
#[path = "ui_pdf_4.rs"]
mod ui_pdf_4;
#[path = "ui_pdf_5.rs"]
mod ui_pdf_5;
#[path = "ui_pdf_6.rs"]
mod ui_pdf_6;

use super::KeyEntry;

/// The number of entries in the `ui-pdf` area.
pub const TOTAL: usize = ui_pdf_1::ENTRIES.len()
    + ui_pdf_2::ENTRIES.len()
    + ui_pdf_3::ENTRIES.len()
    + ui_pdf_4::ENTRIES.len()
    + ui_pdf_5::ENTRIES.len()
    + ui_pdf_6::ENTRIES.len();

/// Registry entries of the `ui-pdf` area.
pub const ENTRIES: &[KeyEntry] = &crate::registry::join::<TOTAL>(&[
    ui_pdf_1::ENTRIES,
    ui_pdf_2::ENTRIES,
    ui_pdf_3::ENTRIES,
    ui_pdf_4::ENTRIES,
    ui_pdf_5::ENTRIES,
    ui_pdf_6::ENTRIES,
]);
