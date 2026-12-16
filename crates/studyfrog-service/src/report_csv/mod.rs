//! The reports as one CSV table (RFC 4180): `section,subject,metric,value`, one row per number, so a
//! spreadsheet can pivot it. Pure.

mod data;
mod extras;
mod measures;
mod render;
mod row;
mod runs;

pub use self::data::{ReportCsvData, data_of};
pub use self::render::{report_csv, report_csv_name};
