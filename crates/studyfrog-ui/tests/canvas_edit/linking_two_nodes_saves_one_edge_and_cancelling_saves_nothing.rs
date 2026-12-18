use super::*;

#[test]
pub(super) fn linking_two_nodes_saves_one_edge_and_cancelling_saves_nothing() {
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
pub(super) fn an_edit_on_a_canvas_that_cannot_be_edited_saves_nothing() {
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
