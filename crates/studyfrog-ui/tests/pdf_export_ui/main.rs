#![allow(clippy::unwrap_used, clippy::expect_used, clippy::cognitive_complexity)] // tests may panic on failure
//! Headless UI acceptance tests for TASK-0231: Export to PDF in the application.

use studyfrog_ui::msg::MsgBrowse;
use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::flow::{opened, send};
use common::views::{assert_all_named, harness};
use egui_kittest::kittest::Queryable;
use studyfrog_pdf::write::PageSize;
use studyfrog_service::pdf_export::ExportTarget;
use studyfrog_ui::modal::Modal;
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::pdf_export_types::{PdfExportMsg, PdfExportPreview, PreviewPage, margins_narrow};
use studyfrog_ui::pdf_types::PdfMsg;
use studyfrog_ui::state::{Screen, Selection};

mod export_msg;
mod pdf_export_dialog_options_preview_and_accessible_names;
#[allow(unused_imports)]
use pdf_export_dialog_options_preview_and_accessible_names::*;

use export_msg::*;
