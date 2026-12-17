use super::*;

pub(super) const NOW_NS: i64 = 1_800_000_000_000_000_000;

pub(super) fn scratch(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "studyfrog-canvas-ui-{label}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(root.join("Biology")).unwrap();
    fs::create_dir_all(root.join("Maths")).unwrap();
    root
}

pub(super) fn worker_on(root: &Path) -> Worker {
    let mut w = worker_new(None);
    w.session = Some(open_vault(root.to_str().unwrap()).unwrap().0);
    w
}

pub(super) fn node(id: &str) -> CanvasNode {
    CanvasNode {
        id: id.into(),
        kind: CanvasNodeKind::Note,
        item_id: None,
        x: 20.0,
        y: 30.0,
        width: 100.0,
        height: 50.0,
        color: None,
        label: Some(format!("Note {id}")),
    }
}

pub(super) fn canvas_msgs(msgs: Vec<Msg>) -> Vec<CanvasMsg> {
    msgs.into_iter()
        .map(|m| match m {
            Msg::Canvas(c) => c,
            other => panic!("expected a canvas message, got {other:?}"),
        })
        .collect()
}

pub(super) fn open_effect(preferred: Option<&str>) -> Effect {
    Effect::Canvas(CanvasEffect::Open {
        preferred: preferred.map(str::to_owned),
        stacks: vec!["Biology".into(), "Maths".into()],
    })
}

/// Run one effect through the executor and feed its messages back into `update`.
pub(super) fn run(state: State, w: &mut Worker, effect: Effect) -> (State, Vec<Effect>) {
    let mut state = state;
    let mut more = Vec::new();
    for msg in canvas_msgs(execute(w, effect, NOW_NS)) {
        let (next, fx) = update(state, Msg::Canvas(msg));
        state = next;
        more.extend(fx);
    }
    (state, more)
}

pub(super) fn drag(state: State, id: &str, dx: f32) -> (State, Vec<Effect>) {
    let mut state = state;
    let mut effects = Vec::new();
    for msg in [
        CanvasMsg::DragStart(id.into()),
        CanvasMsg::DragDelta(dx, 0.0),
        CanvasMsg::DragEnd,
    ] {
        let (next, fx) = update(state, Msg::Canvas(msg));
        state = next;
        effects.extend(fx);
    }
    (state, effects)
}

#[test]
pub(super) fn a_stack_without_a_canvas_opens_absent_and_writes_nothing_until_an_edit() {
    let root = scratch("absent");
    let mut w = worker_on(&root);
    let (state, _) = run(State::default(), &mut w, open_effect(None));
    let canvas = state.canvas.as_ref().expect("a canvas is open");
    assert_eq!(canvas.status, CanvasStatus::Absent);
    assert_eq!(canvas.stack_path, "Biology", "no history: the first stack");
    assert!(!root.join("Biology").join("_canvas.toml").exists());

    let (state, _) = update(state, Msg::Canvas(CanvasMsg::Create));
    assert_eq!(state.canvas.as_ref().unwrap().status, CanvasStatus::Ready);
    assert!(!root.join("Biology").join("_canvas.toml").exists());
}

#[test]
pub(super) fn an_edit_saves_the_layout_once_per_drag_and_the_next_open_shows_it() {
    let root = scratch("edit");
    let mut w = worker_on(&root);
    let mut doc = empty_canvas_doc();
    doc.nodes.push(node("a"));
    let (state, _) = update(
        State::default(),
        Msg::Canvas(CanvasMsg::Loaded {
            stack: "Biology".into(),
            result: Ok(Some(doc.clone())),
        }),
    );
    let (state, _) = update(state, Msg::Canvas(CanvasMsg::SetDoc(doc)));

    let (state, effects) = drag(state, "a", 50.0);
    assert_eq!(
        effects.len(),
        1,
        "one save for the completed drag: {effects:?}"
    );

    let (state, after) = run(state, &mut w, effects[0].clone());
    assert!(after.is_empty());
    assert!(
        !state.canvas.as_ref().unwrap().dirty,
        "saved edits are clean"
    );
    assert!(state.chrome.notifications.is_empty());

    let (reopened, _) = run(State::default(), &mut w, open_effect(Some("Biology")));
    let loaded = &reopened.canvas.as_ref().unwrap().doc;
    assert_eq!(loaded.nodes[0].x, 70.0, "the moved position is on disk");
}
