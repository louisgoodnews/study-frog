//! Reading a whole CSV or TSV file with the options: whatever is not chosen is detected.

use crate::xfer_csv::rows;
use crate::xfer_csv_types::{CsvOptions, CsvRead, Sheet, problem_text};
use crate::xfer_model::Bundle;

use super::guess::{guess_map, looks_like_header};
use super::repair::{merge_rows, normalize_row};
use super::row::row_item;
use super::text::{decode, detect_delimiter};

/// How many rows the dialog shows.
pub const SHOWN_ROWS: usize = 5;

/// Read a CSV or TSV file with the options; whatever is not chosen is detected. `Err` only when no reading is
/// possible at all (an empty file, or fewer than two columns).
pub fn read_csv(bytes: &[u8], o: &CsvOptions) -> Result<CsvRead, String> {
    let (text, latin1) = decode(bytes, o.latin1);
    let delimiter = o.delimiter.unwrap_or_else(|| detect_delimiter(&text));
    let table = rows(&text, delimiter);
    let Some(first) = table.first() else {
        return Err("the file is empty".to_owned());
    };
    let header = o.header.unwrap_or_else(|| looks_like_header(first));
    let names: Vec<String> = if header {
        first.iter().map(|c| c.trim().to_owned()).collect()
    } else {
        (1..=first.len()).map(|i| format!("Column {i}")).collect()
    };
    let map = o.map.or_else(|| guess_map(first, header)).ok_or_else(|| {
        "it needs at least two columns: the front and the back of each card".to_owned()
    })?;
    let cols = if header { names.len() } else { 0 };
    let body: Vec<Vec<String>> = merge_rows(&table[usize::from(header)..], &map, cols, delimiter)
        .iter()
        .map(|r| normalize_row(r, &map, cols, delimiter))
        .collect();
    let mut bundle = Bundle::default();
    let mut problems = Vec::new();
    for (i, row) in body.iter().enumerate() {
        match row_item(row, &map, i + 1 + usize::from(header), &names) {
            Ok(it) => bundle.items.push(it),
            Err(p) => problems.extend(p),
        }
    }
    bundle.warnings = problems.iter().map(problem_text).collect();
    let sheet = Sheet {
        delimiter,
        latin1,
        header,
        names,
        first_rows: body.into_iter().take(SHOWN_ROWS).collect(),
        map,
    };
    Ok(CsvRead {
        bundle,
        sheet,
        problems,
    })
}
