use super::*;

pub(super) fn day(d: u8) -> Date {
    Date {
        year: 2026,
        month: 11,
        day: d,
    }
}

pub(super) fn clock() -> LocalTime {
    LocalTime {
        date: day(21),
        minute: 12 * 60,
    }
}

pub(super) fn item(id: u128, due_day: u8) -> HomeworkItem {
    HomeworkItem {
        id: Uid(id),
        title: format!("Essay {id}"),
        course: None,
        start: None,
        due: LocalTime {
            date: day(due_day),
            minute: 18 * 60,
        },
        estimate_min: 90,
        priority: HomeworkPriority::High,
        status: HomeworkStatus::NotStarted,
        checklist: vec![
            ChecklistItem {
                text: "Read".into(),
                done: true,
            },
            ChecklistItem {
                text: "Draft".into(),
                done: false,
            },
        ],
        notes: String::new(),
    }
}

pub(super) fn send(state: State, m: HomeworkMsg) -> (State, Vec<Effect>) {
    update(state, Msg::Homework(m))
}

pub(super) fn loaded(items: Vec<HomeworkItem>) -> State {
    send(State::default(), HomeworkMsg::Changed(Ok((items, clock())))).0
}

#[test]
pub(super) fn a_new_form_starts_blank_and_due_at_the_end_of_today() {
    let f = new_form(day(21));
    assert_eq!(f.existing, None);
    assert_eq!(
        (f.due_date.as_str(), f.due_time.as_str()),
        ("2026-11-21", "23:59")
    );
    assert_eq!(f.estimate_min, 60);
    assert_eq!(f.priority, HomeworkPriority::Medium);
}

#[test]
pub(super) fn saving_a_new_item_asks_the_worker_for_it_without_an_id() {
    let (s, _) = send(loaded(Vec::new()), HomeworkMsg::New);
    assert!(s.planner.homework_ui.form.is_some());
    let (s, _) = send(
        s,
        HomeworkMsg::Edit(HomeworkEdit::Title("Lab report".into())),
    );
    let (s, fx) = send(s, HomeworkMsg::Save);
    let [Effect::Homework(HomeworkEffect::Save { existing, item })] = fx.as_slice() else {
        panic!("expected one save effect, got {fx:?}");
    };
    assert_eq!(*existing, None);
    assert_eq!(item.title, "Lab report");
    assert!(
        s.planner.homework_ui.form.is_some(),
        "the dialog stays open until the save succeeds"
    );
}

#[test]
pub(super) fn a_bad_due_date_or_time_is_refused_in_the_dialog() {
    let (s, _) = send(loaded(Vec::new()), HomeworkMsg::New);
    let (s, _) = send(
        s,
        HomeworkMsg::Edit(HomeworkEdit::DueDate("tomorrow".into())),
    );
    let (s, fx) = send(s, HomeworkMsg::Save);
    assert!(fx.is_empty());
    assert!(
        s.planner
            .homework_ui
            .error
            .clone()
            .unwrap()
            .contains("due date")
    );
    let (s, _) = send(
        s,
        HomeworkMsg::Edit(HomeworkEdit::DueDate("2026-11-30".into())),
    );
    let (s, _) = send(s, HomeworkMsg::Edit(HomeworkEdit::DueTime("25:00".into())));
    let (s, fx) = send(s, HomeworkMsg::Save);
    assert!(fx.is_empty());
    assert!(
        s.planner
            .homework_ui
            .error
            .clone()
            .unwrap()
            .contains("due time")
    );
}
