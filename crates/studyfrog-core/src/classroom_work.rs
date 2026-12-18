//! Pure transitions for classroom work: assigning a task, turning in an answer, and recording a
//! grade. A submission is locked from turn-in on; a grade is recorded once.

use crate::classroom::{
    Assignment, AssignmentKind, ClassroomError, ClassroomSession, GradeReport, Owner, Submission,
};
use crate::classroom_ops::is_blank;
use crate::time::UnixMs;
use crate::uid::Uid;

mod assignment;

pub use assignment::assign;
use assignment::check_student;

/// Turns in an answer for an assignment. A solo assignee submits for themselves; a group member
/// submits for their group. Each owner can turn in once; the answer is locked from then on.
/// Returns the owner the answer belongs to.
pub fn submit(
    session: &mut ClassroomSession,
    assignment_id: Uid,
    submitter: usize,
    at: UnixMs,
    text: &str,
) -> Result<Owner, ClassroomError> {
    check_student(session, submitter)?;
    if is_blank(text) {
        return Err(ClassroomError::EmptyText);
    }
    let owner = owner_for(find_assignment(session, assignment_id)?, submitter)?;
    if find_submission(session, assignment_id, owner).is_some() {
        return Err(ClassroomError::AlreadySubmitted);
    }
    session.submissions.push(Submission {
        assignment: assignment_id,
        owner,
        text: text.to_owned(),
        submitted_at: at,
        grade: None,
    });
    Ok(owner)
}

/// The owner a student's answer is filed under for an assignment.
fn owner_for(assignment: &Assignment, submitter: usize) -> Result<Owner, ClassroomError> {
    match &assignment.kind {
        AssignmentKind::Solo { assignee } if *assignee == submitter => {
            Ok(Owner::Participant(submitter))
        }
        AssignmentKind::Group { groups } => groups
            .iter()
            .position(|g| g.members.contains(&submitter))
            .map(Owner::Group)
            .ok_or(ClassroomError::NotAssigned(submitter)),
        AssignmentKind::Solo { .. } => Err(ClassroomError::NotAssigned(submitter)),
    }
}

/// Records the grade of a turned-in answer. The owner must match the assignment's kind; the
/// answer must exist and not yet be graded; points must not exceed a positive maximum.
pub fn record_grade(
    session: &mut ClassroomSession,
    assignment_id: Uid,
    owner: Owner,
    grade: GradeReport,
) -> Result<(), ClassroomError> {
    check_owner(find_assignment(session, assignment_id)?, owner)?;
    if grade.max == 0 || grade.points > grade.max {
        return Err(ClassroomError::GradeOutOfRange {
            points: grade.points,
            max: grade.max,
        });
    }
    let index =
        find_submission(session, assignment_id, owner).ok_or(ClassroomError::NotSubmitted)?;
    let submission = &mut session.submissions[index];
    if submission.grade.is_some() {
        return Err(ClassroomError::AlreadyGraded);
    }
    submission.grade = Some(grade);
    Ok(())
}

/// Checks that an owner exists for an assignment's kind.
pub fn check_owner(assignment: &Assignment, owner: Owner) -> Result<(), ClassroomError> {
    match (&assignment.kind, owner) {
        (AssignmentKind::Solo { assignee }, Owner::Participant(p)) if *assignee == p => Ok(()),
        (AssignmentKind::Group { groups }, Owner::Group(g)) => {
            if g < groups.len() {
                Ok(())
            } else {
                Err(ClassroomError::UnknownGroup(g))
            }
        }
        _ => Err(ClassroomError::WrongOwner),
    }
}

/// The assignment with the given id in a classroom session, or an error when there is none.
fn find_assignment(session: &ClassroomSession, id: Uid) -> Result<&Assignment, ClassroomError> {
    session
        .assignments
        .iter()
        .find(|a| a.id == id)
        .ok_or(ClassroomError::UnknownAssignment(id))
}

/// The index of the submission an owner made for an assignment, or None when there is none.
fn find_submission(session: &ClassroomSession, assignment: Uid, owner: Owner) -> Option<usize> {
    session
        .submissions
        .iter()
        .position(|s| s.assignment == assignment && s.owner == owner)
}
