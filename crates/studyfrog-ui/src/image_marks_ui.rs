//! Picture annotation editor state and coordinate helpers (EPIC-094 slice 4). Pure.

use eframe::egui::{Pos2, Rect, pos2};
use studyfrog_service::image_marks::{MAX_MARKS, MAX_TEXT_LEN, Mark, Point};

/// Active annotation drawing tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkTool {
    /// Axis-aligned rectangle outline.
    Box,
    /// Arrow from start to tip.
    Arrow,
    /// Text label placed at click point.
    Text,
}

/// Active state of the picture annotation overlay.
#[derive(Debug, Clone, PartialEq)]
pub struct AnnotateEdit {
    /// Vault-relative path of the picture being annotated.
    pub path: String,
    /// Currently selected mark tool.
    pub tool: MarkTool,
    /// Marks added so far.
    pub marks: Vec<Mark>,
    /// Start point of an in-progress drag in normalized coordinates (`0.0..=1.0`).
    pub draft_start: Option<Point>,
    /// Label text used when placing [`MarkTool::Text`] marks.
    pub label_text: String,
}

/// Creates a new annotation session for `path`.
pub fn new_annotate(path: String) -> AnnotateEdit {
    AnnotateEdit {
        path,
        tool: MarkTool::Box,
        marks: Vec::new(),
        draft_start: None,
        label_text: String::new(),
    }
}

/// Converts a screen point `p` inside `shown` into normalized `0.0..=1.0` coordinates.
pub fn to_normalized(p: Pos2, shown: Rect) -> Option<Point> {
    if shown.width() <= 0.0 || shown.height() <= 0.0 {
        return None;
    }
    Some(Point {
        x: ((p.x - shown.min.x) / shown.width()).clamp(0.0, 1.0),
        y: ((p.y - shown.min.y) / shown.height()).clamp(0.0, 1.0),
    })
}

/// Converts a normalized `0.0..=1.0` point back to screen coordinates inside `shown`.
pub fn to_screen(p: Point, shown: Rect) -> Pos2 {
    pos2(
        shown.min.x + p.x.clamp(0.0, 1.0) * shown.width(),
        shown.min.y + p.y.clamp(0.0, 1.0) * shown.height(),
    )
}

/// Returns `true` when another mark can still be added within [`MAX_MARKS`].
pub fn can_add_mark(edit: &AnnotateEdit) -> bool {
    edit.marks.len() < MAX_MARKS
}

/// Builds a `Box` or `Arrow` mark when the drag moved past a small threshold.
pub fn make_drag_mark(tool: MarkTool, from: Point, to: Point) -> Option<Mark> {
    if (from.x - to.x).abs() <= 0.005 && (from.y - to.y).abs() <= 0.005 {
        return None;
    }
    match tool {
        MarkTool::Box => Some(Mark::Box { from, to }),
        MarkTool::Arrow => Some(Mark::Arrow { from, to }),
        MarkTool::Text => None,
    }
}

/// Builds a `Text` mark when `text` is non-empty and within [`MAX_TEXT_LEN`].
pub fn make_text_mark(at: Point, text: &str) -> Option<Mark> {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.chars().count() > MAX_TEXT_LEN {
        return None;
    }
    Some(Mark::Text {
        at,
        text: trimmed.to_owned(),
    })
}
