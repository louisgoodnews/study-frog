//! Directed Bézier edge rendering, anchor minimization, arrowheads, and labels.
//!
//! Follows Invariant P1: zero inherent impl blocks; logic in free functions.

use eframe::egui::{Color32, Painter, Pos2, Rect, Stroke, Vec2, epaint::CubicBezierShape};
use studyfrog_graph::canvas::{CanvasEdge, CanvasEdgeDir};

mod anchorside;
mod draw_edge;

pub use anchorside::*;
pub use draw_edge::*;
