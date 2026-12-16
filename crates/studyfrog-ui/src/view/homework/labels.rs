//! Names and labels of homework: the priority, the advance button, the estimate and the course.

use studyfrog_calendar::homework::{HomeworkPriority, HomeworkStatus};
use studyfrog_core::uid::Uid;

use crate::state::State;

/// The name of a priority, as shown on a row.
pub(super) fn priority_name(p: HomeworkPriority) -> &'static str {
    match p {
        HomeworkPriority::Low => "Low priority",
        HomeworkPriority::Medium => "Medium priority",
        HomeworkPriority::High => "High priority",
    }
}

/// "45 min", or "2 h 30 min" for longer estimates.
pub fn estimate_text(minutes: u32) -> String {
    if minutes < 60 {
        format!("{minutes} min")
    } else if minutes.is_multiple_of(60) {
        format!("{} h", minutes / 60)
    } else {
        format!("{} h {} min", minutes / 60, minutes % 60)
    }
}

/// The title of the stack (subject) with this id, if it is still in the vault.
pub(crate) fn course_name(state: &State, course: Option<Uid>) -> Option<String> {
    let uid = course?;
    let v = state.vault.as_ref()?;
    v.overview
        .stacks
        .iter()
        .find(|s| s.uid == uid)
        .map(|s| s.title.clone())
}

/// The label of the button that moves an item to its next status.
pub(super) fn advance_label(status: HomeworkStatus) -> &'static str {
    match status {
        HomeworkStatus::NotStarted => "Start",
        HomeworkStatus::InProgress => "Complete",
        HomeworkStatus::Completed => "Reopen",
    }
}
