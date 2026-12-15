#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! A `#` line before the CSV header names the model that wrote the file; the import reads past it.

use studyfrog_service::xfer_csv::from_csv;

const ROWS: &str =
    "stack,kind,title,front,back,tags\nbio,question,,What is a cell?,The smallest unit of life,\n";

#[test]
fn a_model_line_before_the_header_is_skipped() {
    let text = format!("# Claude Opus 5.5\n{ROWS}");
    let bundle = from_csv(&text).unwrap();
    assert_eq!(bundle.items.len(), 1);
    assert!(bundle.warnings.is_empty(), "{:?}", bundle.warnings);
}

#[test]
fn several_comment_lines_and_a_byte_order_mark_are_skipped() {
    let text = format!("\u{feff}# first line\n# second line\n{ROWS}");
    let bundle = from_csv(&text).unwrap();
    assert_eq!(bundle.items.len(), 1);
}

#[test]
fn a_file_without_a_comment_reads_as_before() {
    let bundle = from_csv(ROWS).unwrap();
    assert_eq!(bundle.items.len(), 1);
}
