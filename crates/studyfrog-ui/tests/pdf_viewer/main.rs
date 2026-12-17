#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The PDF viewer end to end: the update, the worker with a real file, and the selection helpers.

use common::{NOW_NS, run_to_idle, temp_dir};
use std::fs;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::exec::{Worker, worker_new};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::pdf_types::{MAX_CACHED, PageKey, PdfMsg, Zoom};
use studyfrog_ui::state::Screen;
#[path = "../common/mod.rs"]
mod common;
#[path = "../../../studyfrog-pdf/tests/common/mod.rs"]
mod pdfmake;

mod open_with_pdf;
mod the_global_search_finds_pdf_pages_and_a_click_opens_them_at_that_page;
#[allow(unused_imports)]
use the_global_search_finds_pdf_pages_and_a_click_opens_them_at_that_page::*;

use open_with_pdf::*;
