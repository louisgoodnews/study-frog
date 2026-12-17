use super::*;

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
