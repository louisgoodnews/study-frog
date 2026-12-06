//! RFC 4180 delimited text parser with delimiter sniffing and header mapping.

mod cells;
mod header;
mod repair;
mod rows;
mod sniff;

use studyfrog_ext::types::ImportedCard;

use cells::{clean, parse_tags};
use header::{Mapping, detect_header};
use repair::{merge_rows, normalize_row};
use rows::parse_rows;
use sniff::sniff_delimiter;

/// Parse delimited text (CSV or TSV) into flashcards with RFC 4180 rules.
pub fn parse_delimited(text: &str, preferred: Option<char>) -> Result<Vec<ImportedCard>, String> {
    let delim = sniff_delimiter(text, preferred);
    let rows = parse_rows(text, delim)?;
    let Some(first) = rows.first() else {
        return Ok(Vec::new());
    };
    let head = detect_header(&first.fields).map_err(|e| format!("line {}: {e}", first.line))?;
    let (start_idx, cols) = head.as_ref().map_or((0, 0), |_| (1, first.fields.len()));
    let m = head.unwrap_or(Mapping {
        front: 0,
        back: 1,
        title: None,
        tags: Some(2),
    });
    merge_rows(&rows[start_idx..], &m, cols, delim)
        .iter()
        .map(|r| {
            let f = normalize_row(&r.fields, &m, cols, delim);
            if f.len() <= m.front.max(m.back) {
                return Err(format!(
                    "line {}: a card needs at least a front and a back",
                    r.line
                ));
            }
            let (front, back) = (clean(&f[m.front]), clean(&f[m.back]));
            for (val, side) in [(&front, "front"), (&back, "back")] {
                if val.is_empty() {
                    return Err(format!(
                        "line {}: the {side} of a card cannot be empty",
                        r.line
                    ));
                }
            }
            let get = |idx: Option<usize>| idx.and_then(|i| f.get(i)).map(String::as_str);
            Ok(ImportedCard {
                front,
                back,
                title: get(m.title).map_or_else(String::new, clean),
                tags: get(m.tags).map_or_else(Vec::new, parse_tags),
            })
        })
        .collect()
}
