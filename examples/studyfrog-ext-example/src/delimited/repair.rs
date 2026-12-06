//! Repairs for CSV rows that a comma or a line break split apart, so that each card is one row again.

use super::header::Mapping;
use super::rows::RawRow;

/// Re-join a row that a comma inside the front or back text split into too many cells.
pub(super) fn normalize_row(
    fields: &[String],
    m: &Mapping,
    cols: usize,
    delim: char,
) -> Vec<String> {
    if delim != ',' || cols == 0 || fields.len() <= cols || m.back != m.front + 1 || m.back >= cols
    {
        return fields.to_vec();
    }
    let trail = cols - (m.back + 1);
    let mid = &fields[m.front..fields.len() - trail];
    let split = mid[..mid.len() - 1]
        .iter()
        .position(|s| !s.contains('\n') && s.trim_end().ends_with('?'))
        .unwrap_or(0);
    let mut out = fields[..m.front].to_vec();
    out.push(mid[..=split].join(","));
    out.push(mid[split + 1..].join(","));
    out.extend_from_slice(&fields[fields.len() - trail..]);
    out
}

/// Join each row that continues the previous one (too few cells, or a line break inside a field).
pub(super) fn merge_rows(rows: &[RawRow], m: &Mapping, cols: usize, delim: char) -> Vec<RawRow> {
    let mut out: Vec<RawRow> = Vec::with_capacity(rows.len());
    for r in rows {
        if delim == ','
            && cols >= 3
            && let Some(prev) = out.last_mut()
            && (prev.fields.len() < cols || (m.front > 0 && r.fields.len() <= m.front))
            && let Some(first) = r.fields.first()
        {
            if let Some(last) = prev.fields.last_mut() {
                last.push('\n');
                last.push_str(first);
            }
            prev.fields.extend_from_slice(&r.fields[1..]);
        } else {
            out.push(RawRow {
                line: r.line,
                fields: r.fields.clone(),
            });
        }
    }
    out
}
