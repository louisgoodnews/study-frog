#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Rearranging a PDF into a new file from the viewer.

use studyfrog_ui::effect::EffectVault;
#[path = "../common/mod.rs"]
mod common;
#[path = "../../../studyfrog-pdf/tests/common/mod.rs"]
mod pdfmake;
use common::{run_to_idle, temp_dir};
use std::fs;
use std::sync::Arc;
use studyfrog_pdf::doc::pdf_info;
use studyfrog_pdf::text::pdf_page_text;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, worker_new};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::pdf_arrange_types::{ArrangeMsg, Prop};
use studyfrog_ui::pdf_types::PdfMsg;

mod another_pdf_is_appended_and_a_missing_file_dialog_is_reported;
mod viewer;
#[allow(unused_imports)]
use another_pdf_is_appended_and_a_missing_file_dialog_is_reported::*;

use viewer::*;
