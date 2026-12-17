#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Converting a page's handwriting into a reviewed note (STORY-0267, step 1): Cancel writes nothing and
//! keeps the strokes, Save writes a note with the page's source key, and a failed write keeps the text.

use studyfrog_ui::effect::EffectVault;
#[path = "../common/mod.rs"]
mod common;
#[path = "../../../studyfrog-pdf/tests/common/mod.rs"]
mod pdfmake;
use common::{run_to_idle, temp_dir};
use std::fs;
use std::path::Path;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, worker_new};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::pdf_extract_types::ExtractMsg;
use studyfrog_ui::pdf_types::PdfMsg;
use studyfrog_ui::pdf_ui::ink_types::{InkMode, InkMsg};
use studyfrog_ui::pdf_ui::review_types::ReviewMsg;

mod save_writes_a_note_with_the_page_source_and_the_viewer_lists_it;
mod send;
#[allow(unused_imports)]
use save_writes_a_note_with_the_page_source_and_the_viewer_lists_it::*;

use send::*;
