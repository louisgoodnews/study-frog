use super::*;

pub(super) fn session() -> Session {
    Session {
        id: Uid(7),
        title: "French drills".into(),
        stack: Some(Uid(1)),
        start: LocalTime {
            date: date_new(2026, 10, 12).unwrap(),
            minute: 9 * 60,
        },
        duration_min: 30,
        repeat: Repeat::Never,
        ends: Ends::Forever,
        cancelled: Vec::new(),
        notes: String::new(),
        kind: Default::default(),
        reminders: Vec::new(),
    }
}

pub(super) fn calendar_model() -> Model {
    let mut m = open_model();
    m.state.screen = Screen::Calendar;
    let today = date_new(2026, 10, 12).unwrap();
    apply(
        &mut m,
        Msg::Plan(PlanMsg::Loaded(Ok((vec![session()], today)))),
    );
    m
}

pub(super) fn review_model() -> Model {
    let mut m = open_model();
    m.state.screen = Screen::Calendar;
    let today = date_new(2026, 10, 12).unwrap();
    apply(&mut m, Msg::Plan(PlanMsg::Loaded(Ok((Vec::new(), today)))));
    let entry = PlanEntry {
        stack: Some(Uid(1)),
        day: date_to_days(today) + 3,
        items: (0..4).map(|i| Uid(10 + i)).collect(),
        stack_size: 10,
    };
    apply(
        &mut m,
        Msg::Plan(PlanMsg::Reviews(ReviewMsg::Loaded(Ok(vec![entry])))),
    );
    apply(
        &mut m,
        Msg::Plan(PlanMsg::Select(date_new(2026, 10, 15).unwrap())),
    );
    m
}

pub(super) fn cards(n: usize) -> Vec<(String, String)> {
    (0..n)
        .map(|i| (format!("front {i}"), format!("back {i}")))
        .collect()
}

pub(super) fn memory(state: &studyfrog_ui::state::State) -> &MemoryUi {
    state.rehearse.memory.as_ref().expect("a memory game")
}

#[test]
pub(super) fn a_session_starts_a_memory_game_with_its_stack() {
    let mut m = calendar_model();
    let fx = apply(&mut m, Msg::Plan(PlanMsg::Memory(Uid(1))));
    assert_eq!(m.state.screen, Screen::Rehearse);
    assert_eq!(m.state.browser.selection, Selection::Stack("french".into()));
    assert!(memory(&m.state).loading);
    assert!(
        fx.contains(&Effect::Browse(EffectBrowse::MemoryDeck(Some(
            "french".into()
        )))),
        "{fx:?}"
    );
}

#[test]
pub(super) fn the_memory_game_is_offered_on_a_session_row() {
    let m = calendar_model();
    let mut h = harness(m);
    h.run_steps(3);
    h.get_by_label("Memory game for French drills").click();
    h.run_steps(3);
    let s = &h.state().0.state;
    assert_eq!(s.screen, Screen::Rehearse);
    assert!(memory(s).loading);
}

#[test]
pub(super) fn the_memory_game_is_offered_on_a_planned_review_row() {
    let m = review_model();
    let mut h = harness(m);
    h.run_steps(3);
    h.get_by_label("Memory game for French").click();
    h.run_steps(3);
    let s = &h.state().0.state;
    assert_eq!(s.screen, Screen::Rehearse);
    assert_eq!(s.browser.selection, Selection::Stack("french".into()));
    assert!(memory(s).loading);
}

#[test]
pub(super) fn a_memory_game_takes_the_page_over_an_open_run() {
    let mut m = running_model(RunMode::Flip);
    assert!(m.state.rehearse.run.is_some());
    // The stack page's Memory game button: navigate to Rehearse, then start the game.
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Rehearse)));
    apply(&mut m, Msg::Memory(MemoryMsg::StartStack("french".into())));
    apply(&mut m, Msg::Memory(MemoryMsg::Loaded(Ok(cards(4)))));
    assert!(memory(&m.state).session.is_some());
    assert!(
        m.state.rehearse.run.is_some(),
        "the run waits, it is not ended"
    );

    let mut h = harness(m);
    h.run_steps(3);
    assert!(h.query_by_label("Close game").is_some(), "the board shows");
    assert!(h.query_by_label("Stop (Esc)").is_none(), "the run does not");
}

#[test]
pub(super) fn closing_the_memory_game_brings_the_open_run_back() {
    let mut m = running_model(RunMode::Flip);
    apply(&mut m, Msg::Memory(MemoryMsg::StartStack("french".into())));
    apply(&mut m, Msg::Memory(MemoryMsg::Loaded(Ok(cards(4)))));
    apply(&mut m, Msg::Memory(MemoryMsg::Close));
    let mut h = harness(m);
    h.run_steps(3);
    assert!(h.query_by_label("Stop (Esc)").is_some());
    assert!(h.query_by_label("Close game").is_none());
}
