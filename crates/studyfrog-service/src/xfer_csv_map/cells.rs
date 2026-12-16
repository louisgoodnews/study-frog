//! Reading one cell of a row, and naming the columns that have no header name.

/// The trimmed cell at column `at`; an empty text when the row has no such column.
pub(super) fn cell(row: &[String], at: Option<usize>) -> &str {
    at.and_then(|i| row.get(i)).map_or("", |s| s.trim())
}

/// The cell at column `at` with escaped newlines unescaped and `<br>` tags turned into newlines.
pub(super) fn clean_cell(row: &[String], at: Option<usize>) -> String {
    let mut s = crate::content::unescape_newlines(cell(row, at));
    for br in ["<br>", "<br/>", "<br />", "<BR>", "<BR/>", "<BR />"] {
        s = s.replace(br, "\n");
    }
    s.trim().to_owned()
}

/// The name of column `at`, or `Column N` (numbered from 1) when the header has no name for it.
pub(super) fn name_of(names: &[String], at: usize) -> String {
    names
        .get(at)
        .cloned()
        .unwrap_or_else(|| format!("Column {}", at + 1))
}
