//! What the PDF viewer remembers. Pure data; pictures of pages are kept as pixels and become
//! textures only in the view.

use std::sync::Arc;
pub use crate::pdf_effect::PdfEffect;
use studyfrog_pdf::doc::PdfInfo;
use studyfrog_pdf::render::Pixels;
use studyfrog_pdf::text::PageText;

mod max_page_pictures;
mod pdfmsg;

pub use max_page_pictures::*;
pub use pdfmsg::*;
