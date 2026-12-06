//! Turn-ins and grades: the locked answer, group turn-ins and the grading rules.

use super::classroom::{grade, group, session, solo};
use crate::classroom::{ClassroomError, Owner};
use crate::classroom_work::{assign, record_grade, submit};
use crate::time::UnixMs;
use crate::uid::Uid;

#[test]
fn a_solo_assignee_turns_in_once_and_the_answer_is_locked() {
    let mut s = session();
    assign(&mut s, solo(1, 1)).unwrap();
    let owner = submit(&mut s, Uid(1), 1, UnixMs(5), "My answer").unwrap();
    assert_eq!(owner, Owner::Participant(1));
    assert_eq!(
        submit(&mut s, Uid(1), 1, UnixMs(6), "Edited"),
        Err(ClassroomError::AlreadySubmitted)
    );
    assert_eq!(s.submissions[0].text, "My answer");
}

#[test]
fn only_the_assignee_may_turn_in_solo_work() {
    let mut s = session();
    assign(&mut s, solo(1, 1)).unwrap();
    assert_eq!(
        submit(&mut s, Uid(1), 2, UnixMs(5), "Stolen"),
        Err(ClassroomError::NotAssigned(2))
    );
    assert_eq!(
        submit(&mut s, Uid(99), 1, UnixMs(5), "x"),
        Err(ClassroomError::UnknownAssignment(Uid(99)))
    );
}

#[test]
fn a_group_member_turns_in_for_the_whole_group() {
    let mut s = session();
    assign(&mut s, group(1, vec![vec![1, 2]])).unwrap();
    assert_eq!(
        submit(&mut s, Uid(1), 2, UnixMs(5), "Team answer").unwrap(),
        Owner::Group(0)
    );
    assert_eq!(
        submit(&mut s, Uid(1), 1, UnixMs(6), "Again"),
        Err(ClassroomError::AlreadySubmitted)
    );
}

#[test]
fn grading_needs_a_turn_in_first() {
    let mut s = session();
    assign(&mut s, solo(1, 1)).unwrap();
    assert_eq!(
        record_grade(&mut s, Uid(1), Owner::Participant(1), grade(5, 10)),
        Err(ClassroomError::NotSubmitted)
    );
    submit(&mut s, Uid(1), 1, UnixMs(5), "Answer").unwrap();
    record_grade(&mut s, Uid(1), Owner::Participant(1), grade(7, 10)).unwrap();
    assert_eq!(s.submissions[0].grade.as_ref().map(|g| g.points), Some(7));
}

#[test]
fn a_grade_is_recorded_once_and_must_fit_the_maximum() {
    let mut s = session();
    assign(&mut s, solo(1, 1)).unwrap();
    submit(&mut s, Uid(1), 1, UnixMs(5), "Answer").unwrap();
    assert_eq!(
        record_grade(&mut s, Uid(1), Owner::Participant(1), grade(11, 10)),
        Err(ClassroomError::GradeOutOfRange {
            points: 11,
            max: 10
        })
    );
    assert_eq!(
        record_grade(&mut s, Uid(1), Owner::Participant(1), grade(0, 0)),
        Err(ClassroomError::GradeOutOfRange { points: 0, max: 0 })
    );
    record_grade(&mut s, Uid(1), Owner::Participant(1), grade(8, 10)).unwrap();
    assert_eq!(
        record_grade(&mut s, Uid(1), Owner::Participant(1), grade(9, 10)),
        Err(ClassroomError::AlreadyGraded)
    );
}

#[test]
fn a_grade_must_name_an_owner_of_the_assignments_kind() {
    let mut s = session();
    assign(&mut s, solo(1, 1)).unwrap();
    assign(&mut s, group(2, vec![vec![1, 2]])).unwrap();
    assert_eq!(
        record_grade(&mut s, Uid(1), Owner::Group(0), grade(1, 1)),
        Err(ClassroomError::WrongOwner)
    );
    assert_eq!(
        record_grade(&mut s, Uid(2), Owner::Participant(1), grade(1, 1)),
        Err(ClassroomError::WrongOwner)
    );
    assert_eq!(
        record_grade(&mut s, Uid(2), Owner::Group(3), grade(1, 1)),
        Err(ClassroomError::UnknownGroup(3))
    );
}
