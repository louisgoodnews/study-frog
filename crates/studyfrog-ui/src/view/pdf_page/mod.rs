//! One page of a PDF: its picture as a texture, the words found by the search, and the words the
//! user selects by dragging a rectangle.

use std::sync::Arc;

use studyfrog_pdf::render::Pixels;

use crate::pdf_types::{PageKey, PdfView};
pub use crate::view::pdf_texture::{mark_used, prune, texture};

mod draw;
mod input;
mod scale;

pub use draw::draw;
pub(crate) use scale::{POINT_PX, layout};

/// The picture for `key`, else any other picture of the same page.
pub fn picture_for(view: &PdfView, key: PageKey) -> Option<Arc<Pixels>> {
    let exact = view.pictures.iter().find(|(k, _)| *k == key);
    let same_page = view.pictures.iter().rev().find(|(k, _)| k.page == key.page);
    exact.or(same_page).map(|(_, px)| px.clone())
}
