use super::*;

#[test]
pub(super) fn a_new_job_needs_a_name_and_a_script_and_is_added_switched_on() {
    let (state, _) = update(State::default(), JobsMsg::Open);
    let (state, _) = update(
        state,
        JobsMsg::Loaded(Ok(Loaded {
            rows: vec![job("health")],
            errors: vec![],
            python: "python3".into(),
            scripts: vec!["x.py".into()],
        })),
    );
    // No name yet: nothing is added.
    let (state, _) = update(state, JobsMsg::NewScript("x.py".into()));
    let (state, _) = update(state, JobsMsg::AddJob);
    assert_eq!(editor(&state).rows.len(), 1);
    // A name already used is refused.
    let (state, _) = update(state, JobsMsg::NewName("health".into()));
    let (state, _) = update(state, JobsMsg::AddJob);
    assert_eq!(editor(&state).rows.len(), 1);
    assert!(
        editor(&state)
            .notice
            .as_deref()
            .unwrap()
            .contains("already exists")
    );
    // A new name is added, switched on, selected and marked for saving.
    let (state, _) = update(state, JobsMsg::NewName("tidy".into()));
    let (state, _) = update(state, JobsMsg::AddJob);
    let e = editor(&state);
    assert_eq!(e.rows.len(), 2);
    assert_eq!(
        (
            e.rows[1].name.as_str(),
            e.rows[1].script.as_str(),
            e.rows[1].enabled
        ),
        ("tidy", "x.py", true)
    );
    assert_eq!(e.selected, Some(1));
    assert!(e.dirty && e.new_name.is_empty());
}
