//! Writing new PDFs from old ones: rearranged, rotated, merged, split, with the user's highlights and
//! notes and new properties. The original is never changed; the result is always a new file.

mod io;
mod paths;
mod remap;
mod save;
mod split;
mod types;

pub use self::save::save_pdf_copy;
pub use self::split::{pdf_page_total, split_pdf};
pub use self::types::{SaveRequest, SavedCopy};
