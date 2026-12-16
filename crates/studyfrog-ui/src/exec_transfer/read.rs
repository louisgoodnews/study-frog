//! Reading a file for the transfer dialog: a CSV file with the user's choices, or any other source.
use std::path::Path;

use studyfrog_service::xfer_adapters::{is_csv_path, read_csv_source, read_source};
use studyfrog_service::xfer_csv_map::CsvOptions;
use studyfrog_service::xfer_model::Bundle;

use crate::transfer_ui::CsvInfo;

/// A file read: its items, the name of the reader and, for CSV, how it was read.
pub(super) type Read = (Bundle, String, Option<Box<CsvInfo>>);

/// Read the file; a CSV file with the user's choices, and then also how it was read.
pub(super) fn read(path: &str, csv: &CsvOptions) -> Result<Read, String> {
    let path = Path::new(path);
    if !is_csv_path(path) {
        return read_source(path).map(|(b, a)| (b, a.to_owned(), None));
    }
    let r = read_csv_source(path, csv)?;
    let info = CsvInfo {
        sheet: r.sheet,
        problems: r.problems,
    };
    Ok((
        r.bundle,
        "CSV or TSV cards".to_owned(),
        Some(Box::new(info)),
    ))
}
