//! Interactive 2D spatial FrogCanvas view with pan, zoom, dragging, and culling.
//!
//! Follows Invariant P1: zero inherent impl blocks; logic in free functions.

use std::collections::HashMap;
use eframe::egui::{self, Pos2, Rect as EguiRect, Sense, Stroke, StrokeKind, Vec2};
use studyfrog_graph::quadtree::new_rect;
use crate::canvas_types::{CanvasMsg, CanvasState, CanvasStatus, screen_to_world, world_to_screen};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::style::{CARD_RADIUS, style_of};
use crate::theme::{palette_of, tint};
use crate::view::canvas_edge::draw_edge;
use crate::view::canvas_header;
use crate::view::canvas_paint::{
    build_node_quadtree, cull_visible_nodes, paint_frame, paint_grid, paint_node,
};
use crate::view::canvas_preview::draw_preview;
use crate::view::home_hero;

mod draw;
mod handle_input;

pub use draw::*;
pub(super) use handle_input::*;
