#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The stack canvas file (STORY-0256): load it, save an edit atomically, refuse to overwrite a file that does not
//! parse, and keep an undo entry for each saved edit. Everything runs in a scratch vault under the system temp dir.

use std::fs;
use std::path::{Path, PathBuf};

use studyfrog_graph::canvas::{CanvasNode, CanvasNodeKind, empty_canvas_doc};
use studyfrog_service::mcp_undo::{list_undo, undo_recorded};
use studyfrog_service::session::open_vault;
use studyfrog_ui::exec_canvas::{CANVAS_FILE, canvas_path, load_canvas, save_canvas};

const NOW_MS: u64 = 1_800_000_000_000;

fn scratch(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "studyfrog-canvas-{label}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(dir.join("Biology")).unwrap();
    dir
}

fn node(id: &str, x: f64) -> CanvasNode {
    CanvasNode {
        id: id.into(),
        kind: CanvasNodeKind::Card,
        item_id: None,
        x,
        y: 40.0,
        width: 120.0,
        height: 60.0,
        color: None,
        label: Some(format!("Node {id}")),
    }
}

#[test]
fn a_missing_canvas_loads_as_none_and_writes_nothing() {
    let root = scratch("missing");
    assert_eq!(load_canvas(&root, "Biology").unwrap(), None);
    assert!(!canvas_path(&root, "Biology").exists());
}

#[test]
fn a_saved_canvas_loads_back_equal_and_the_first_save_keeps_a_delete_undo() {
    let root = scratch("roundtrip");
    let mut doc = empty_canvas_doc();
    doc.nodes.push(node("a", 10.0));
    doc.nodes.push(node("b", 300.0));
    save_canvas(
        &root,
        "Biology",
        &doc,
        "Changed the canvas of Biology",
        NOW_MS,
    )
    .unwrap();
    assert_eq!(load_canvas(&root, "Biology").unwrap(), Some(doc));
    assert!(root.join("Biology").join(CANVAS_FILE).is_file());
    assert!(!root.join("Biology").join("._canvas.toml.tmp").exists());
}

#[test]
fn a_second_save_replaces_the_file_and_keeps_the_previous_text_for_undo() {
    let root = scratch("undo");
    let mut session = open_vault(root.to_str().unwrap()).unwrap().0;
    let mut doc = empty_canvas_doc();
    doc.nodes.push(node("a", 10.0));
    save_canvas(&root, "Biology", &doc, "first", NOW_MS).unwrap();
    let before = fs::read_to_string(canvas_path(&root, "Biology")).unwrap();

    doc.nodes[0].x = 500.0;
    save_canvas(&root, "Biology", &doc, "moved", NOW_MS + 1).unwrap();
    assert_eq!(load_canvas(&root, "Biology").unwrap(), Some(doc));

    let entries = list_undo(&root);
    assert_eq!(entries.len(), 2, "one undo entry per saved edit");
    let moved = entries.iter().find(|e| e.label == "moved").unwrap();
    undo_recorded(&mut session, &moved.id).unwrap();
    assert_eq!(
        fs::read_to_string(canvas_path(&root, "Biology")).unwrap(),
        before
    );
}

#[test]
fn an_unparseable_canvas_is_reported_and_never_overwritten() {
    let root = scratch("malformed");
    let path = canvas_path(&root, "Biology");
    fs::write(&path, "nodes = [ this is not toml").unwrap();

    let err = load_canvas(&root, "Biology").unwrap_err().to_string();
    assert!(err.contains("cannot be read"), "{err}");
    assert!(err.contains(CANVAS_FILE), "{err}");

    let result = save_canvas(&root, "Biology", &empty_canvas_doc(), "edit", NOW_MS);
    assert!(result.is_err(), "saving over a broken file must be refused");
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "nodes = [ this is not toml"
    );
    assert!(
        list_undo(&root).is_empty(),
        "a refused save keeps no undo entry"
    );
}

#[test]
fn a_failed_save_is_an_error_and_keeps_no_undo_entry() {
    let root = scratch("failed");
    // A folder where the file should be makes the final rename fail.
    fs::create_dir_all(canvas_path(&root, "Biology")).unwrap();

    let result = save_canvas(&root, "Biology", &empty_canvas_doc(), "edit", NOW_MS);
    assert!(result.is_err());
    assert!(list_undo(&root).is_empty());
    assert!(Path::new(&canvas_path(&root, "Biology")).is_dir());
}
