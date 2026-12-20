//! Makes a card or a question from one page of a PDF, with a link to that page.

use studyfrog_pdf::doc::pdf_info;
use studyfrog_pdf::error::describe_pdf_error;

use crate::create::IdSource;
use crate::create_more::{Created, NewItem, NewKind, create_item};
use crate::session::{ServiceError, VaultInfo, VaultSession};

use super::read::read_pdf;
use super::source::source_of;

/// What to make a card or a question from.
#[derive(Debug, Clone, Copy)]
pub struct ItemRequest<'a> {
    /// A card or a question.
    pub kind: NewKind,
    /// Vault-relative path of the PDF.
    pub pdf: &'a str,
    /// The page the text is from (0-based).
    pub page: usize,
    /// The front of a card or the prompt of a question.
    pub front: &'a str,
    /// The back of a card or the reference answer of a question.
    pub back: &'a str,
    /// The stack (vault-relative folder).
    pub folder: &'a str,
}

/// Make a card or a question with a source link to the page.
pub fn item_from_pdf(
    session: &mut VaultSession,
    req: &ItemRequest<'_>,
    ids: IdSource,
) -> Result<(VaultInfo, Created), ServiceError> {
    if !matches!(req.kind, NewKind::Card | NewKind::Question) {
        return Err(ServiceError::Invalid(
            "only cards and questions are made this way".to_owned(),
        ));
    }
    let bytes = read_pdf(session, req.pdf)?;
    let info = pdf_info(&bytes).map_err(|e| ServiceError::Invalid(describe_pdf_error(&e)))?;
    if req.page >= info.page_count {
        return Err(ServiceError::Invalid(format!(
            "that PDF has {} pages",
            info.page_count
        )));
    }
    let source = source_of(req.pdf, req.page);
    let item = NewItem {
        hint: "",
        answer_type: None,
        kind: req.kind,
        title: "",
        text: req.front,
        answer: req.back,
        tags: &[],
        parent: Some(req.folder),
        source: Some(&source),
        priority: None,
        difficulty: None,
        also_in: None,
    };
    create_item(session, &item, ids)
}
