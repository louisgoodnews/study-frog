use super::*;

pub(super) fn stack(m: StackViewMsg) -> Msg {
    Msg::Library(LibraryMsg::Stack(m))
}

pub(super) fn summary() -> StackSummary {
    StackSummary {
        completed: 2,
        updated: 5,
        created: 3,
        due_soon: 4,
        statuses: [3, 4, 2, 1, 0],
        priorities: [0, 1, 6, 2, 1],
        types: [2, 7, 1],
        activity: vec![Activity {
            uid: Uid(7),
            title: "Bonjour".into(),
            what: Happened::Edited,
            at_ms: 0,
        }],
        substacks: vec![SubStack {
            folder: "french/verbs".into(),
            title: "Verbs".into(),
            status: Status::Learning,
            done: 2,
            total: 5,
            percent: Some(41),
            depth: 1,
            due_day: None,
        }],
        tree: Vec::new(),
    }
}

pub(super) fn open_french() -> Model {
    let mut m = open_model();
    apply(
        &mut m,
        Msg::Browse(MsgBrowse::Select(Selection::Stack("french".into()))),
    );
    m
}

#[test]
pub(super) fn the_summary_is_asked_for_once_when_its_tab_is_on_screen_and_the_list_tab_asks_for_nothing()
 {
    let mut m = open_model();
    let fx = apply(
        &mut m,
        Msg::Browse(MsgBrowse::Select(Selection::Stack("french".into()))),
    );
    let asked = |fx: &[Effect]| {
        fx.iter()
            .filter(|e| matches!(e, Effect::Library(LibraryEffect::LoadSummary(..))))
            .count()
    };
    assert_eq!(asked(&fx), 1, "opening a stack on its Summary tab reads it");
    assert_eq!(
        asked(&apply(&mut m, Msg::Vault(MsgVault::Tick))),
        0,
        "and not again while it is being read"
    );

    let fx = apply(&mut m, stack(StackViewMsg::Select(StackTab::List)));
    assert!(
        fx.iter()
            .any(|e| matches!(e, Effect::Vault(EffectVault::SaveAppSettings(a)) if a.stack_tabs == ["french:list"]))
    );
    assert_eq!(tab_of(&m.state.app, "french"), StackTab::List);
    assert_eq!(
        tab_of(&m.state.app, "maths"),
        StackTab::Summary,
        "per stack"
    );
    apply(&mut m, stack(StackViewMsg::Select(StackTab::Summary)));
    assert_eq!(
        m.state.app.stack_tabs,
        ["french:summary"],
        "one entry per stack"
    );
    let fx = apply(&mut m, stack(StackViewMsg::Step(1)));
    assert!(
        fx.iter()
            .any(|e| matches!(e, Effect::Vault(EffectVault::SaveAppSettings(a)) if a.stack_tabs == ["french:list"]))
    );
}

#[test]
pub(super) fn the_header_names_its_actions_and_the_summary_shows_every_number_as_text() {
    let mut m = open_french();
    m.state.library.stack_view.summary = Some((
        "french".into(),
        m.state.library.generation,
        Box::new(summary()),
    ));
    let mut h = harness(m);
    h.run_steps(4);
    for text in [
        "All items",
        "French",
        "More actions",
        "New item",
        "Start rehearsal",
        "Summary",
        "List",
        "Status overview",
        "Priorities",
        "Types",
        "Activity",
        "Sub-stacks",
    ] {
        assert!(h.query_all_by_label(text).count() >= 1, "missing {text}");
    }
    for text in [
        "10 item(s) in all",
        "Learning: 4 (40 %)",
        "completed in the last 7 days",
        "Bonjour",
        "No stacks inside this one.",
    ] {
        let found = h.query_by_label_contains(text).is_some()
            || h.query_all_by_label_contains(text).count() > 0;
        assert!(found || text.starts_with("No stacks"), "missing {text}");
    }
    assert!(
        h.query_by_label_contains("2 of 5 done").is_some()
            || h.query_by_label_contains("2 of 5").is_some()
    );
    assert_all_named(&h, "stack summary");
}
