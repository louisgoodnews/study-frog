//! Teammate contributions in a group task (STORY-0210, TASK-0291): before a group turns in, each
//! simulated teammate adds one contribution to the group thread. A contribution is a chat turn of that
//! student, stored like any other turn, written before the next teammate is asked.

use studyfrog_core::classroom::Participant;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;

use crate::classroom_context::{Lecture, load};
use crate::classroom_model::{Model, check_consent};
use crate::classroom_turns::store_turn;
use crate::session::ServiceError;

mod contribute;
mod work;

use contribute::contribute;
use work::{group_work, simulated_teammates};

/// Each simulated teammate of group `group` adds one contribution to the group thread, in roster order,
/// before the group turns in. Returns the contributions in the order they were made. Refused, with no
/// model call, when the assignment is not a group task, the group does not exist, or the group has
/// already turned in.
pub fn group_contributions(
    lecture: &Lecture<'_>,
    model: &mut Model<'_>,
    at: UnixMs,
    assignment: Uid,
    group: usize,
) -> Result<Vec<String>, ServiceError> {
    check_consent(lecture.provider)?;
    let teammates = simulated_teammates(&load(lecture)?, assignment, group)?;
    let mut out = Vec::with_capacity(teammates.len());
    for student in teammates {
        out.push(contribute(lecture, model, at, assignment, group, student)?);
    }
    Ok(out)
}

/// The user writes `text` to the thread of `group`, then each simulated teammate answers in roster order,
/// as in [`group_contributions`]. The user is the session's user, who must be a member of the group. The
/// user's message is stored before any teammate is asked. Refused before any model call when the user is
/// not in this group, the text is blank, or the group has turned in.
pub fn group_message(
    lecture: &Lecture<'_>,
    model: &mut Model<'_>,
    at: UnixMs,
    assignment: Uid,
    group: usize,
    text: &str,
) -> Result<Vec<String>, ServiceError> {
    check_consent(lecture.provider)?;
    let mut session = load(lecture)?;
    let members = group_work(&session, assignment, group)?.members;
    let user = session
        .participants
        .iter()
        .position(|p| matches!(p, Participant::User { .. }))
        .filter(|u| members.contains(u))
        .ok_or_else(|| {
            ServiceError::Invalid(
                "only the user, as a member of this group, can write to its thread".to_owned(),
            )
        })?;
    store_turn(lecture, &mut session, user, at, text)?;
    group_contributions(lecture, model, at, assignment, group)
}
