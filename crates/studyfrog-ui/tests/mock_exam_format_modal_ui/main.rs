#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Headless egui_kittest suite for the mock exam item format selection modal (STORY-0207).

use studyfrog_ui::msg::MsgVault;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, open_model};
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use studyfrog_rehearsal::exam_format::{
    ALL_EXAM_FORMATS, ExamItemFormat, MixMode, format_index, format_label,
};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::modal_types::Modal;
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::setup::mock_exam::format_modal::FormatModalMsg;
use studyfrog_ui::setup::mock_exam::{ExamSource, MockExamEffect, MockExamMsg, SlideChoice};
use studyfrog_ui::state::{Screen, Selection};

mod mock_exam_from_pdf_opens_format_modal_after_picking_slide;
mod setup_rehearse;
#[allow(unused_imports)]
use mock_exam_from_pdf_opens_format_modal_after_picking_slide::*;

use setup_rehearse::*;
