//! A Markdown note made from the handwriting of one PDF page (STORY-0267, step 1). The text is typed by
//! the person; no recogniser runs. The note carries the same `source` key as the notes made from PDF text,
//! so the item page and the viewer find it.

use crate::create::IdSource;
use crate::create_more::{Created, NewItem, NewKind, create_item_with_extra};
use crate::pdf_ink::load_ink;
use crate::pdf_notes::source_of;
use crate::session::{ServiceError, VaultInfo, VaultSession};

/// What to make the note from.
#[derive(Debug, Clone, Copy)]
pub struct InkNoteRequest<'a> {
    /// Vault-relative path of the PDF the ink is written on.
    pub pdf: &'a str,
    /// The page (0-based).
    pub page: usize,
    /// The text the person typed or confirmed for the handwriting.
    pub text: &'a str,
    /// The stack (vault-relative folder) the note goes into.
    pub folder: &'a str,
    /// Name of the recogniser that read the handwriting, if any (recorded in front matter).
    pub recogniser: Option<&'a str>,
}

/// Whether the ink file of a PDF has a stroke on this page (0-based).
pub fn has_ink_on_page(
    session: &VaultSession,
    pdf: &str,
    page: usize,
) -> Result<bool, ServiceError> {
    Ok(load_ink(session, pdf)?.iter().any(|s| s.page == page))
}

/// Make the note. Refused, with nothing written, when the page has no ink or the text is empty.
pub fn note_from_ink(
    session: &mut VaultSession,
    req: &InkNoteRequest<'_>,
    ids: IdSource,
) -> Result<(VaultInfo, Created), ServiceError> {
    if !has_ink_on_page(session, req.pdf, req.page)? {
        return Err(ServiceError::Invalid(
            "this page has no handwriting to convert".to_owned(),
        ));
    }
    let text = req.text.trim();
    if text.is_empty() {
        return Err(ServiceError::Invalid(
            "type the text of the handwriting before saving".to_owned(),
        ));
    }
    let name = req.pdf.rsplit('/').next().unwrap_or(req.pdf);
    let page = req.page + 1;
    let title = format!("Handwriting from {name}, page {page}");
    let body = format!("From {name}, page {page}.\n\n{text}");
    let source = source_of(req.pdf, req.page);
    let item = NewItem {
        hint: "",
        answer_type: None,
        kind: NewKind::Note,
        title: &title,
        text: &body,
        answer: "",
        tags: &[],
        parent: Some(req.folder),
        source: Some(&source),
        priority: None,
        difficulty: None,
        also_in: None,
    };
    let extra: Vec<(&str, &str)> = req
        .recogniser
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|name| ("recogniser", name))
        .into_iter()
        .collect();
    create_item_with_extra(session, &item, ids, &extra)
}
