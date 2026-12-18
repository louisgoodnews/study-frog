use super::*;

pub(super) fn scored(value: f32, verdict: Verdict, rating: Rating) -> Scored {
    Scored {
        score: Score {
            value,
            verdict,
            rubric_hits: vec![true, false],
        },
        rating,
        engine: "test".into(),
    }
}

#[test]
pub(super) fn submitting_an_answer_asks_for_a_comparison_and_the_result_is_kept_until_rating() {
    let mut m = running_model(RunMode::Answer);
    let effects = apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::RunAction(Action::SubmitAnswer(
            "Paris".into(),
        ))),
    );
    assert!(
        effects.contains(&Effect::Answer(
            studyfrog_ui::run_state::AnswerEffect::Score {
                run: Uid(100),
                item: Uid(1),
                answer: ("Paris".into(), None),
                words_only: false,
            }
        )),
        "{effects:?}"
    );
    apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::AnswerScored(
            Uid(2),
            Ok(scored(0.1, Verdict::Incorrect, Rating::Again)),
        )),
    );
    assert!(
        m.state.rehearse.run.as_ref().unwrap().scored.is_none(),
        "a score for another item is dropped"
    );

    apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::AnswerScored(
            Uid(1),
            Ok(scored(0.9, Verdict::Correct, Rating::Good)),
        )),
    );
    assert_eq!(
        m.state
            .rehearse
            .run
            .as_ref()
            .unwrap()
            .scored
            .as_ref()
            .unwrap()
            .rating,
        Rating::Good
    );
    apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::RunAction(Action::Rate(Rating::Hard))),
    );
    assert!(
        m.state.rehearse.run.as_ref().unwrap().scored.is_none(),
        "rating clears it"
    );
}

#[test]
pub(super) fn a_failed_comparison_is_reported_and_rating_still_works() {
    let mut m = running_model(RunMode::Answer);
    apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::RunAction(Action::SubmitAnswer("x".into()))),
    );
    apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::AnswerScored(Uid(1), Err("no model".into()))),
    );
    assert!(m.state.notice.as_ref().unwrap().text.contains("no model"));
    let effects = apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::RunAction(Action::Rate(Rating::Good))),
    );
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Rehearsal(EffectRehearsal::RecordStep { .. })))
    );
}

#[test]
pub(super) fn the_revealed_answer_screen_shows_the_match_and_the_suggested_rating() {
    let mut m = running_model(RunMode::Answer);
    apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::RunAction(Action::SubmitAnswer(
            "Paris".into(),
        ))),
    );
    apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::AnswerScored(
            Uid(1),
            Ok(scored(0.9, Verdict::Correct, Rating::Good)),
        )),
    );
    let mut h = harness(m);
    h.run();
    assert!(
        h.query_by_label("Your answer matched 90 %: Correct. Suggested rating: Good.")
            .is_some()
    );
    assert!(
        h.query_by_label("1 key point(s) were not covered.")
            .is_some()
    );
    assert!(
        h.query_by_label("Good (3)").is_some(),
        "the user still chooses"
    );
}
