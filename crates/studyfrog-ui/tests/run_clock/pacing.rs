use super::*;

pub(super) fn pacing(m: &mut Model, e: PacingEdit) {
    apply(m, Msg::Rehearsal(MsgRehearsal::Setup(SetupEdit::Pacing(e))));
}

pub(super) fn running(p: Pacing) -> Model {
    let mut plan = plan_spaced();
    plan.pacing = p;
    let run = Run {
        uid: Uid(100),
        mode: RunMode::Flip,
        plan,
        queue: vec![Uid(1), Uid(2)],
        state: RunState::Idle,
        started_at: None,
    };
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Rehearse)));
    m.state.now = 0.0;
    let started = studyfrog_ui::msg::rehearsal::StartedRun {
        run,
        formats: Default::default(),
    };
    apply(&mut m, Msg::Rehearsal(MsgRehearsal::RunReady(Ok(started))));
    for (uid, prompt, answer) in [(1, "Capital of France?", "Paris"), (2, "7 x 8?", "56")] {
        let content = ItemContent {
            title: prompt.into(),
            prompt: prompt.into(),
            answer: answer.into(),
            ..Default::default()
        };
        apply(
            &mut m,
            Msg::Rehearsal(MsgRehearsal::ItemLoaded(Uid(uid), Ok(content))),
        );
    }
    m
}

pub(super) fn clock(m: &Model) -> Option<(String, Option<Warning>)> {
    clock_of(&m.state, m.state.rehearse.run.as_ref().unwrap()).map(|c| (c.text, c.warning))
}

#[test]
pub(super) fn the_setup_builds_the_pacing_of_the_plan_and_refuses_a_bad_countdown() {
    let mut m = open_model();
    let plan = |m: &Model| plan_from_form(&m.state.rehearse.form, 1);
    assert_eq!(plan(&m).unwrap().pacing, Pacing::Free);
    pacing(&mut m, PacingEdit::Kind(PacingKind::CountUp));
    assert_eq!(plan(&m).unwrap().pacing, Pacing::CountUp);
    pacing(&mut m, PacingEdit::Kind(PacingKind::Countdown));
    assert_eq!(
        plan(&m).unwrap().pacing,
        Pacing::Countdown(600),
        "ten minutes by default"
    );
    pacing(&mut m, PacingEdit::Minutes("25".into()));
    assert_eq!(plan(&m).unwrap().pacing, Pacing::Countdown(1500));
    for bad in ["0", "181", "x", "", "-5"] {
        pacing(&mut m, PacingEdit::Minutes(bad.into()));
        assert!(plan(&m).is_err(), "{bad:?}");
    }
    pacing(&mut m, PacingEdit::Minutes("180".into()));
    assert_eq!(plan(&m).unwrap().pacing, Pacing::Countdown(10_800));
}

#[test]
pub(super) fn the_how_step_offers_the_modes_and_the_presets_and_a_custom_time() {
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Rehearse)));
    apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::SetupStep(SetupStep::How)),
    );
    let mut h = harness(m);
    h.run_steps(4);
    for t in ["No clock", "Countdown", "Count up"] {
        assert!(h.query_by_label(t).is_some(), "{t}");
    }
    h.get_by_label("Countdown").click();
    h.run_steps(3);
    for t in [
        "5 minutes",
        "10 minutes",
        "15 minutes",
        "25 minutes",
        "Countdown minutes (1-180)",
    ] {
        assert!(h.query_by_label(t).is_some(), "{t}");
    }
    h.get_by_label("15 minutes").click();
    h.run_steps(3);
    assert_eq!(h.state().0.state.rehearse.form.pacing.minutes, "15");
    assert_all_named(&h, "setup with a countdown");
}
