use super::*;

#[test]
pub(super) fn the_needs_attention_card_lists_the_items_with_their_reasons_and_opens_one() {
    let mut m = home_model(3);
    m.state.home.as_mut().unwrap().attention = vec![studyfrog_service::attention::Attention {
        uid: Uid(33),
        title: "Subjonctif".into(),
        percent: 12,
        reasons: vec!["Familiarity 12 %".into(), "Exam in 5 day(s)".into()],
    }];
    let mut h = harness(m);
    h.run_steps(4);
    assert!(h.query_by_label("Needs attention").is_some());
    assert!(h.query_by_label_contains("Exam in 5 day(s)").is_some());
    assert_all_named(&h, "home with attention");
    h.get_by_label("Subjonctif").click();
    h.run_steps(4);
    assert!(
        h.state()
            .1
            .contains(&Effect::Editor(EffectEditor::LoadDocument(Uid(33)))),
        "{:?}",
        h.state().1
    );

    let mut none = home_model(3);
    none.state.home.as_mut().unwrap().attention.clear();
    let mut h = harness(none);
    h.run_steps(4);
    assert!(
        h.query_by_label("Needs attention").is_none(),
        "no card when nothing needs it"
    );
}

pub(super) fn rect_of(
    h: &egui_kittest::Harness<'_, common::views::App>,
    label: &str,
) -> eframe::egui::Rect {
    let b = h
        .get_by_label(label)
        .accesskit_node()
        .bounding_box()
        .unwrap();
    eframe::egui::Rect::from_min_max(
        eframe::egui::pos2(b.x0 as f32, b.y0 as f32),
        eframe::egui::pos2(b.x1 as f32, b.y1 as f32),
    )
}

#[test]
pub(super) fn the_summary_figures_have_room_and_the_page_keeps_a_margin_from_the_sidebar() {
    let mut h = harness(home_model(3));
    h.run_steps(6);
    // The figures share one row under the headline; today's reviews are the ring's caption (STORY-0214).
    let (ready, streak, vault) = (
        rect_of(&h, "items ready for today"),
        rect_of(&h, "Streak"),
        rect_of(&h, "Items in your vault"),
    );
    assert!(
        streak.left() - ready.right() >= 30.0,
        "{ready:?} {streak:?}"
    );
    assert!(
        vault.left() - streak.right() >= 30.0,
        "{streak:?} {vault:?}"
    );
    assert!(h.query_by_label("Reviews today").is_some());
    let sidebar = rect_of(&h, "Items");
    let title = h
        .get_by_label_contains("Good morning")
        .accesskit_node()
        .bounding_box()
        .unwrap();
    assert!(
        title.x0 as f32 - sidebar.right() >= 16.0,
        "the page starts {} px after the sidebar button",
        title.x0 as f32 - sidebar.right()
    );
}

#[test]
pub(super) fn a_streak_of_one_day_reads_in_the_singular() {
    let mut s = summary(3);
    s.streak_days = 1;
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Home)));
    apply(&mut m, Msg::Home(HomeMsg::Loaded(Ok(Box::new(s)))));
    let mut h = harness(m);
    h.run();
    assert!(
        h.query_by_label("1 day").is_some(),
        "a one-day streak reads '1 day'"
    );
    assert!(h.query_by_label("1 days").is_none());
}
