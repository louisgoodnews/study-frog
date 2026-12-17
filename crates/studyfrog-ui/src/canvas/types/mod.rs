//! FrogCanvas plain data types and coordinate transformation functions.
//!
//! Follows Invariant P1: zero inherent impl blocks; all logic in free functions.

use studyfrog_graph::canvas::CanvasDoc;

mod min_zoom;
mod canvasmsg;

pub use min_zoom::*;
pub use canvasmsg::*;
