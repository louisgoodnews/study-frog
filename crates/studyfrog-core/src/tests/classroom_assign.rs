//! Assignment rules: solo and group rosters, the assignment text, and rubric points.

use super::classroom::{group, session, solo};
use crate::classroom::ClassroomError;
use crate::classroom_work::assign;
use crate::uid::Uid;

#[test]
fn a_solo_assignment_goes_to_a_student_not_the_teacher() {
    let mut s = session();
    assert_eq!(
        assign(&mut s, solo(1, 0)),
        Err(ClassroomError::NotAStudent(0))
    );
    assign(&mut s, solo(1, 1)).unwrap();
    assert_eq!(
        assign(&mut s, solo(1, 2)),
        Err(ClassroomError::DuplicateAssignment(Uid(1)))
    );
}

#[test]
fn group_rosters_need_two_distinct_students_and_no_shared_member() {
    let mut s = session();
    assert_eq!(
        assign(&mut s, group(1, vec![vec![1]])),
        Err(ClassroomError::GroupTooSmall)
    );
    assert_eq!(
        assign(&mut s, group(1, vec![vec![1, 1]])),
        Err(ClassroomError::DuplicateMember(1))
    );
    assert_eq!(
        assign(&mut s, group(1, vec![vec![1, 2], vec![2, 3]])),
        Err(ClassroomError::DuplicateMember(2))
    );
    assert_eq!(
        assign(&mut s, group(1, vec![vec![0, 1]])),
        Err(ClassroomError::NotAStudent(0))
    );
    assert_eq!(
        assign(&mut s, group(1, vec![])),
        Err(ClassroomError::GroupTooSmall)
    );
    assign(&mut s, group(1, vec![vec![1, 2], vec![3]])).expect_err("a group of one is refused");
    assign(&mut s, group(1, vec![vec![1, 2]])).unwrap();
}

#[test]
fn assignment_text_must_not_be_blank() {
    let mut s = session();
    let mut a = solo(1, 1);
    a.prompt = "   ".into();
    assert_eq!(assign(&mut s, a), Err(ClassroomError::EmptyText));
}

#[test]
fn an_assignment_needs_rubric_points_and_none_may_be_blank() {
    let mut s = session();
    let mut none = solo(1, 1);
    none.rubric.clear();
    assert_eq!(assign(&mut s, none), Err(ClassroomError::NoRubric));
    let mut blank = solo(1, 1);
    blank.rubric = vec!["Accurate".into(), "  ".into()];
    assert_eq!(assign(&mut s, blank), Err(ClassroomError::EmptyText));
    assert!(
        s.assignments.is_empty(),
        "a refused assignment is not added"
    );
    assign(&mut s, solo(1, 1)).unwrap();
    assert_eq!(s.assignments[0].rubric, ["Accurate"]);
}
