use super::*;

pub(super) fn review(m: ReviewMsg) -> Msg {
    Msg::Plan(PlanMsg::Reviews(m))
}

pub(super) fn moved(to: i64) -> [Effect; 1] {
    let items = (10..14).map(Uid).collect();
    [Effect::Reviews(ReviewEffect::Move(Some(Uid(1)), items, to))]
}

pub(super) fn today() -> studyfrog_core::civil::Date {
    date_new(2026, 10, 12).unwrap()
}

pub(super) fn entry(day_offset: i64, n: u128) -> PlanEntry {
    PlanEntry {
        stack: Some(Uid(1)),
        day: date_to_days(today()) + day_offset,
        items: (0..n).map(|i| Uid(10 + i)).collect(),
        stack_size: 10,
    }
}

pub(super) fn model() -> Model {
    let mut m = open_model();
    m.state.screen = Screen::Calendar;
    apply(
        &mut m,
        Msg::Plan(PlanMsg::Loaded(Ok((Vec::new(), today())))),
    );
    apply(&mut m, review(ReviewMsg::Loaded(Ok(vec![entry(3, 4)]))));
    m
}

#[test]
pub(super) fn the_calendar_asks_for_the_grid_and_the_setting_turns_it_off() {
    let mut m = open_model();
    let fx = apply(
        &mut m,
        Msg::Plan(PlanMsg::Loaded(Ok((Vec::new(), today())))),
    );
    let from = date_to_days(today());
    let Some(Effect::Reviews(ReviewEffect::Load(a, b))) = fx
        .iter()
        .find(|e| matches!(e, Effect::Reviews(ReviewEffect::Load(..))))
    else {
        panic!("{fx:?}")
    };
    assert_eq!(
        *a, from,
        "overdue reviews show on today, so the past is not asked for"
    );
    assert!(*b > from + 20);
    let fx = apply(&mut m, Msg::Plan(PlanMsg::Month(1)));
    assert!(
        fx.iter()
            .any(|e| matches!(e, Effect::Reviews(ReviewEffect::Load(..))))
    );

    apply(&mut m, review(ReviewMsg::Loaded(Ok(vec![entry(3, 4)]))));
    let fx = apply(&mut m, review(ReviewMsg::Show(false)));
    assert!(fx.iter().any(
        |e| matches!(e, Effect::Vault(EffectVault::SaveAppSettings(s)) if s.calendar_reviews_off)
    ));
    assert!(m.state.planner.reviews.is_empty());
    assert!(
        !apply(&mut m, Msg::Plan(PlanMsg::Today))
            .iter()
            .any(|e| matches!(e, Effect::Reviews(ReviewEffect::Load(..))))
    );
}

#[test]
pub(super) fn dropping_an_entry_moves_its_items_and_the_past_is_refused() {
    let mut m = model();
    let day = date_to_days(today());
    let drop = |to| {
        review(ReviewMsg::Drop {
            stack: Some(Uid(1)),
            from: day + 3,
            to,
        })
    };
    let fx = apply(&mut m, drop(day + 5));
    assert_eq!(fx, moved(day + 5));
    assert!(
        apply(&mut m, drop(day + 3)).is_empty(),
        "the same day is nothing to do"
    );
    assert!(apply(&mut m, drop(day - 1)).is_empty());
    assert!(m.state.notice.as_ref().unwrap().text.contains("later day"));
}

#[test]
pub(super) fn a_typed_date_moves_a_result_shows_its_warning_and_undo_goes_back() {
    let mut m = model();
    let day = date_to_days(today());
    apply(&mut m, review(ReviewMsg::OpenMove(Some(Uid(1)), day + 3)));
    assert_eq!(m.state.planner.moving.as_ref().unwrap().text, "2026-10-15");
    apply(&mut m, review(ReviewMsg::MoveText("soon".into())));
    assert!(apply(&mut m, review(ReviewMsg::Confirm)).is_empty());
    apply(&mut m, review(ReviewMsg::MoveText("2026-10-20".into())));
    let fx = apply(&mut m, review(ReviewMsg::Confirm));
    assert_eq!(fx, moved(day + 8));

    let prior = Prior {
        stack: Uid(1),
        item: Uid(10),
        dues: Dues {
            fsrs: Some(5),
            sm2: None,
        },
    };
    let done = Moved {
        moved: 4,
        undo: vec![prior],
        warning: Some("That is after the exam or due date of French.".into()),
    };
    let fx = apply(&mut m, review(ReviewMsg::Moved(Ok(Box::new(done)))));
    assert!(
        fx.iter()
            .any(|e| matches!(e, Effect::Reviews(ReviewEffect::Load(..))))
    );
    let text = m.state.notice.as_ref().unwrap().text.clone();
    assert!(
        text.contains("4 item") && text.contains("after the exam"),
        "{text}"
    );
    assert!(m.state.planner.moving.is_none() && m.state.planner.undo.is_some());
    let fx = apply(&mut m, review(ReviewMsg::Undo));
    assert_eq!(fx, [Effect::Reviews(ReviewEffect::Undo(vec![prior]))]);
    assert!(m.state.planner.undo.is_none());
}
