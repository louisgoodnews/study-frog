//! FrogCanvas state update and manipulation logic.
//!
//! Follows Invariant P1: zero inherent impl blocks; all domain logic in free functions.

use crate::canvas::edit;
use crate::canvas::flow;
use crate::canvas_types::{
    CanvasMsg, CanvasState, CanvasStatus, CanvasTransform, DraggingState, clamp_zoom,
    screen_to_world,
};
use crate::effect::Effect;
use crate::state::State;

mod max_coord;
mod update_canvas;

pub use max_coord::*;
pub use update_canvas::*;
