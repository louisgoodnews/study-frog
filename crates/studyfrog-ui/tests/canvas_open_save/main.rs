#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Canvas screen opens a stack's `_canvas.toml`, saves a completed edit, and reports a failed save (STORY-0256).
//! The effects run through the app's executor against a scratch vault under the system temp dir.

use std::fs;
use std::path::{Path, PathBuf};
use studyfrog_graph::canvas::{CanvasNode, CanvasNodeKind, empty_canvas_doc};
use studyfrog_service::session::open_vault;
use studyfrog_ui::canvas_types::{CanvasEffect, CanvasMsg, CanvasStatus};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, execute, worker_new};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::{NoticeKind, State};
use studyfrog_ui::update::update;

mod an_unparseable_canvas_shows_its_error_and_is_never_overwritten;
mod now_ns;
#[allow(unused_imports)]
use an_unparseable_canvas_shows_its_error_and_is_never_overwritten::*;

use now_ns::*;
