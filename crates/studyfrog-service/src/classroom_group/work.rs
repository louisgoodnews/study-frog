//! The group's task, its members and the thread so far, read from a classroom session. These are the
//! read-only lookups the group turns use; nothing here calls the model or stores a turn.

use studyfrog_agent::lecture_prompt::Line;
use studyfrog_core::classroom::{AssignmentKind, ClassroomSession, Owner, Participant};
use studyfrog_core::classroom_ops::participant_name;
use studyfrog_core::uid::Uid;

use crate::classroom_context::is_kind;
use crate::session::ServiceError;

/// The group's task and its members, read from the session.
pub(super) struct GroupWork<'a> {
    pub(super) title: &'a str,
    pub(super) prompt: &'a str,
    pub(super) members: Vec<usize>,
}

/// The simulated students in the group, in roster order. The user is a member but never answered by
/// the model.
pub(super) fn simulated_teammates(
    session: &ClassroomSession,
    assignment: Uid,
    group: usize,
) -> Result<Vec<usize>, ServiceError> {
    let work = group_work(session, assignment, group)?;
    Ok(work
        .members
        .into_iter()
        .filter(|&m| {
            is_kind(session, m, |p| {
                matches!(p, Participant::SimulatedStudent { .. })
            })
        })
        .collect())
}

/// The group's task, checked: it must exist, be a group task, have this group, and not be turned in.
pub(super) fn group_work(
    session: &ClassroomSession,
    assignment: Uid,
    group: usize,
) -> Result<GroupWork<'_>, ServiceError> {
    let task = session
        .assignments
        .iter()
        .find(|a| a.id == assignment)
        .ok_or_else(|| ServiceError::Invalid("no task has that id".to_owned()))?;
    let AssignmentKind::Group { groups } = &task.kind else {
        return Err(ServiceError::Invalid(
            "only a group task has teammate turns".to_owned(),
        ));
    };
    let roster = groups.get(group).ok_or_else(|| {
        ServiceError::Invalid("the task has no group with that number".to_owned())
    })?;
    let turned_in = session
        .submissions
        .iter()
        .any(|s| s.assignment == assignment && s.owner == Owner::Group(group));
    if turned_in {
        return Err(ServiceError::Invalid(
            "the group has already turned in".to_owned(),
        ));
    }
    Ok(GroupWork {
        title: &task.title,
        prompt: &task.prompt,
        members: roster.members.clone(),
    })
}

/// The chat turns by the group's members, oldest first, with their names.
pub(super) fn thread_of<'a>(session: &'a ClassroomSession, members: &[usize]) -> Vec<Line<'a>> {
    session
        .turns
        .iter()
        .filter(|t| members.contains(&t.speaker))
        .map(|t| Line {
            speaker: session
                .participants
                .get(t.speaker)
                .map_or("?", participant_name),
            text: &t.text,
        })
        .collect()
}
