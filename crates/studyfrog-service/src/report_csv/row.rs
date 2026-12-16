//! One CSV row: each cell is quoted when it needs to be, and the cells are joined with commas.

/// A cell, in double quotes when it holds a comma, a quote or a line break.
fn cell(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_owned()
    }
}

/// One row of four cells: section, subject, metric and value.
pub(super) fn row(section: &str, subject: &str, metric: &str, value: impl ToString) -> String {
    let fields = [section, subject, metric, &value.to_string()];
    fields.map(cell).join(",")
}
