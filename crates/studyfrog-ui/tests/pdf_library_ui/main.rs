#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! PDFs in the library, on the home page, in links and in the create dialog.

use studyfrog_ui::effect::EffectVault;
use studyfrog_ui::msg::MsgBrowse;
use studyfrog_ui::msg::MsgEditor;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
#[path = "../../../studyfrog-pdf/tests/common/mod.rs"]
mod pdfmake;
use common::{NOW_NS, run_to_idle, temp_dir};
use egui_kittest::kittest::Queryable;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, worker_new};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::pdf_library_types::LibraryMsg;
use studyfrog_ui::pdf_types::PdfMsg;
use studyfrog_ui::state::{Screen, Selection};

mod markdown_links_to_pdf_pages_are_recognised_and_web_links_are_not;
mod picked;
#[allow(unused_imports)]
use markdown_links_to_pdf_pages_are_recognised_and_web_links_are_not::*;

use picked::*;
