//! Repairing rows that the splitting got wrong: unquoted commas inside a card, and unquoted line breaks.

use crate::xfer_csv_types::Mapping;

/// Splits a comma row with more cells than the header back into front and back, at the first cell that ends
/// with a question mark, so unquoted commas inside the front or the back do not truncate them.
pub(super) fn normalize_row(row: &[String], m: &Mapping, cols: usize, delim: char) -> Vec<String> {
    if delim != ',' || cols == 0 || row.len() <= cols || m.back != m.front + 1 || m.back >= cols {
        return row.to_vec();
    }
    let trail = cols - (m.back + 1);
    let mid = &row[m.front..row.len() - trail];
    let split = mid[..mid.len() - 1]
        .iter()
        .position(|s| !s.contains('\n') && s.trim_end().ends_with('?'))
        .unwrap_or(0);
    let mut out = row[..m.front].to_vec();
    out.push(mid[..=split].join(","));
    out.push(mid[split + 1..].join(","));
    out.extend_from_slice(&row[row.len() - trail..]);
    out
}

/// Joins continuation rows onto the row before them, with a line break, when the row before is short or the
/// continuation has too few cells: an unquoted line break inside a field of a headed comma file.
pub(super) fn merge_rows(
    rows: &[Vec<String>],
    m: &Mapping,
    cols: usize,
    delim: char,
) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = Vec::with_capacity(rows.len());
    for r in rows {
        if delim == ','
            && cols >= 3
            && let Some(prev) = out.last_mut()
            && (prev.len() < cols || (m.front > 0 && r.len() <= m.front))
            && let Some(first) = r.first()
        {
            if let Some(last) = prev.last_mut() {
                last.push('\n');
                last.push_str(first);
            }
            prev.extend_from_slice(&r[1..]);
        } else {
            out.push(r.clone());
        }
    }
    out
}
