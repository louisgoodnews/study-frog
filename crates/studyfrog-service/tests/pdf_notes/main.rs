#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Notes made from PDF text keep a link back to the page.

#[path = "../../../studyfrog-pdf/tests/common/mod.rs"]
mod pdfmake;
use std::fs;
use std::path::PathBuf;
use studyfrog_service::create::IdSource;
use studyfrog_service::pdf_notes::{NoteRequest, note_from_pdf, reflow};
use studyfrog_service::session::{VaultSession, open_vault};
use studyfrog_store::pdf_notes::{items_made_from, split_source};

mod dir;
mod pictures_are_listed_at_the_end_of_the_note;

use dir::*;
