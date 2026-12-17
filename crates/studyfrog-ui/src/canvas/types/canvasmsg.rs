use super::*;

/// User interactions and events for the canvas view.
#[derive(Debug, Clone, PartialEq)]
pub enum CanvasMsg {
    /// Pan canvas viewport by screen delta pixels `(dx, dy)`.
    Pan(f32, f32),
    /// Multiply zoom factor by the given scale ratio.
    Zoom(f32),
    /// Smooth zoom centered at screen position `(sx, sy)`.
    ZoomAt {
        /// Zoom multiplication factor.
        factor: f32,
        /// Screen pixel center coordinates around which to zoom.
        center: (f32, f32),
    },
    /// Reset canvas viewport to default identity transform.
    ResetView,
    /// Start dragging the specified node.
    DragStart(String),
    /// Update position of currently dragged node by screen delta.
    DragDelta(f32, f32),
    /// Conclude dragging the active node.
    DragEnd,
    /// Select a node or clear selection.
    Select(Option<String>),
    /// Hover over a node or clear hover.
    Hover(Option<String>),
    /// Open the card preview popover for a node.
    OpenPreview(String),
    /// Dismiss the active card preview popover.
    ClosePreview,
    /// Replace the active canvas document.
    SetDoc(CanvasDoc),
    /// Add a note at the centre of the view and select it.
    AddNote,
    /// Delete the selected node and every link that touches it.
    RemoveSelected,
    /// Start a link from the selected node; the next node clicked is its target.
    LinkStart,
    /// Finish the link from `link_from` to the given node; `None` cancels it.
    LinkTo(Option<String>),
    /// Create the canvas of a stack that has none: an empty layout, written on the first edit.
    Create,
    /// The stack's canvas was read (`Ok(None)` when it has none, `Err` with the reason when it cannot be read).
    Loaded {
        /// The stack folder.
        stack: String,
        /// What was read.
        result: Result<Option<CanvasDoc>, String>,
    },
    /// A save finished.
    Saved {
        /// The stack folder.
        stack: String,
        /// Whether the layout was written.
        result: Result<(), String>,
    },
}

/// Constructs a default canvas transform with identity scale and zero pan.
pub fn default_canvas_transform() -> CanvasTransform {
    CanvasTransform {
        pan_x: 0.0,
        pan_y: 0.0,
        zoom: 1.0,
    }
}

/// Creates a new canvas state with given document and stack path.
pub fn new_canvas_state(doc: CanvasDoc, stack_path: String) -> CanvasState {
    CanvasState {
        doc,
        stack_path,
        status: CanvasStatus::Ready,
        transform: default_canvas_transform(),
        dragging: None,
        selected_node: None,
        hovered_node: None,
        preview: None,
        dirty: false,
        link_from: None,
    }
}

/// A canvas with no layout loaded, for a stack whose file is absent or unreadable (see [`CanvasStatus`]).
pub fn new_status_canvas(stack_path: String, status: CanvasStatus) -> CanvasState {
    CanvasState {
        status,
        ..new_canvas_state(CanvasDoc::default(), stack_path)
    }
}

/// Clamps zoom value into `[MIN_ZOOM, MAX_ZOOM]`, sanitizing NaN or non-finite values.
pub fn clamp_zoom(zoom: f64) -> f64 {
    if !zoom.is_finite() || zoom <= 0.0 {
        1.0
    } else {
        zoom.clamp(MIN_ZOOM, MAX_ZOOM)
    }
}

/// Transforms world coordinate `(wx, wy)` to screen pixel coordinate `(sx, sy)`.
pub fn world_to_screen(tx: &CanvasTransform, wx: f64, wy: f64, center: (f32, f32)) -> (f32, f32) {
    let sx = center.0 + ((wx + tx.pan_x) * tx.zoom) as f32;
    let sy = center.1 + ((wy + tx.pan_y) * tx.zoom) as f32;
    (sx, sy)
}

/// Transforms screen pixel coordinate `(sx, sy)` to world coordinate `(wx, wy)`.
pub fn screen_to_world(tx: &CanvasTransform, sx: f32, sy: f32, center: (f32, f32)) -> (f64, f64) {
    let z = if tx.zoom.abs() < 1e-6 { 1.0 } else { tx.zoom };
    let wx = ((sx - center.0) as f64 / z) - tx.pan_x;
    let wy = ((sy - center.1) as f64 / z) - tx.pan_y;
    (wx, wy)
}
