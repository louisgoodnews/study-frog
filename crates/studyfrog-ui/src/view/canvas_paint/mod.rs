//! Viewport culling with spatial quadtree and canvas element painters.
//!
//! Follows Invariant P1: zero inherent impl blocks; logic in free functions.

use std::collections::HashSet;
use eframe::egui::{Color32, FontId, Painter, Pos2, Rect as EguiRect, Stroke, Vec2};
use studyfrog_graph::canvas::{CanvasFrame, CanvasNode, CanvasNodeKind};
use studyfrog_graph::quadtree::{
    Quadtree, Rect as QuadRect, insert, new_quadtree, new_rect, new_spatial_item, query_range,
};
use crate::canvas_types::{CanvasTransform, world_to_screen};
use crate::theme::{Palette, tint};

mod build_node_quadtree;
mod paint_node;

pub use build_node_quadtree::*;
pub use paint_node::*;
