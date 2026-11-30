//! FrogCanvas plain data types and coordinate transformation functions.
//!
//! Follows Invariant P1: zero inherent impl blocks; all logic in free functions.

use studyfrog_graph::canvas::CanvasDoc;

/// Minimum zoom factor allowed on canvas.
pub const MIN_ZOOM: f64 = 0.05;
/// Maximum zoom factor allowed on canvas.
pub const MAX_ZOOM: f64 = 20.0;

/// 2D affine canvas transform representing panning offset and scale zoom.
#[derive(Debug, Clone, PartialEq)]
pub struct CanvasTransform {
    /// Horizontal pan offset in canvas world units.
    pub pan_x: f64,
    /// Vertical pan offset in canvas world units.
    pub pan_y: f64,
    /// Scaling zoom factor clamped to `[MIN_ZOOM, MAX_ZOOM]`.
    pub zoom: f64,
}

impl Default for CanvasTransform {
    fn default() -> Self {
        default_canvas_transform()
    }
}

/// Active drag state for interactive node repositioning.
#[derive(Debug, Clone, PartialEq)]
pub struct DraggingState {
    /// Unique identifier of the node being dragged.
    pub node_id: String,
    /// Initial node horizontal coordinate at drag start.
    pub start_x: f64,
    /// Initial node vertical coordinate at drag start.
    pub start_y: f64,
}

/// Popover card preview state when inspecting a node referencing an item.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CardPreviewState {
    /// Node identifier displaying this preview.
    pub node_id: String,
    /// Vault item identifier (ULID).
    pub item_id: String,
    /// Title or prompt summary.
    pub title: String,
    /// Card body or preview content.
    pub content: String,
}

/// Whether the open canvas can be drawn and edited.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum CanvasStatus {
    /// The stack has no `_canvas.toml` yet; nothing is written until the user creates the canvas and edits it.
    Absent,
    /// The file exists but cannot be read or parsed; it is shown as this error and never overwritten.
    Unreadable(String),
    /// The canvas is loaded and can be edited.
    #[default]
    Ready,
}

/// Where a stack's canvas is, to be recorded in the undo list and saved.
#[derive(Debug, Clone, PartialEq)]
pub enum CanvasEffect {
    /// Open the canvas of the stack used last (`preferred`) if it is one of `stacks`, else the first stack with a
    /// canvas, else the first stack.
    Open {
        /// The stack folder used last, if any.
        preferred: Option<String>,
        /// Every stack folder of the vault, in order.
        stacks: Vec<String>,
    },
    /// Save the layout of `stack` after a completed edit.
    Save {
        /// The stack folder.
        stack: String,
        /// The layout to write.
        doc: CanvasDoc,
    },
}

/// Complete in-memory state of the 2D FrogCanvas view.
#[derive(Debug, Clone, PartialEq)]
pub struct CanvasState {
    /// Document holding spatial nodes, edges, and grouping frames.
    pub doc: CanvasDoc,
    /// Relative vault stack path where `_canvas.toml` is stored.
    pub stack_path: String,
    /// Whether the canvas exists and can be edited.
    pub status: CanvasStatus,
    /// Current viewport pan and zoom transformation.
    pub transform: CanvasTransform,
    /// Currently dragged node, if any.
    pub dragging: Option<DraggingState>,
    /// Identifier of the currently selected node.
    pub selected_node: Option<String>,
    /// Identifier of the currently hovered node.
    pub hovered_node: Option<String>,
    /// Active card preview popover, if open.
    pub preview: Option<CardPreviewState>,
    /// Whether unpersisted spatial modifications have occurred.
    pub dirty: bool,
    /// The node a link starts from, while the user is choosing the node to link to.
    pub link_from: Option<String>,
}

impl Default for CanvasState {
    fn default() -> Self {
        new_canvas_state(CanvasDoc::default(), String::new())
    }
}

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
