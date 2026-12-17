#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Strokes written on a PDF page: drawn, undone, erased, kept beside the file and shown again after a
//! reopen at another zoom. The PDF bytes are compared by SHA-256 throughout.

use studyfrog_ui::effect::EffectVault;
#[path = "../common/mod.rs"]
mod common;
#[path = "../../../studyfrog-pdf/tests/common/mod.rs"]
mod pdfmake;
use common::{run_to_idle, temp_dir};
use sha2::{Digest, Sha256};
use std::fs;
use studyfrog_config::pdf_ink::{MAX_STROKES_PER_PAGE, parse_ink};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, worker_new};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::pdf_types::{PdfMsg, Zoom};
use studyfrog_ui::pdf_ui::ink_types::{InkMode, InkMsg};

mod a_stroke_drawn_at_one_zoom_is_painted_at_the_same_page_point_at_another_zoom;
mod viewer;
#[allow(unused_imports)]
use a_stroke_drawn_at_one_zoom_is_painted_at_the_same_page_point_at_another_zoom::*;

use viewer::*;
