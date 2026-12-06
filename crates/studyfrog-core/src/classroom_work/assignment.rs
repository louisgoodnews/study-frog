//! Validation of assignments: their text, rubric points, and the solo or group assignees.

use crate::classroom::{Assignment, AssignmentKind, ClassroomError, ClassroomSession, GroupRoster};
use crate::classroom_ops::{check_participant, is_blank, is_student};

/// Adds an assignment. Its id must be new, its text and rubric points non-blank (with at least one
/// rubric point), and every assignee a student. A group assignment needs at least one group, each
/// with two or more distinct members, and no participant may sit in two groups.
pub fn assign(
    session: &mut ClassroomSession,
    assignment: Assignment,
) -> Result<(), ClassroomError> {
    if session.assignments.iter().any(|a| a.id == assignment.id) {
        return Err(ClassroomError::DuplicateAssignment(assignment.id));
    }
    if is_blank(&assignment.title) || is_blank(&assignment.prompt) {
        return Err(ClassroomError::EmptyText);
    }
    check_rubric(&assignment.rubric)?;
    check_kind(session, &assignment.kind)?;
    session.assignments.push(assignment);
    Ok(())
}

/// Checks that there is at least one rubric point and that none is blank.
fn check_rubric(rubric: &[String]) -> Result<(), ClassroomError> {
    if rubric.is_empty() {
        Err(ClassroomError::NoRubric)
    } else if rubric.iter().any(|point| is_blank(point)) {
        Err(ClassroomError::EmptyText)
    } else {
        Ok(())
    }
}

/// Checks the assignees of an assignment kind against the session's participants.
fn check_kind(session: &ClassroomSession, kind: &AssignmentKind) -> Result<(), ClassroomError> {
    match kind {
        AssignmentKind::Solo { assignee } => check_student(session, *assignee),
        AssignmentKind::Group { groups } => check_groups(session, groups),
    }
}

/// Checks that one participant can be assigned work.
pub(super) fn check_student(
    session: &ClassroomSession,
    index: usize,
) -> Result<(), ClassroomError> {
    check_participant(session, index)?;
    if is_student(&session.participants[index]) {
        Ok(())
    } else {
        Err(ClassroomError::NotAStudent(index))
    }
}

/// Checks every group; `seen` carries the members already placed so none sits in two groups.
fn check_groups(session: &ClassroomSession, groups: &[GroupRoster]) -> Result<(), ClassroomError> {
    if groups.is_empty() {
        return Err(ClassroomError::GroupTooSmall);
    }
    let mut seen: Vec<usize> = Vec::new();
    for group in groups {
        check_group(session, group, &mut seen)?;
    }
    Ok(())
}

/// Checks one group: a name, two or more members, each a distinct student.
fn check_group(
    session: &ClassroomSession,
    group: &GroupRoster,
    seen: &mut Vec<usize>,
) -> Result<(), ClassroomError> {
    if is_blank(&group.name) {
        return Err(ClassroomError::EmptyText);
    }
    if group.members.len() < 2 {
        return Err(ClassroomError::GroupTooSmall);
    }
    for &member in &group.members {
        check_student(session, member)?;
        if seen.contains(&member) {
            return Err(ClassroomError::DuplicateMember(member));
        }
        seen.push(member);
    }
    Ok(())
}
