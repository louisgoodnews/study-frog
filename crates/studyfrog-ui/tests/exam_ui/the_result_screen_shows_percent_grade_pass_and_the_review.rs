use super::*;

#[test]
pub(super) fn the_result_screen_shows_percent_grade_pass_and_the_review() {
    let mut h = harness(graded_model());
    h.run_steps(3);
    for text in [
        "Exam finished",
        "82.5 %",
        "B+ / 1.7",
        "Passed",
        "Gut (good)",
        "Your answer: Paris",
        "Reference: Paris",
        "Your answer: 54",
        "Reference: 56",
        "100 % (Correct)",
        "65 % (Not quite)",
    ] {
        assert!(h.query_by_label(text).is_some(), "{text} is missing");
    }
    assert_all_named(&h, "exam result");
    h.get_by_label("Back to setup").click();
    h.run_steps(2);
    assert!(h.state().0.state.rehearse.run.is_none());
}

#[test]
pub(super) fn a_stopped_exam_is_not_graded() {
    let mut m = exam_model();
    submit(&mut m, "Paris");
    let effects = apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::RunAction(Action::Abort)),
    );
    assert_eq!(grade_effects(&effects), 0);
    assert_eq!(
        grade_effects(&apply(
            &mut m,
            Msg::Rehearsal(MsgRehearsal::AnswerScored(Uid(1), Ok(scored(1.0))))
        )),
        0
    );
    let mut h = harness(m);
    h.run_steps(3);
    assert!(h.query_by_label("Exam stopped").is_some());
    assert!(h.query_by_label("Not answered (counts 0)").is_some());
}
