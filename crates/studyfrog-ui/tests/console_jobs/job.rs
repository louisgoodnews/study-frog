use super::*;

pub(super) fn job(name: &str) -> JobRow {
    JobRow {
        name: name.into(),
        script: format!("{name}.py"),
        args: Vec::new(),
        schedule: "0 9 * * *".into(),
        on: Vec::new(),
        timeout_secs: 60,
        access: Access::Read,
        enabled: true,
        next_run: Some("2027-03-01 09:00".into()),
    }
}

pub(super) fn jobs_effect(e: JobsEffect) -> Vec<Effect> {
    vec![Effect::Console(ConsoleEffect::Jobs(e))]
}

pub(super) fn editor(state: &State) -> &studyfrog_ui::console_ui::jobs::JobsEditor {
    match state.modal.as_ref().unwrap() {
        Modal::ScriptJobs(e) => e,
        other => panic!("not the job editor: {other:?}"),
    }
}

#[test]
pub(super) fn opening_the_editor_reads_the_jobs_and_loaded_jobs_show() {
    let (state, fx) = update(State::default(), JobsMsg::Open);
    assert_eq!(fx, jobs_effect(JobsEffect::Load));
    let (state, _) = update(
        state,
        JobsMsg::Loaded(Ok(Loaded {
            rows: vec![job("health")],
            errors: vec!["job 2: unknown event x".into()],
            python: "python3".into(),
            scripts: vec!["health.py".into()],
        })),
    );
    let e = editor(&state);
    assert_eq!(e.rows.len(), 1);
    assert_eq!(e.errors.len(), 1);
    assert_eq!(e.adhoc_script, "health.py");
    assert!(!e.dirty);
}

#[test]
pub(super) fn edits_make_the_form_dirty_and_a_save_asks_for_the_checked_write() {
    let (state, _) = update(State::default(), JobsMsg::Open);
    let (state, _) = update(
        state,
        JobsMsg::Loaded(Ok(Loaded {
            rows: vec![job("health")],
            errors: vec![],
            python: "python3".into(),
            scripts: vec![],
        })),
    );
    let (state, _) = update(state, JobsMsg::Enabled(0, false));
    let (state, _) = update(state, JobsMsg::Schedule(0, "30 8 * * mon-fri".into()));
    let (state, _) = update(state, JobsMsg::EventOn(0, "vault_opened".into(), true));
    let e = editor(&state);
    assert!(e.dirty);
    assert!(!e.rows[0].enabled);
    assert_eq!(e.rows[0].schedule, "30 8 * * mon-fri");
    assert_eq!(e.rows[0].on, vec!["vault_opened".to_owned()]);
    let (state, fx) = update(state, JobsMsg::Save);
    assert!(
        matches!(&fx[..], [Effect::Console(ConsoleEffect::Jobs(JobsEffect::Save(rows, python)))] if rows.len() == 1 && python == "python3")
    );
    // A save that was written reads the jobs again and is no longer dirty.
    let (state, fx) = update(state, JobsMsg::Saved(Ok(())));
    assert!(!editor(&state).dirty);
    assert_eq!(fx, jobs_effect(JobsEffect::Load));
    // A refused save keeps the changes and says why.
    let (state, _) = update(state, JobsMsg::Schedule(0, "bad".into()));
    let (state, _) = update(state, JobsMsg::Saved(Err("schedule: bad".into())));
    assert!(editor(&state).dirty);
    assert!(
        editor(&state)
            .notice
            .as_deref()
            .unwrap()
            .contains("Not saved")
    );
}

#[test]
pub(super) fn selecting_a_job_asks_for_its_history() {
    let (state, _) = update(State::default(), JobsMsg::Open);
    let (state, _) = update(
        state,
        JobsMsg::Loaded(Ok(Loaded {
            rows: vec![job("health")],
            errors: vec![],
            python: "python3".into(),
            scripts: vec![],
        })),
    );
    let (state, fx) = update(state, JobsMsg::Select(0));
    assert_eq!(fx, jobs_effect(JobsEffect::History("health".into())));
    let (state, _) = update(
        state,
        JobsMsg::HistoryLoaded(vec!["script health finished".into()]),
    );
    assert_eq!(
        editor(&state).history,
        vec!["script health finished".to_owned()]
    );
    let _ = ConsoleMsg::OpenJobs;
}
