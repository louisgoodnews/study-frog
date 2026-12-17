use super::*;

#[test]
pub(super) fn stack_notebook_tabs_and_inline_due_date_editing() {
    let m = editing_stack();
    let mut h = harness(m);
    h.run_steps(2);

    for tab in ["Properties", "Schedule", "Relations"] {
        assert!(h.query_by_label(tab).is_some(), "missing stack tab {tab}");
    }
    assert!(
        h.query_by_label("Learning").is_none(),
        "Learning tab should not be for stacks"
    );

    h.get_by_label("Schedule").click();
    h.run_steps(2);
    assert!(h.query_by_label("No due date set").is_some());

    h.get_by_label("Set due in 1 week").click();
    h.run_steps(2);

    let saved_session = h
        .state()
        .1
        .iter()
        .find_map(|e| match e {
            Effect::Planner(EffectPlanner::SaveSession(s)) => Some(s.clone()),
            _ => None,
        })
        .expect("expected Effect::SaveSession when setting stack due date");

    assert_eq!(saved_session.kind, EventKind::Deadline);
    assert_eq!(saved_session.stack, Some(Uid(1)));

    apply(
        &mut h.state_mut().0,
        Msg::Plan(PlanMsg::Changed(Ok(vec![saved_session.clone()]))),
    );
    h.state_mut().1.clear();
    h.run_steps(2);

    assert!(h.query_by_label("Current due date:").is_some());
    assert!(h.query_by_label("Clear due date").is_some());
    assert!(h.query_by_label("Remind me:").is_some());

    h.get_by_label("Clear due date").click();
    h.run_steps(2);

    let deleted_id = h
        .state()
        .1
        .iter()
        .find_map(|e| match e {
            Effect::Planner(EffectPlanner::DeleteSession(id)) => Some(*id),
            _ => None,
        })
        .expect("expected Effect::DeleteSession when clearing stack due date");

    assert_eq!(deleted_id, saved_session.id);
}

#[test]
pub(super) fn stack_due_date_text_field_editing() {
    let m = editing_stack();
    let mut h = harness(m);
    h.run_steps(2);

    h.get_by_label("Schedule").click();
    h.run_steps(2);

    h.get_by_label("Due date").focus();
    h.get_by_label("Due date").type_text("2026-12-31");
    h.run_steps(2);

    let saved = h
        .state()
        .1
        .iter()
        .find_map(|e| match e {
            Effect::Planner(EffectPlanner::SaveSession(s)) => Some(s.clone()),
            _ => None,
        })
        .expect("expected SaveSession after typing date");

    assert_eq!(
        saved.start.date,
        Date {
            year: 2026,
            month: 12,
            day: 31
        }
    );
}
