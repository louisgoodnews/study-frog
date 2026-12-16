//! Touch gestures on the PDF page: pinch to zoom and one-finger pan (STORY-0265), and the touch
//! layout of the viewer's controls (DEC-0008).
//!
//! The maths is pure: `read` turns the egui input into a `Gesture`, and the free functions turn a
//! gesture into a zoom percentage and a scroll offset. The page view applies the result for the
//! frame, so the zoom and the scroll move together and the point under the fingers stays put.

use crate::pdf_types::ZOOM_STEPS;

mod gesture;
mod touch_layout;

pub use gesture::read;
pub(crate) use gesture::{TouchFrame, offset_key, scroll_offset, touch_frame, touch_latched};
pub use touch_layout::{active, add_wide, button, min_height, observe, scope};

/// The smallest and largest zoom, in percent (25 and 400, the existing range).
pub const ZOOM_MIN: u32 = ZOOM_STEPS[0];
/// The largest zoom in percent, the last of the existing zoom steps.
pub const ZOOM_MAX: u32 = ZOOM_STEPS[ZOOM_STEPS.len() - 1];

#[cfg(test)]
mod tests;
