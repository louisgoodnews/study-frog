#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The graph screen: pure update logic, the real-vault flow, and the real widgets.

use common::views::open_model;
use studyfrog_core::plan::ItemKind;
use studyfrog_core::uid::Uid;
use studyfrog_store::overview::{GraphNode, LinkGraph};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::effect::EffectEditor;
use studyfrog_ui::graph::{MAX_STEPS, ZOOM_RANGE};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::msg::MsgGraph;
use studyfrog_ui::msg::MsgVault;
use studyfrog_ui::state::Screen;
#[path = "../common/mod.rs"]
mod common;

mod a_refresh_keeps_known_positions_and_ignores_an_identical_graph;
mod chain;
#[allow(unused_imports)]
use a_refresh_keeps_known_positions_and_ignores_an_identical_graph::*;

use chain::*;
