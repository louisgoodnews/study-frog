#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Tests for FrogCanvas data model and TOML serialization.

#[path = "canvas/serialization.rs"]
mod serialization;

use studyfrog_graph::canvas::{
    CURRENT_CANVAS_VERSION, CanvasEdge, CanvasEdgeDir, CanvasFrame, CanvasNode, CanvasNodeKind,
    add_edge, add_frame, add_node, find_edge, find_frame, find_node, new_canvas_doc, remove_edge,
    remove_frame, remove_node,
};

#[test]
fn empty_doc_defaults() {
    let doc = new_canvas_doc();
    assert_eq!(doc.version, CURRENT_CANVAS_VERSION);
    assert!(doc.nodes.is_empty());
    assert!(doc.edges.is_empty());
    assert!(doc.frames.is_empty());
}

#[test]
fn add_and_find_helpers() {
    let mut doc = new_canvas_doc();
    let node = CanvasNode {
        id: "n1".into(),
        kind: CanvasNodeKind::Card,
        item_id: Some("01ARZ3NDEKTSV4RRFFQ69G5FAV".into()),
        x: 10.0,
        y: 20.0,
        width: 100.0,
        height: 80.0,
        color: Some("#ff0000".into()),
        label: Some("Card 1".into()),
    };
    add_node(&mut doc, node.clone());
    assert_eq!(doc.nodes.len(), 1);
    assert_eq!(find_node(&doc, "n1"), Some(&node));
    assert_eq!(find_node(&doc, "missing"), None);

    let edge = CanvasEdge {
        id: "e1".into(),
        from: "n1".into(),
        to: "n2".into(),
        label: Some("relates".into()),
        direction: CanvasEdgeDir::Forward,
    };
    add_edge(&mut doc, edge.clone());
    assert_eq!(find_edge(&doc, "e1"), Some(&edge));

    let frame = CanvasFrame {
        id: "f1".into(),
        title: "Group 1".into(),
        x: 0.0,
        y: 0.0,
        width: 300.0,
        height: 300.0,
        color: None,
    };
    add_frame(&mut doc, frame.clone());
    assert_eq!(find_frame(&doc, "f1"), Some(&frame));
}

#[test]
fn remove_helpers() {
    let mut doc = new_canvas_doc();
    let node = CanvasNode {
        id: "n1".into(),
        kind: CanvasNodeKind::Card,
        item_id: None,
        x: 10.0,
        y: 20.0,
        width: 100.0,
        height: 80.0,
        color: None,
        label: None,
    };
    add_node(&mut doc, node.clone());
    let edge = CanvasEdge {
        id: "e1".into(),
        from: "n1".into(),
        to: "n2".into(),
        label: None,
        direction: CanvasEdgeDir::Forward,
    };
    add_edge(&mut doc, edge.clone());
    let frame = CanvasFrame {
        id: "f1".into(),
        title: "Group 1".into(),
        x: 0.0,
        y: 0.0,
        width: 300.0,
        height: 300.0,
        color: None,
    };
    add_frame(&mut doc, frame.clone());

    assert_eq!(remove_node(&mut doc, "n1"), Some(node));
    assert_eq!(find_node(&doc, "n1"), None);
    assert_eq!(remove_node(&mut doc, "n1"), None);

    assert_eq!(remove_edge(&mut doc, "e1"), Some(edge));
    assert_eq!(find_edge(&doc, "e1"), None);

    assert_eq!(remove_frame(&mut doc, "f1"), Some(frame));
    assert_eq!(find_frame(&doc, "f1"), None);
}
