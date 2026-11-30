#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Adding, deleting and linking canvas nodes (STORY-0256): each completed edit is saved once through the executor, and
//! the layout reads back from `_canvas.toml` as it was saved.

use std::fs;
use std::path::{Path, PathBuf};

use studyfrog_graph::canvas::{
    CanvasEdge, CanvasEdgeDir, CanvasNode, CanvasNodeKind, empty_canvas_doc,
};
use studyfrog_service::session::open_vault;
use studyfrog_ui::canvas_types::{CanvasEffect, CanvasMsg, CanvasStatus};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, execute, worker_new};
use studyfrog_ui::exec_canvas::load_canvas;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::State;
use studyfrog_ui::update::update;

const NOW_NS: i64 = 1_800_000_000_000_000_000;

fn scratch(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "studyfrog-canvas-edit-{label}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(root.join("Biology")).unwrap();
    root
}

fn worker_on(root: &Path) -> Worker {
    let mut w = worker_new(None);
    w.session = Some(open_vault(root.to_str().unwrap()).unwrap().0);
    w
}

fn node(id: &str, x: f64) -> CanvasNode {
    CanvasNode {
        id: id.into(),
        kind: CanvasNodeKind::Note,
        item_id: None,
        x,
        y: 0.0,
        width: 100.0,
        height: 50.0,
        color: None,
        label: Some(format!("Node {id}")),
    }
}

/// A state with the Biology canvas loaded from `doc`, as if the screen had just opened it.
fn open_with(doc: studyfrog_graph::canvas::CanvasDoc) -> State {
    update(
        State::default(),
        Msg::Canvas(CanvasMsg::Loaded {
            stack: "Biology".into(),
            result: Ok(Some(doc)),
        }),
    )
    .0
}

/// Send one message; return the state and the effects it asked for.
fn send(state: State, msg: CanvasMsg) -> (State, Vec<Effect>) {
    update(state, Msg::Canvas(msg))
}

/// Run each save effect through the executor and feed the result back, as the app does.
fn perform(mut state: State, w: &mut Worker, effects: Vec<Effect>) -> State {
    for effect in effects {
        for msg in execute(w, effect, NOW_NS) {
            state = update(state, msg).0;
        }
    }
    state
}

fn saves(effects: &[Effect]) -> usize {
    effects
        .iter()
        .filter(|e| matches!(e, Effect::Canvas(CanvasEffect::Save { .. })))
        .count()
}

#[test]
fn adding_a_note_saves_once_and_reads_back_after_a_reopen() {
    let root = scratch("add");
    let mut w = worker_on(&root);
    let state = open_with(empty_canvas_doc());

    let (state, effects) = send(state, CanvasMsg::AddNote);
    assert_eq!(saves(&effects), 1, "one save for the added note");
    let state = perform(state, &mut w, effects);
    assert!(
        !state.canvas.as_ref().unwrap().dirty,
        "saved edits are clean"
    );

    let saved = load_canvas(&root, "Biology").unwrap().expect("a file");
    assert_eq!(saved.nodes.len(), 1);
    assert_eq!(saved.nodes[0].kind, CanvasNodeKind::Note);
    assert_eq!(saved.nodes[0].label.as_deref(), Some("New note"));
}

#[test]
fn deleting_the_selected_node_removes_its_links_and_saves_once() {
    let root = scratch("delete");
    let mut w = worker_on(&root);
    let mut doc = empty_canvas_doc();
    doc.nodes.push(node("a", 0.0));
    doc.nodes.push(node("b", 200.0));
    doc.edges.push(CanvasEdge {
        id: "link-1".into(),
        from: "a".into(),
        to: "b".into(),
        label: None,
        direction: CanvasEdgeDir::Forward,
    });
    let state = open_with(doc);

    let (state, _) = send(state, CanvasMsg::Select(Some("a".into())));
    let (state, effects) = send(state, CanvasMsg::RemoveSelected);
    assert_eq!(saves(&effects), 1);
    let state = perform(state, &mut w, effects);
    assert_eq!(state.canvas.as_ref().unwrap().selected_node, None);

    let saved = load_canvas(&root, "Biology").unwrap().expect("a file");
    let ids: Vec<&str> = saved.nodes.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["b"]);
    assert!(
        saved.edges.is_empty(),
        "the link to the deleted node goes too"
    );
}

#[test]
fn linking_two_nodes_saves_one_edge_and_cancelling_saves_nothing() {
    let root = scratch("link");
    let mut w = worker_on(&root);
    let mut doc = empty_canvas_doc();
    doc.nodes.push(node("a", 0.0));
    doc.nodes.push(node("b", 200.0));
    let state = open_with(doc);

    // Starting a link is a mode change: nothing is saved yet.
    let (state, _) = send(state, CanvasMsg::Select(Some("a".into())));
    let (state, effects) = send(state, CanvasMsg::LinkStart);
    assert!(effects.is_empty(), "starting a link saves nothing");
    assert_eq!(
        state.canvas.as_ref().unwrap().link_from.as_deref(),
        Some("a")
    );

    // A click on empty canvas cancels the link without saving.
    let (cancelled, effects) = send(state.clone(), CanvasMsg::LinkTo(None));
    assert!(effects.is_empty());
    assert_eq!(cancelled.canvas.as_ref().unwrap().link_from, None);

    // Clicking the target completes the link: one save, one edge from a to b.
    let (state, effects) = send(state, CanvasMsg::LinkTo(Some("b".into())));
    assert_eq!(saves(&effects), 1);
    let state = perform(state, &mut w, effects);
    assert_eq!(state.canvas.as_ref().unwrap().link_from, None);

    let saved = load_canvas(&root, "Biology").unwrap().expect("a file");
    assert_eq!(saved.edges.len(), 1);
    assert_eq!(saved.edges[0].from, "a");
    assert_eq!(saved.edges[0].to, "b");
}

#[test]
fn an_edit_on_a_canvas_that_cannot_be_edited_saves_nothing() {
    let state = update(
        State::default(),
        Msg::Canvas(CanvasMsg::Loaded {
            stack: "Biology".into(),
            result: Ok(None),
        }),
    )
    .0;
    assert_eq!(state.canvas.as_ref().unwrap().status, CanvasStatus::Absent);
    let (state, effects) = send(state, CanvasMsg::AddNote);
    assert!(effects.is_empty(), "an absent canvas is not edited");
    assert!(state.canvas.as_ref().unwrap().doc.nodes.is_empty());
}
