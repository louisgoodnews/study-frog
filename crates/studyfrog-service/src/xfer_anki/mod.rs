//! The Anki importer: an `.apkg` file (a zip with the collection as an SQLite file and the media) becomes a bundle.
//! Decks become stacks, basic and cloze notes become cards, tags and pictures are kept, and the review log becomes reviews.

use crate::xfer_anki_db::rows;
use crate::xfer_anki_text::numbers;
pub use crate::xfer_anki_text::{cloze, html_to_text};
use crate::xfer_model::{Bundle, XReview, XStack, item, safe_folder};
use crate::xfer_plan::MAX_ITEMS;
use crate::xfer_zip::read_zip;
use rusqlite::{Connection, OpenFlags};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use studyfrog_core::plan::ItemKind;
use studyfrog_core::review::rating_from_value;

mod media_dir;
mod read_collection;

pub use media_dir::*;
use read_collection::*;
