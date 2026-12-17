use super::*;

pub(super) fn sample_entry(
    id: u128,
    date: Date,
    title: &str,
    stack: &str,
    perf: i64,
    focus: i64,
) -> StoredDiaryEntry {
    let mut ratings = BTreeMap::new();
    ratings.insert("performance".into(), RatingValue::Int(perf));
    ratings.insert("focus".into(), RatingValue::Int(focus));
    StoredDiaryEntry {
        uid: Uid(id),
        path: format!("diary/{}.md", title.to_lowercase().replace(' ', "-")),
        date,
        title: title.into(),
        study_minutes: Some(40),
        ratings,
        content: format!("Reflections on {title}"),
        mtime: 0,
        runs: Vec::new(),
        stacks: vec![stack.into()],
        items: Vec::new(),
        exams: Vec::new(),
        tags: vec!["test".into()],
    }
}

#[test]
pub(super) fn navigation_to_diary() {
    let mut m = open_model();
    let fx = apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Diary)));
    assert_eq!(m.state.screen, Screen::Diary);
    assert!(
        fx.iter()
            .any(|e| matches!(e, Effect::Diary(DiaryEffect::LoadEntries)))
    );

    let h = harness(m);
    assert_all_named(&h, "diary screen");
}

#[test]
pub(super) fn calendar_date_selection() {
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Diary)));
    apply(
        &mut m,
        Msg::Diary(DiaryMsg::SetViewMode(DiaryViewMode::MonthCalendar)),
    );
    assert_eq!(m.state.diary.view_mode, DiaryViewMode::MonthCalendar);

    let target_date = Date {
        year: 2026,
        month: 11,
        day: 20,
    };
    apply(&mut m, Msg::Diary(DiaryMsg::SelectDate(target_date)));
    assert_eq!(m.state.diary.selected_date, target_date);

    apply(&mut m, Msg::Diary(DiaryMsg::StepMonth(1)));
    assert_eq!(m.state.diary.selected_date.month, 12);
    apply(&mut m, Msg::Diary(DiaryMsg::StepMonth(-1)));
    assert_eq!(m.state.diary.selected_date.month, 11);

    let h = harness(m);
    assert_all_named(&h, "diary month calendar");
}

#[test]
pub(super) fn filtering_by_stack_and_rating() {
    let d1 = Date {
        year: 2026,
        month: 11,
        day: 1,
    };
    let d2 = Date {
        year: 2026,
        month: 11,
        day: 2,
    };
    let d3 = Date {
        year: 2026,
        month: 11,
        day: 3,
    };

    let e1 = sample_entry(1, d1, "Biochem review", "biochem/metabolism", 4, 5);
    let e2 = sample_entry(2, d2, "Anatomy lab", "anatomy/limbs", 2, 3);
    let e3 = sample_entry(3, d3, "Enzymes kinetics", "biochem/metabolism", 5, 2);

    let entries = vec![e1, e2, e3];

    // Filter by stack
    let biochem_only = filter_entries(&entries, "", Some("biochem"), None, None);
    assert_eq!(biochem_only.len(), 2);
    assert_eq!(biochem_only[0].uid, Uid(3));
    assert_eq!(biochem_only[1].uid, Uid(1));

    // Filter by rating score: performance >= 4
    let high_perf = filter_entries(&entries, "", None, Some("performance"), Some(4));
    assert_eq!(high_perf.len(), 2);

    // Filter by rating score: performance >= 5
    let max_perf = filter_entries(&entries, "", None, Some("performance"), Some(5));
    assert_eq!(max_perf.len(), 1);
    assert_eq!(max_perf[0].uid, Uid(3));

    // Combined filter
    let combined = filter_entries(
        &entries,
        "Enzymes",
        Some("biochem"),
        Some("performance"),
        Some(5),
    );
    assert_eq!(combined.len(), 1);
    assert_eq!(combined[0].uid, Uid(3));
}
