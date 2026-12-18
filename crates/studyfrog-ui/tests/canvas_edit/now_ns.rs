use super::*;

pub(super) const NOW_NS: i64 = 1_800_000_000_000_000_000;

pub(super) fn scratch(label: &str) -> PathBuf {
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

pub(super) fn worker_on(root: &Path) -> Worker {
    let mut w = worker_new(None);
    w.session = Some(open_vault(root.to_str().unwrap()).unwrap().0);
    w
}

pub(super) fn node(id: &str, x: f64) -> CanvasNode {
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
pub(super) fn open_with(doc: studyfrog_graph::canvas::CanvasDoc) -> State {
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
pub(super) fn send(state: State, msg: CanvasMsg) -> (State, Vec<Effect>) {
    update(state, Msg::Canvas(msg))
}

/// Run each save effect through the executor and feed the result back, as the app does.
pub(super) fn perform(mut state: State, w: &mut Worker, effects: Vec<Effect>) -> State {
    for effect in effects {
        for msg in execute(w, effect, NOW_NS) {
            state = update(state, msg).0;
        }
    }
    state
}

pub(super) fn saves(effects: &[Effect]) -> usize {
    effects
        .iter()
        .filter(|e| matches!(e, Effect::Canvas(CanvasEffect::Save { .. })))
        .count()
}

#[test]
pub(super) fn adding_a_note_saves_once_and_reads_back_after_a_reopen() {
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
pub(super) fn deleting_the_selected_node_removes_its_links_and_saves_once() {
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
