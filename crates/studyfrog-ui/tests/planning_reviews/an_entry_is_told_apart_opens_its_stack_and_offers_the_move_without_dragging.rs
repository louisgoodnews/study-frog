use super::*;

#[test]
pub(super) fn an_entry_is_told_apart_opens_its_stack_and_offers_the_move_without_dragging() {
    let mut m = model();
    apply(
        &mut m,
        Msg::Plan(PlanMsg::Select(date_new(2026, 10, 15).unwrap())),
    );
    let mut h = harness(m);
    h.run_steps(3);
    assert_all_named(&h, "calendar with reviews");
    let name = "Planned reviews, French: 4 of 10 due";
    assert!(h.query_by_label(name).is_some());
    h.get_by_label("Move French reviews…").click();
    h.run_steps(3);
    assert!(h.state().0.state.planner.moving.is_some());
    assert!(
        h.query_by_label("Move reviews to").is_some() && h.query_by_label("Cancel move").is_some()
    );
    h.get_by_label("Cancel move").click();
    h.run_steps(3);
    assert!(h.state().0.state.planner.moving.is_none());
    h.get_by_label(name).click();
    h.run_steps(3);
    let s = &h.state().0.state;
    assert_eq!(s.screen, Screen::Library);
    assert_eq!(s.browser.selection, Selection::Stack("french".into()));
}

#[test]
pub(super) fn through_the_worker_a_drop_changes_the_due_date_only_and_undo_restores_it() {
    let (_vault, mut model, mut worker) = opened("review-move");
    let now_ms = common::NOW_NS / 1_000_000;
    let mem = |due: i64| StoredMem {
        state: MemState {
            stability: 9.0,
            difficulty: 4.0,
        },
        due: studyfrog_core::time::UnixMs(due),
        last_review: studyfrog_core::time::UnixMs(now_ms - 86_400_000),
    };
    let conn = &worker.session.as_ref().unwrap().conn;
    for id in [10, 11] {
        save_mem_state(conn, Uid(id), &mem(now_ms + 3 * 86_400_000)).unwrap();
    }
    send(
        &mut model,
        &mut worker,
        Msg::Vault(MsgVault::Navigate(Screen::Calendar)),
    );
    let p = &model.state.planner;
    let entry = p
        .reviews
        .iter()
        .find(|e| e.stack == Some(Uid(1)))
        .expect("an entry for French");
    assert_eq!((entry.items.len(), entry.stack_size), (2, 3));
    let (from, to) = (entry.day, entry.day + 4);

    send(
        &mut model,
        &mut worker,
        review(ReviewMsg::Drop {
            stack: Some(Uid(1)),
            from,
            to,
        }),
    );
    let conn = &worker.session.as_ref().unwrap().conn;
    let moved = load_mem_state(conn, Uid(10)).unwrap().unwrap();
    assert_eq!(
        moved.state,
        mem(0).state,
        "stability and difficulty are untouched"
    );
    assert!(moved.due.0 > now_ms + 6 * 86_400_000);
    assert!(
        model
            .state
            .planner
            .reviews
            .iter()
            .any(|e| e.day == to && e.items.len() == 2)
    );
    assert!(model.state.planner.undo.is_some());

    send(&mut model, &mut worker, review(ReviewMsg::Undo));
    let back = load_mem_state(&worker.session.as_ref().unwrap().conn, Uid(10))
        .unwrap()
        .unwrap();
    assert_eq!(back.due.0, now_ms + 3 * 86_400_000);
    assert!(model.state.planner.reviews.iter().any(|e| e.day == from));
}
