#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Automated tests for split-screen PDF navigation and highlight overlay (EPIC-051).

#[path = "../common/mod.rs"]
mod common;
use std::f32::consts::PI;
use studyfrog_pdf::crop::PdfCropAnchor;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::pdf_split_ui::{clamp_page_index, close_split, open_crop, set_split_ratio};
use studyfrog_ui::pdf_types::{PdfEffect, PdfMsg};
use studyfrog_ui::state::State;
use studyfrog_ui::view::pdf_highlight::{anchor_to_points, highlight_alpha};

mod model_open_crop_and_close_split_messages;
mod split_view_state_initialization_and_active_toggle;
