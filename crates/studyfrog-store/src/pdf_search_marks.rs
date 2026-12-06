//! Highlights and notes of PDFs as search hits: matches on the covered text or on the note.

use rusqlite::{Connection, params};

use crate::error::{StoreError, sql_err};
use crate::pdf_search::{PdfHit, snippet};

/// Highlights and notes whose covered text or note contains the query.
pub(crate) fn mark_hits(
    conn: &Connection,
    pattern: &str,
    needle: &str,
    room: usize,
) -> Result<Vec<PdfHit>, StoreError> {
    let mut stmt = conn
        .prepare("SELECT m.path, d.title, m.page, m.text, m.note FROM pdf_mark m JOIN pdf_doc d ON d.path = m.path WHERE m.text LIKE ?1 ESCAPE '\\' OR m.note LIKE ?1 ESCAPE '\\' ORDER BY d.title COLLATE NOCASE, m.page LIMIT ?2")
        .map_err(sql_err)?;
    let rows = stmt
        .query_map(params![pattern, room as i64], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
            ))
        })
        .map_err(sql_err)?;
    let mut hits = Vec::new();
    for r in rows {
        let (path, title, page, text, note) = r.map_err(sql_err)?;
        let from = if note.to_lowercase().contains(&needle.to_lowercase()) {
            note
        } else {
            text
        };
        hits.push(PdfHit {
            path,
            title,
            page: Some(page as usize + 1),
            snippet: snippet(&from, needle),
            annotation: true,
        });
    }
    Ok(hits)
}
