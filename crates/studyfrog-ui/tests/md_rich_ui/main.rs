#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Tables, underline, colour and the table of contents in the preview and in the cards of a run
//! (TASK-0197, 0215, 0216).

use studyfrog_ui::msg::MsgRehearsal;
#[path = "../common/mod.rs"]
mod common;
use common::views::{assert_all_named, harness, running_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::run::RunMode;
use studyfrog_core::uid::Uid;
use studyfrog_md::hue::HUES;
use studyfrog_service::content::ItemContent;
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::theme::{Look, palette_with};
use studyfrog_ui::theme_hue::hue_color;

mod alphabetical_lists_render_with_markers;
mod luminance;

use luminance::*;
