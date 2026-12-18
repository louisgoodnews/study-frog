use super::*;

#[test]
pub(super) fn a_group_answer_is_graded_for_its_group_only() {
    let (_d, s) = vault("grade-group");
    let id = start_session(&s, ids(7), "Four", &sources(), four_students()).unwrap();
    let p = local();
    let lecture = Lecture {
        vault: &s,
        provider: &p,
        id,
    };
    let log = RefCell::new(Vec::new());
    let task = assign_task(
        &lecture,
        &mut reply_with(&log, Ok(task_reply("group"))),
        ids(4),
        Assignees::Groups { size: 2 },
    )
    .unwrap();
    turn_in(&lecture, AT, task, 3, ANSWER).unwrap();

    let owner = Owner::Group(1);
    let wrong_member = grade_submission(
        &lecture,
        &mut reply_with(&log, Ok(MODEL_BOTH_MET.to_owned())),
        GRADED_AT,
        task,
        Owner::Participant(3),
    )
    .unwrap_err();
    assert!(
        refused_with(wrong_member, "WrongOwner"),
        "a group task is graded per group"
    );

    let unknown_group = grade_submission(
        &lecture,
        &mut reply_with(&log, Ok(MODEL_BOTH_MET.to_owned())),
        GRADED_AT,
        task,
        Owner::Group(9),
    )
    .unwrap_err();
    assert!(refused_with(unknown_group, "UnknownGroup"));

    let grade = grade_submission(
        &lecture,
        &mut reply_with(&log, Ok(MODEL_BOTH_MET.to_owned())),
        GRADED_AT,
        task,
        owner,
    )
    .unwrap();
    assert_eq!(grade.label, "A");
    let subs = stored(&s, id).submissions;
    assert_eq!(subs.len(), 1);
    assert_eq!(subs[0].owner, owner);
    assert_eq!(subs[0].grade.as_ref().unwrap().points, GRADE_MAX);
}
