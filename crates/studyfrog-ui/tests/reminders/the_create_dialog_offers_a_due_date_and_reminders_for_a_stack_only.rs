use super::*;

#[test]
pub(super) fn the_create_dialog_offers_a_due_date_and_reminders_for_a_stack_only() {
    let mut m = open_model();
    apply(&mut m, Msg::Modal(ModalMsg::OpenCreateStack));
    let mut h = harness(m);
    h.run();
    assert!(h.query_by_label("Due date (optional)").is_some());
    assert!(
        h.query_by_label("1 day before").is_none(),
        "reminders wait for a date"
    );
    h.get_by_label("Due date (optional)").focus();
    h.get_by_label("Due date (optional)")
        .type_text("2027-03-01");
    h.run();
    h.get_by_label("1 week before").click();
    h.run();
    assert!(h.query_by_label("At the time").is_some());
    assert_all_named(&h, "create dialog with due date");
}

#[test]
pub(super) fn the_calendar_form_chooses_a_kind_and_reminders() {
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Calendar)));
    apply(
        &mut m,
        Msg::Plan(PlanMsg::Loaded(Ok((
            vec![],
            date_new(2026, 10, 12).unwrap(),
        )))),
    );
    apply(&mut m, Msg::Plan(PlanMsg::New));
    let mut h = harness(m);
    h.run();
    for text in [
        "study",
        "task",
        "appointment",
        "exam",
        "deadline",
        "Remind me",
        "15 minutes before",
    ] {
        assert!(h.query_by_label(text).is_some(), "missing {text}");
    }
    h.get_by_label("exam").click();
    h.run();
    h.get_by_label("1 day before").click();
    h.run();
    let form = h.state().0.state.planner.form.clone().unwrap();
    assert_eq!(form.kind, EventKind::Exam);
    assert_eq!(form.reminders, vec![15, 1440]);
    assert_all_named(&h, "calendar form");
}

#[test]
pub(super) fn the_date_picker_fills_the_due_date_and_pages_through_months() {
    let mut m = open_model();
    apply(&mut m, Msg::Modal(ModalMsg::OpenCreateStack));
    let mut h = harness(m);
    h.run_steps(8);
    assert!(
        h.query_by_label("2026-01-15").is_none(),
        "closed until asked for"
    );
    h.get_by_label("Pick date").click();
    h.run_steps(8);
    h.get_by_label("Later month").click();
    h.run_steps(8);
    assert!(
        h.query_by_label("2026-02-14").is_some(),
        "February is showing"
    );
    h.get_by_label("Earlier month").click();
    h.run_steps(8);
    h.get_by_label("2026-01-15").click();
    h.run_steps(8);
    let Some(Modal::Create(f)) = &h.state().0.state.modal else {
        panic!()
    };
    assert_eq!(f.due, "2026-01-15");
    assert!(
        h.query_by_label("2026-01-15").is_none(),
        "the picker closes after a choice"
    );
    assert!(
        h.query_by_label("1 day before").is_some(),
        "reminders appear once there is a date"
    );
}
