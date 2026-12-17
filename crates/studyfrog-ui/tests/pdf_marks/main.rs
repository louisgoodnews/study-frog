#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Highlights and notes in the viewer, written to the file next to the PDF.

use studyfrog_ui::effect::EffectVault;
#[path = "../common/mod.rs"]
mod common;
#[path = "../../../studyfrog-pdf/tests/common/mod.rs"]
mod pdfmake;
use common::{NOW_NS, run_to_idle, temp_dir};
use std::fs;
use studyfrog_config::pdf_marks::{MarkKind, parse_marks};
use studyfrog_pdf::render::PageRect;
use studyfrog_pdf::text::WordBox;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, worker_new};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::pdf_mark_types::MarkMsg;
use studyfrog_ui::pdf_select::{line_rects, words_in_rect};
use studyfrog_ui::pdf_types::{PdfMsg, Side};

mod a_note_is_removed_only_after_the_delete_is_confirmed;
mod viewer;
#[allow(unused_imports)]
use a_note_is_removed_only_after_the_delete_is_confirmed::*;

use viewer::*;
