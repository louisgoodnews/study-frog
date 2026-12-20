//! Makes a note from the text of PDF pages or a selection.

use studyfrog_pdf::doc::pdf_info;
use studyfrog_pdf::error::describe_pdf_error;

use crate::create::IdSource;
use crate::create_more::{Created, NewItem, NewKind, create_item};
use crate::session::{ServiceError, VaultInfo, VaultSession};

use super::read::{page_text, read_pdf};
use super::reflow::reflow;
use super::source::source_of;

/// Most pages one note may be made from.
pub const MAX_NOTE_PAGES: usize = 100;

/// What to make a note from.
#[derive(Debug, Clone, Copy)]
pub struct NoteRequest<'a> {
    /// Vault-relative path of the PDF.
    pub pdf: &'a str,
    /// First page (0-based).
    pub first: usize,
    /// Last page (0-based).
    pub last: usize,
    /// Text the user selected; used instead of the pages when given.
    pub selection: Option<&'a str>,
    /// The stack (vault-relative folder) the note goes into.
    pub folder: &'a str,
    /// Title; empty takes the PDF's name and the page.
    pub title: &'a str,
    /// Pictures (vault-relative paths) to put at the end of the note.
    pub pictures: &'a [String],
}

/// Makes the note from the selection or the pages, puts it in the stack, and returns the vault and the new item.
pub fn note_from_pdf(
    session: &mut VaultSession,
    req: &NoteRequest<'_>,
    ids: IdSource,
) -> Result<(VaultInfo, Created), ServiceError> {
    let bytes = read_pdf(session, req.pdf)?;
    let info = pdf_info(&bytes).map_err(|e| ServiceError::Invalid(describe_pdf_error(&e)))?;
    let (first, last) = (req.first, req.last.max(req.first));
    if last >= info.page_count || last - first >= MAX_NOTE_PAGES {
        return Err(ServiceError::Invalid(format!(
            "choose pages 1 to {} of this PDF, at most {MAX_NOTE_PAGES} at a time",
            info.page_count
        )));
    }
    let body = match req.selection.map(reflow).filter(|t| !t.trim().is_empty()) {
        Some(t) => t,
        None => (first..=last)
            .map(|p| page_text(&bytes, p))
            .collect::<Result<Vec<_>, _>>()?
            .join("\n\n"),
    };
    let name = info
        .title
        .clone()
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| req.pdf.to_owned());
    let pages = if first == last {
        format!("page {}", first + 1)
    } else {
        format!("pages {} to {}", first + 1, last + 1)
    };
    let title = if req.title.trim().is_empty() {
        format!("{name}, {pages}")
    } else {
        req.title.trim().to_owned()
    };
    let images: String = req
        .pictures
        .iter()
        .map(|p| format!("\n\n{}", picture_line(p)))
        .collect();
    let text = format!("From {name}, {pages}.\n\n{body}{images}");
    let source = source_of(req.pdf, first);
    let item = NewItem {
        hint: "",
        answer_type: None,
        kind: NewKind::Note,
        title: &title,
        text: &text,
        answer: "",
        tags: &[],
        parent: Some(req.folder),
        source: Some(&source),
        priority: None,
        difficulty: None,
        also_in: None,
    };
    create_item(session, &item, ids)
}

/// The Markdown that shows a picture of the vault.
fn picture_line(rel: &str) -> String {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    format!(
        "![{}]({rel})",
        name.rsplit_once('.').map_or(name, |(s, _)| s)
    )
}
