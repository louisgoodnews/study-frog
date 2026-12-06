//! Changing pages: build a new PDF from pages of others (reorder, delete, rotate, merge, split) and
//! edit the document properties. The original bytes are never changed; the result is always new.

use pdf_oxide::editor::DocumentEditor;

use crate::PdfBytes;
use crate::error::PdfError;
use crate::limits::{FILE_TIME_LIMIT_SECS, MAX_PAGES, check_size, guarded_for};

pub use crate::edit_props::{pdf_set_properties, pdf_text_object, write_properties};
pub use crate::edit_ranges::{parse_page_ranges, pdf_extract_ranges};

/// One page of the new file: a page of one of the source files, turned clockwise by `rotate` degrees.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageSpec {
    /// Which of the source files (an index into the list given to [`pdf_build`]).
    pub source: usize,
    /// The page of that file (0-based).
    pub page: usize,
    /// Extra clockwise rotation: 0, 90, 180 or 270.
    pub rotate: i32,
}

/// Document properties; `None` leaves a property as it is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Properties {
    /// Title.
    pub title: Option<String>,
    /// Author.
    pub author: Option<String>,
    /// Subject.
    pub subject: Option<String>,
}

/// Wrap a library error as an invalid-file error.
pub(crate) fn bad(e: impl std::fmt::Display) -> PdfError {
    PdfError::Invalid(e.to_string())
}

/// Remove objects nothing refers to any more (pages that were left out) and write the file.
fn tidy(bytes: &[u8]) -> Result<Vec<u8>, PdfError> {
    let mut doc = lopdf::Document::load_mem(bytes).map_err(bad)?;
    doc.prune_objects();
    let mut out = Vec::new();
    doc.save_to(&mut out).map_err(bad)?;
    Ok(out)
}

/// Build a new PDF from `plan`, taking pages from `sources`. Pages of one source that follow each other
/// are taken together; the order of the plan is the order of the result.
pub fn pdf_build(sources: &[PdfBytes], plan: &[PageSpec]) -> Result<Vec<u8>, PdfError> {
    if plan.is_empty() {
        return Err(PdfError::Invalid("there are no pages to write".to_owned()));
    }
    if plan.len() > MAX_PAGES {
        return Err(PdfError::TooBig(format!(
            "the result would have more than {MAX_PAGES} pages"
        )));
    }
    for s in sources {
        check_size(s)?;
    }
    if plan
        .iter()
        .any(|p| p.source >= sources.len() || p.rotate % 90 != 0)
    {
        return Err(PdfError::Invalid(
            "the page plan refers to a file or an angle that does not exist".to_owned(),
        ));
    }
    let (sources, plan) = (sources.to_vec(), plan.to_vec());
    guarded_for(FILE_TIME_LIMIT_SECS, move || {
        let mut merged: Option<DocumentEditor> = None;
        let mut at = 0;
        while at < plan.len() {
            let source = plan[at].source;
            let run: Vec<usize> = plan[at..]
                .iter()
                .take_while(|p| p.source == source)
                .map(|p| p.page)
                .collect();
            let mut editor =
                DocumentEditor::from_bytes(sources[source].as_ref().clone()).map_err(bad)?;
            let chunk = editor.extract_pages_to_bytes(&run).map_err(bad)?;
            at += run.len();
            match &mut merged {
                None => merged = Some(DocumentEditor::from_bytes(chunk).map_err(bad)?),
                Some(m) => {
                    m.merge_from_bytes(&chunk).map_err(bad)?;
                }
            }
        }
        let mut editor =
            merged.ok_or_else(|| PdfError::Invalid("there are no pages to write".to_owned()))?;
        for (i, spec) in plan.iter().enumerate().filter(|(_, p)| p.rotate != 0) {
            editor
                .rotate_page_by(i, spec.rotate.rem_euclid(360))
                .map_err(bad)?;
        }
        tidy(&editor.save_to_bytes().map_err(bad)?)
    })
}
