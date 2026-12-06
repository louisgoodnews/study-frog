//! Helpers that create, add, find and remove the nodes, edges and frames of a canvas document.

use super::{CURRENT_CANVAS_VERSION, CanvasDoc, CanvasEdge, CanvasFrame, CanvasNode};

/// Returns an empty canvas document with the current schema version.
pub fn empty_canvas_doc() -> CanvasDoc {
    CanvasDoc {
        version: CURRENT_CANVAS_VERSION,
        nodes: Vec::new(),
        edges: Vec::new(),
        frames: Vec::new(),
    }
}

/// Creates a new canvas document with default settings.
pub fn new_canvas_doc() -> CanvasDoc {
    empty_canvas_doc()
}

/// Adds a node to the canvas document.
pub fn add_node(doc: &mut CanvasDoc, node: CanvasNode) {
    doc.nodes.push(node);
}

/// Adds an edge to the canvas document.
pub fn add_edge(doc: &mut CanvasDoc, edge: CanvasEdge) {
    doc.edges.push(edge);
}

/// Adds a frame to the canvas document.
pub fn add_frame(doc: &mut CanvasDoc, frame: CanvasFrame) {
    doc.frames.push(frame);
}

/// Finds a node by id.
pub fn find_node<'a>(doc: &'a CanvasDoc, id: &str) -> Option<&'a CanvasNode> {
    doc.nodes.iter().find(|n| n.id == id)
}

/// Removes a node by id and returns it, if found.
pub fn remove_node(doc: &mut CanvasDoc, id: &str) -> Option<CanvasNode> {
    let idx = doc.nodes.iter().position(|n| n.id == id)?;
    Some(doc.nodes.remove(idx))
}

/// Finds an edge by id.
pub fn find_edge<'a>(doc: &'a CanvasDoc, id: &str) -> Option<&'a CanvasEdge> {
    doc.edges.iter().find(|e| e.id == id)
}

/// Removes an edge by id and returns it, if found.
pub fn remove_edge(doc: &mut CanvasDoc, id: &str) -> Option<CanvasEdge> {
    let idx = doc.edges.iter().position(|e| e.id == id)?;
    Some(doc.edges.remove(idx))
}

/// Finds a frame by id.
pub fn find_frame<'a>(doc: &'a CanvasDoc, id: &str) -> Option<&'a CanvasFrame> {
    doc.frames.iter().find(|f| f.id == id)
}

/// Removes a frame by id and returns it, if found.
pub fn remove_frame(doc: &mut CanvasDoc, id: &str) -> Option<CanvasFrame> {
    let idx = doc.frames.iter().position(|f| f.id == id)?;
    Some(doc.frames.remove(idx))
}
