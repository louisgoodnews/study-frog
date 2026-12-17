#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Adding, deleting and linking canvas nodes (STORY-0256): each completed edit is saved once through the executor, and
//! the layout reads back from `_canvas.toml` as it was saved.

use std::fs;
use std::path::{Path, PathBuf};
use studyfrog_graph::canvas::{
    CanvasEdge, CanvasEdgeDir, CanvasNode, CanvasNodeKind, empty_canvas_doc,
};
use studyfrog_service::session::open_vault;
use studyfrog_ui::canvas_types::{CanvasEffect, CanvasMsg, CanvasStatus};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, execute, worker_new};
use studyfrog_ui::exec_canvas::load_canvas;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::State;
use studyfrog_ui::update::update;

mod linking_two_nodes_saves_one_edge_and_cancelling_saves_nothing;
mod now_ns;
#[allow(unused_imports)]
use linking_two_nodes_saves_one_edge_and_cancelling_saves_nothing::*;
#[allow(unused_imports)]
use now_ns::*;
