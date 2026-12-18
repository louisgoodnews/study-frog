use super::*;

#[test]
pub(super) fn the_report_is_read_only_for_a_saved_mode_and_only_when_asked() {
    let (state, _) = send(State::default(), LearnMsg::Open);
    let (unsaved, fx) = send(state.clone(), LearnMsg::ShowReport);
    assert!(
        fx.is_empty(),
        "nothing is read for a mode that is not saved"
    );
    assert!(editor(&unsaved).report.is_none());

    let mut saved = state;
    if let Some(Modal::LearnEditor(e)) = saved.modal.as_mut() {
        e.file = Some("quick-check.toml".into());
    }
    let (_, fx) = send(saved, LearnMsg::ShowReport);
    assert_eq!(
        fx,
        vec![Effect::Learn(LearnEffect::Report("quick-check".into()))]
    );
}

#[test]
pub(super) fn the_canvas_places_moves_selects_connects_and_deletes_steps() {
    let (mut state, _) = send(State::default(), LearnMsg::Open);
    // A click on empty canvas adds a step of the chosen kind at that place.
    state = send(state, LearnMsg::Kind(NodeKind::Start)).0;
    state = send(state, LearnMsg::PlaceAt(100.0, 50.0)).0;
    state = send(state, LearnMsg::Kind(NodeKind::Stop)).0;
    state = send(state, LearnMsg::PlaceAt(300.0, 50.0)).0;
    assert_eq!(editor(&state).graph.nodes.len(), 2);
    assert_eq!(editor(&state).layout.get("n1"), Some(&[100.0, 50.0]));

    // A drag moves a step by the drag's offset; a step with no saved place starts from its grid place.
    state = send(state, LearnMsg::MoveBy("n2".into(), 10.0, -5.0)).0;
    assert_eq!(editor(&state).layout.get("n2"), Some(&[310.0, 45.0]));

    // A click selects; Delete removes the selected step with its place.
    state = send(state, LearnMsg::ClickNode("n1".into())).0;
    assert_eq!(editor(&state).selected.as_deref(), Some("n1"));
    state = send(state, LearnMsg::DeleteSelected).0;
    assert_eq!(editor(&state).graph.nodes.len(), 1);
    assert!(!editor(&state).layout.contains_key("n1"));
    assert!(editor(&state).selected.is_none());
}

#[test]
pub(super) fn in_connect_mode_two_clicks_draw_a_wire_with_the_chosen_condition() {
    let (mut state, _) = send(State::default(), LearnMsg::Open);
    state = send(state, LearnMsg::Kind(NodeKind::Start)).0;
    state = send(state, LearnMsg::AddNode).0;
    state = send(state, LearnMsg::Kind(NodeKind::Present)).0;
    state = send(state, LearnMsg::AddNode).0;
    state = send(state, LearnMsg::ToggleConnect).0;
    // Placing is off while connecting: a click on empty canvas adds nothing.
    state = send(state, LearnMsg::PlaceAt(5.0, 5.0)).0;
    assert_eq!(editor(&state).graph.nodes.len(), 2);

    state = send(state, LearnMsg::ClickNode("n1".into())).0;
    state = send(state, LearnMsg::ClickNode("n2".into())).0;
    let e = editor(&state);
    assert_eq!(e.graph.edges.len(), 1);
    assert_eq!(
        (e.graph.edges[0].from.as_str(), e.graph.edges[0].to.as_str()),
        ("n1", "n2")
    );
    assert!(
        e.from.is_empty() && e.to.is_empty(),
        "ready for the next wire"
    );
}
