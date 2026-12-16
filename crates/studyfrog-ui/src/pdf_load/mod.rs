//! The PDF viewer's loading side: pictures and words arriving, searching inside the file. Pure.

mod pages;
mod search;

pub(crate) use pages::{need, rendered, text_loaded};
pub(crate) use search::{found, hit, query};
