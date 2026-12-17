use super::*;

#[test]
pub(super) fn editing_keeps_the_start_status_and_ticked_steps() {
    let existing = item(7, 25);
    let (s, _) = send(
        loaded(vec![existing.clone()]),
        HomeworkMsg::EditItem(Uid(7)),
    );
    let form = s.planner.homework_ui.form.clone().unwrap();
    assert_eq!(form.existing, Some(Uid(7)));
    assert_eq!(form.checklist, "Read\nDraft");
    let (s, _) = send(
        s,
        HomeworkMsg::Edit(HomeworkEdit::Checklist("Read\n\n  Draft\nPolish".into())),
    );
    let (_, fx) = send(s, HomeworkMsg::Save);
    let [Effect::Homework(HomeworkEffect::Save { existing: id, item })] = fx.as_slice() else {
        panic!("expected a save effect");
    };
    assert_eq!(*id, Some(Uid(7)));
    assert_eq!(item.checklist.len(), 3, "blank lines are dropped");
    assert!(
        item.checklist[0].done,
        "an unchanged ticked step stays ticked"
    );
    assert!(!item.checklist[1].done);
    assert_eq!(item.status, HomeworkStatus::NotStarted);
}

#[test]
pub(super) fn a_saved_item_closes_the_dialog_and_refreshes_the_list() {
    let (s, _) = send(loaded(Vec::new()), HomeworkMsg::New);
    let (s, _) = send(s, HomeworkMsg::Saved(Ok((vec![item(1, 24)], clock()))));
    assert!(s.planner.homework_ui.form.is_none());
    assert_eq!(s.planner.homework.len(), 1);
    assert!(s.planner.homework_ui.error.is_none());
}

#[test]
pub(super) fn a_refused_save_keeps_the_dialog_open_with_the_reason() {
    let (s, _) = send(loaded(Vec::new()), HomeworkMsg::New);
    let (s, _) = send(
        s,
        HomeworkMsg::Saved(Err("the title must be one non-empty line".into())),
    );
    assert!(s.planner.homework_ui.form.is_some());
    assert!(
        s.planner
            .homework_ui
            .error
            .clone()
            .unwrap()
            .contains("title")
    );
}

#[test]
pub(super) fn advancing_and_ticking_ask_the_worker_and_keep_the_dialog_as_it_is() {
    let s = loaded(vec![item(3, 25)]);
    let (_, fx) = send(s.clone(), HomeworkMsg::Advance(Uid(3)));
    assert_eq!(fx, vec![Effect::Homework(HomeworkEffect::Advance(Uid(3)))]);
    let (_, fx) = send(s.clone(), HomeworkMsg::ToggleStep(Uid(3), 1));
    assert_eq!(
        fx,
        vec![Effect::Homework(HomeworkEffect::ToggleStep(Uid(3), 1))]
    );
    let (s, _) = send(s, HomeworkMsg::Changed(Ok((vec![item(3, 25)], clock()))));
    assert_eq!(s.planner.homework.len(), 1);
}

#[test]
pub(super) fn tabs_are_remembered_and_the_dialog_closes_on_request() {
    let (s, _) = send(State::default(), HomeworkMsg::Tab(HomeworkTab::Overdue));
    assert_eq!(s.planner.homework_ui.tab, HomeworkTab::Overdue);
    let (s, _) = send(s, HomeworkMsg::New);
    let (s, _) = send(s, HomeworkMsg::Close);
    assert!(s.planner.homework_ui.form.is_none());
}

#[test]
pub(super) fn to_item_trims_the_title_and_checks_the_date_and_time() {
    let mut f = form_of(&item(9, 26));
    f.title = "  Problem set  ".into();
    let ok = to_item(&f, Uid(9)).unwrap();
    assert_eq!(ok.title, "Problem set");
    assert_eq!(ok.due.date, day(26));
    f.due_time = "18:30".into();
    assert_eq!(to_item(&f, Uid(9)).unwrap().due.minute, 18 * 60 + 30);
}

#[test]
pub(super) fn the_subject_filter_is_kept_when_the_tab_changes() {
    let (s, _) = send(State::default(), HomeworkMsg::Subject(Some(Uid(5))));
    assert_eq!(s.planner.homework_ui.subject, Some(Uid(5)));
    let (s, _) = send(s, HomeworkMsg::Tab(HomeworkTab::Overdue));
    assert_eq!(s.planner.homework_ui.tab, HomeworkTab::Overdue);
    assert_eq!(
        s.planner.homework_ui.subject,
        Some(Uid(5)),
        "tab change keeps the subject"
    );
    let (s, _) = send(s, HomeworkMsg::Subject(None));
    assert_eq!(s.planner.homework_ui.subject, None);
}

#[test]
pub(super) fn the_subject_filter_narrows_the_tab_list_to_that_stack() {
    use studyfrog_calendar::homework_query::{planner_order, tab_filter};
    let mut mine = item(1, 22);
    mine.course = Some(Uid(5));
    let other = item(2, 22);
    let items = [mine, other];
    let filter = tab_filter(HomeworkTab::All, Some(Uid(5)));
    let shown: Vec<Uid> = planner_order(&items, &filter, clock())
        .iter()
        .map(|i| i.id)
        .collect();
    assert_eq!(shown, [Uid(1)]);
}
