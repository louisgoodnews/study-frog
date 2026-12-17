use super::*;

#[test]
pub(super) fn the_board_shows_wip_counts_and_flags_a_column_over_its_limit() {
    let mut h = harness(board_model());
    h.run();
    assert!(h.query_by_label("Backlog 1").is_some());
    assert!(h.query_by_label("Doing 2/3").is_some());
    assert!(h.query_by_label("Over the WIP limit").is_none());

    let mut m = board_model();
    let b = m.state.kanban.board.as_mut().unwrap();
    b.columns[1].wip_limit = Some(1);
    let mut h = harness(m);
    h.run();
    assert!(h.query_by_label("Doing 2/1").is_some());
    assert!(h.query_by_label("Over the WIP limit").is_some());
}

#[test]
pub(super) fn board_buttons_send_the_same_commands_a_drag_would() {
    let mut h = harness(board_model());
    h.run();
    h.get_by_label("Push Read").click();
    h.run();
    h.get_by_label("Move Read down").click();
    h.run();
    h.get_by_label("Delete Write").click();
    h.run();
    h.get_by_label("Edit Write").click();
    h.run();
    let effects = &h.state().1;
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Planner(EffectPlanner::BoardCommand(_))))
    );
    assert!(
        h.state().0.state.kanban.edit.is_some(),
        "Edit opens the card editor"
    );
    assert!(h.query_by_label("Card notes").is_some());
}

#[test]
pub(super) fn both_new_screens_are_fully_named_for_assistive_technology() {
    let mut cal = calendar_model();
    apply(&mut cal, Msg::Plan(PlanMsg::New));
    let mut h = harness(cal);
    h.run();
    assert_all_named(&h, "calendar form");
    let mut plain = harness(calendar_model());
    plain.run();
    assert_all_named(&plain, "calendar");
    let mut board = board_model();
    apply(&mut board, Msg::Board(BoardMsg::Open(Uid(100))));
    let mut h = harness(board);
    h.run();
    assert_all_named(&h, "board with editor");
}
