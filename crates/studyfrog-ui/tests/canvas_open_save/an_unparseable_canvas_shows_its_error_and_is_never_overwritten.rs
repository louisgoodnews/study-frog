use super::*;

#[test]
pub(super) fn an_unparseable_canvas_shows_its_error_and_is_never_overwritten() {
    let root = scratch("broken");
    let path = root.join("Biology").join("_canvas.toml");
    fs::write(&path, "not = [ toml").unwrap();
    let mut w = worker_on(&root);

    let (state, _) = run(State::default(), &mut w, open_effect(Some("Biology")));
    let canvas = state.canvas.as_ref().unwrap();
    let CanvasStatus::Unreadable(reason) = &canvas.status else {
        panic!("expected an unreadable canvas, got {:?}", canvas.status);
    };
    assert!(reason.contains("cannot be read"), "{reason}");

    let (state, _) = update(state, Msg::Canvas(CanvasMsg::Create));
    assert!(
        matches!(
            state.canvas.as_ref().unwrap().status,
            CanvasStatus::Unreadable(_)
        ),
        "create does not replace a canvas that is there"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "not = [ toml");
}

#[test]
pub(super) fn a_failed_save_is_reported_and_the_layout_is_kept() {
    let root = scratch("failed");
    // A folder where the file belongs makes the final rename fail.
    fs::create_dir_all(root.join("Biology").join("_canvas.toml")).unwrap();
    let mut w = worker_on(&root);
    let mut doc = empty_canvas_doc();
    doc.nodes.push(node("a"));
    let (state, _) = update(
        State::default(),
        Msg::Canvas(CanvasMsg::Loaded {
            stack: "Biology".into(),
            result: Ok(Some(doc)),
        }),
    );

    let (state, effects) = drag(state, "a", 25.0);
    let (state, _) = run(state, &mut w, effects[0].clone());

    let canvas = state.canvas.as_ref().unwrap();
    assert_eq!(canvas.doc.nodes[0].x, 45.0, "the moved node is kept");
    assert!(canvas.dirty, "the edit is still unsaved");
    let notice = state.chrome.notifications.last().expect("a notification");
    assert_eq!(notice.kind, NoticeKind::Error);
    assert!(
        notice.text.contains("could not be saved"),
        "{}",
        notice.text
    );
}
