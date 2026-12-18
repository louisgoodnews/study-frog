use super::*;

pub(super) fn count(worker: &Worker, sql: &str) -> i64 {
    worker
        .session
        .as_ref()
        .unwrap()
        .conn
        .query_row(sql, [], |r| r.get(0))
        .unwrap()
}

/// Open the sample vault (2 cards, 2 notes) and go to the rehearse screen with a preset.
pub(super) fn ready(label: &str, preset: Preset) -> (Model, Worker, common::TempDir) {
    let vault = sample_vault(label);
    let (mut model, mut worker) = (Model::default(), worker_new(None));
    let fx = apply(
        &mut model,
        Msg::Vault(MsgVault::OpenRecent(vault.path.display().to_string())),
    );
    run_to_idle(&mut model, &mut worker, fx);
    let fx = apply(&mut model, Msg::Vault(MsgVault::Navigate(Screen::Rehearse)));
    run_to_idle(&mut model, &mut worker, fx);
    let fx = apply(
        &mut model,
        Msg::Rehearsal(MsgRehearsal::Setup(SetupEdit::Preset(preset))),
    );
    run_to_idle(&mut model, &mut worker, fx);
    (model, worker, vault)
}

/// Press a key at engine time `now` (seconds on the shell clock) and settle the effects.
pub(super) fn press(model: &mut Model, worker: &mut Worker, now: f64, action: Action) {
    model.state.now = now;
    let fx = apply(model, Msg::Rehearsal(MsgRehearsal::RunAction(action)));
    run_to_idle(model, worker, fx);
}

pub(super) fn start(model: &mut Model, worker: &mut Worker) {
    model.state.now = 100.0;
    let fx = apply(model, Msg::Rehearsal(MsgRehearsal::StartRunClicked));
    assert!(matches!(
        &fx[..],
        [Effect::Rehearsal(EffectRehearsal::StartRun { .. })]
    ));
    run_to_idle(model, worker, fx);
}

#[test]
pub(super) fn a_spaced_run_is_driven_by_keys_and_saved_into_the_schedule() {
    let (mut m, mut w, _vault) = ready("spaced", Preset::Spaced);
    assert_eq!(
        m.state.rehearse.preview,
        studyfrog_ui::setup::Preview::Count(4)
    );
    start(&mut m, &mut w);

    let run = m.state.rehearse.run.as_ref().unwrap();
    assert_eq!(run.session.run.state, RunState::Running);
    assert!(awaiting_reveal(run) && run.session.queue.len() == 4);
    assert!(
        run.content.len() >= 3,
        "the current item and a look-ahead were loaded"
    );

    let mut t = 100.0;
    for rating in [Good, Again, Good, Good, Good] {
        t += 1.5;
        press(&mut m, &mut w, t, Action::Flip);
        assert!(awaiting_rating(m.state.rehearse.run.as_ref().unwrap()));
        t += 0.5;
        press(&mut m, &mut w, t, Action::Rate(rating));
    }
    let run = m.state.rehearse.run.as_ref().unwrap();
    assert!(is_over(run), "4 items plus the one requeued Again");
    assert_eq!(run.session.run.state, RunState::Finished);
    assert_eq!(
        count(&w, "SELECT COUNT(*) FROM review"),
        5,
        "every rating is a review"
    );
    assert_eq!(count(&w, "SELECT COUNT(*) FROM mem_state"), 4);
    assert_eq!(
        count(&w, "SELECT COUNT(*) FROM run WHERE state = 'finished'"),
        1
    );
    assert_eq!(
        count(
            &w,
            "SELECT COUNT(*) FROM run_event WHERE kind = 'item_rated'"
        ),
        5
    );

    let summary = studyfrog_ui::summary::summarize(&run.events, &run.latencies);
    assert_eq!(summary.rated, [1, 0, 4, 0]);
    assert_eq!(
        summary.median_latency_ms,
        Some(1500),
        "latency is engine time between show and reveal"
    );
}

#[test]
pub(super) fn a_practice_run_records_everything_except_schedule_changes() {
    let (mut m, mut w, _vault) = ready("practice", Preset::EverythingInOrder);
    assert_eq!(m.state.rehearse.form.effect, ScheduleEffect::PracticeOnly);
    start(&mut m, &mut w);
    let mut t = 100.0;
    for _ in 0..4 {
        t += 1.0;
        press(&mut m, &mut w, t, Action::Flip);
        t += 1.0;
        press(&mut m, &mut w, t, Action::Rate(Good));
    }
    assert!(is_over(m.state.rehearse.run.as_ref().unwrap()));
    assert_eq!(count(&w, "SELECT COUNT(*) FROM review"), 0);
    assert_eq!(count(&w, "SELECT COUNT(*) FROM mem_state"), 0);
    assert_eq!(
        count(
            &w,
            "SELECT COUNT(*) FROM run_event WHERE kind = 'item_flipped'"
        ),
        4,
        "events are still kept"
    );
}
