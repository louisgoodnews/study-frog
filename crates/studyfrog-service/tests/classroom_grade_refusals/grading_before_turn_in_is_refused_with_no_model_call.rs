use super::*;

#[test]
pub(super) fn grading_before_turn_in_is_refused_with_no_model_call() {
    let (_d, s) = vault("grade-before-turn-in");
    let (id, task) = solo_task_with_answer(&s, false);
    let p = local();
    let lecture = Lecture {
        vault: &s,
        provider: &p,
        id,
    };
    let log = RefCell::new(Vec::new());
    let err = grade_submission(
        &lecture,
        &mut reply_with(&log, Ok(MODEL_BOTH_MET.to_owned())),
        GRADED_AT,
        task,
        Owner::Participant(1),
    )
    .unwrap_err();

    assert!(refused_with(err, "NotSubmitted"));
    assert!(
        log.borrow().is_empty(),
        "no model call for an answer not turned in"
    );
    assert!(stored(&s, id).submissions.is_empty());
}

#[test]
pub(super) fn an_answer_is_graded_once() {
    let (_d, s) = vault("grade-twice");
    let (id, task) = solo_task_with_answer(&s, true);
    let p = local();
    let lecture = Lecture {
        vault: &s,
        provider: &p,
        id,
    };
    let log = RefCell::new(Vec::new());
    grade_submission(
        &lecture,
        &mut reply_with(&log, Ok(MODEL_BOTH_MET.to_owned())),
        GRADED_AT,
        task,
        Owner::Participant(1),
    )
    .unwrap();

    let err = grade_submission(
        &lecture,
        &mut reply_with(&log, Err("never asked".to_owned())),
        UnixMs(9_000),
        task,
        Owner::Participant(1),
    )
    .unwrap_err();
    assert!(refused_with(err, "AlreadyGraded"));
    assert_eq!(
        log.borrow().len(),
        1,
        "the second grading makes no model call"
    );
    let kept = stored(&s, id).submissions[0].grade.clone().unwrap();
    assert_eq!(kept.points, GRADE_MAX, "the first grade stands");
    assert_eq!(kept.graded_at, GRADED_AT);
}

#[test]
pub(super) fn an_owner_of_the_wrong_kind_is_refused() {
    let (_d, s) = vault("grade-wrong-owner");
    let (id, task) = solo_task_with_answer(&s, true);
    let p = local();
    let lecture = Lecture {
        vault: &s,
        provider: &p,
        id,
    };
    let log = RefCell::new(Vec::new());
    let err = grade_submission(
        &lecture,
        &mut reply_with(&log, Ok(MODEL_BOTH_MET.to_owned())),
        GRADED_AT,
        task,
        Owner::Group(0),
    )
    .unwrap_err();
    assert!(
        refused_with(err, "WrongOwner"),
        "a solo task is graded per student"
    );
    assert!(log.borrow().is_empty());
    assert!(stored(&s, id).submissions[0].grade.is_none());
}

#[test]
pub(super) fn a_task_that_does_not_exist_is_refused() {
    let (_d, s) = vault("grade-unknown");
    let (id, _task) = solo_task_with_answer(&s, true);
    let p = local();
    let lecture = Lecture {
        vault: &s,
        provider: &p,
        id,
    };
    let log = RefCell::new(Vec::new());
    let err = grade_submission(
        &lecture,
        &mut reply_with(&log, Ok(MODEL_BOTH_MET.to_owned())),
        GRADED_AT,
        Uid(999),
        Owner::Participant(1),
    )
    .unwrap_err();
    assert!(refused_with(err, "UnknownAssignment"));
    assert!(log.borrow().is_empty());
}
