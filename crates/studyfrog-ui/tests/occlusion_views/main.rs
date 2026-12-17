#![allow(clippy::unwrap_used, clippy::expect_used, clippy::disallowed_methods)] // tests may panic; they wait for the loader thread
//! The image occlusion editor on a card's page and the masked picture in a run, with real pictures (STORY-0109).

use studyfrog_ui::msg::MsgEditor;
use studyfrog_ui::msg::MsgRehearsal;
#[path = "../common/mod.rs"]
mod common;
use common::runs::act;
use common::views::{harness, info, open_model, running_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::run::RunMode;
use studyfrog_core::uid::Uid;
use studyfrog_md::occlusion::{Mask, OcclusionMode};
use studyfrog_rehearsal::input::Action;
use studyfrog_service::content::ItemContent;
use studyfrog_service::content_occlusion::OcclusionView;
use studyfrog_service::document::LoadedDoc;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;

mod a_card_with_a_picture_becomes_an_occlusion_card_and_a_drag_draws_a_mask;
mod occluded_run;
mod root;
#[allow(unused_imports)]
use a_card_with_a_picture_becomes_an_occlusion_card_and_a_drag_draws_a_mask::*;
#[allow(unused_imports)]
use occluded_run::*;

use root::*;
