//! Edits to the open canvas document (STORY-0256): add a note, delete the selected node, and link two nodes. Each
//! function changes the canvas only when the edit is complete, and reports that, so the caller saves once per edit.

use studyfrog_graph::canvas::{CanvasEdge, CanvasEdgeDir, CanvasNode, CanvasNodeKind};

use crate::view::help::tr;

use super::types::{CanvasMsg, CanvasState, CanvasStatus};

/// Width of a note box on the canvas.
const NOTE_WIDTH: f64 = 160.0;
/// Height of a note box on the canvas.
const NOTE_HEIGHT: f64 = 80.0;

/// Whether `msg` is one of the edit messages handled by [`apply`].
pub fn is_edit_msg(msg: &CanvasMsg) -> bool {
    matches!(
        msg,
        CanvasMsg::AddNote
            | CanvasMsg::RemoveSelected
            | CanvasMsg::LinkStart
            | CanvasMsg::LinkTo(_)
    )
}

/// Apply an edit message. Returns `true` when the document changed and must be saved; a mode change (starting a
/// link) returns `false`.
pub fn apply(canvas: &mut CanvasState, msg: &CanvasMsg) -> bool {
    match msg {
        CanvasMsg::AddNote => add_note(canvas),
        CanvasMsg::RemoveSelected => remove_selected(canvas),
        CanvasMsg::LinkStart => {
            link_start(canvas);
            false
        }
        CanvasMsg::LinkTo(target) => link_to(canvas, target.clone()),
        _ => false,
    }
}

/// Tells whether the canvas has loaded and can be edited.
fn is_ready(canvas: &CanvasState) -> bool {
    canvas.status == CanvasStatus::Ready
}

/// The first `prefix-n` (counting from 1) that `taken` does not reject.
fn fresh_id(taken: impl Fn(&str) -> bool, prefix: &str) -> String {
    (1..)
        .map(|n| format!("{prefix}-{n}"))
        .find(|id| !taken(id))
        .unwrap_or_default()
}

/// Adds a note centred on the view, and selects it.
fn add_note(canvas: &mut CanvasState) -> bool {
    if !is_ready(canvas) {
        return false;
    }
    let id = fresh_id(|c| canvas.doc.nodes.iter().any(|n| n.id == c), "note");
    let (cx, cy) = (-canvas.transform.pan_x, -canvas.transform.pan_y);
    canvas.doc.nodes.push(CanvasNode {
        id: id.clone(),
        kind: CanvasNodeKind::Note,
        item_id: None,
        x: cx - NOTE_WIDTH / 2.0,
        y: cy - NOTE_HEIGHT / 2.0,
        width: NOTE_WIDTH,
        height: NOTE_HEIGHT,
        color: None,
        label: Some(tr("ui-editor-canvas-new-note-label")),
    });
    canvas.selected_node = Some(id);
    canvas.dirty = true;
    true
}

/// Deletes the selected node with every link that touches it.
fn remove_selected(canvas: &mut CanvasState) -> bool {
    let Some(id) = canvas.selected_node.clone() else {
        return false;
    };
    if !is_ready(canvas) {
        return false;
    }
    let before = canvas.doc.nodes.len();
    canvas.doc.nodes.retain(|n| n.id != id);
    if canvas.doc.nodes.len() == before {
        return false;
    }
    canvas.doc.edges.retain(|e| e.from != id && e.to != id);
    canvas.selected_node = None;
    canvas.hovered_node = None;
    if canvas.preview.as_ref().is_some_and(|p| p.node_id == id) {
        canvas.preview = None;
    }
    canvas.dirty = true;
    true
}

/// Starts drawing a link from the selected node, but only while the canvas is ready.
fn link_start(canvas: &mut CanvasState) {
    if is_ready(canvas) {
        canvas.link_from = canvas.selected_node.clone();
    }
}

/// Completes the link started by [`link_start`]. A link needs two different nodes and is not repeated.
fn link_to(canvas: &mut CanvasState, target: Option<String>) -> bool {
    let from = canvas.link_from.take();
    let (Some(from), Some(to)) = (from, target) else {
        return false;
    };
    let linkable = is_ready(canvas)
        && from != to
        && canvas.doc.nodes.iter().any(|n| n.id == to)
        && canvas.doc.nodes.iter().any(|n| n.id == from)
        && !canvas
            .doc
            .edges
            .iter()
            .any(|e| e.from == from && e.to == to);
    if !linkable {
        return false;
    }
    let id = fresh_id(|c| canvas.doc.edges.iter().any(|e| e.id == c), "link");
    canvas.doc.edges.push(CanvasEdge {
        id,
        from,
        to,
        label: None,
        direction: CanvasEdgeDir::Forward,
    });
    canvas.dirty = true;
    true
}
