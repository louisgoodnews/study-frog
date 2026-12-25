//! Names and labels of homework: the priority, the advance button, the estimate and the course.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use studyfrog_calendar::homework::{HomeworkPriority, HomeworkStatus};
use studyfrog_core::uid::Uid;

use crate::state::State;
use crate::view::help::{tr, tr_args};

/// Interns a dynamically translated label into a bounded static cache (capped at 256 entries).
fn intern_static(text: String) -> &'static str {
    static CACHE: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let lock = CACHE.get_or_init(|| Mutex::new(HashSet::new()));
    let mut set = lock.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&existing) = set.get(text.as_str()) {
        return existing;
    }
    if set.len() < 256 {
        let leaked: &'static str = Box::leak(text.into_boxed_str());
        set.insert(leaked);
        return leaked;
    }
    ""
}

/// The name of a priority, as shown on a row.
pub(super) fn priority_name(p: HomeworkPriority) -> &'static str {
    intern_static(tr(match p {
        HomeworkPriority::Low => "calendar-homework-priority-label-low",
        HomeworkPriority::Medium => "calendar-homework-priority-label-medium",
        HomeworkPriority::High => "calendar-homework-priority-label-high",
    }))
}

/// "45 min", or "2 h 30 min" for longer estimates.
pub fn estimate_text(minutes: u32) -> String {
    if minutes < 60 {
        tr_args(
            "calendar-homework-estimate-min",
            &[("min", &minutes.to_string())],
        )
    } else if minutes.is_multiple_of(60) {
        tr_args(
            "calendar-homework-estimate-h",
            &[("hours", &(minutes / 60).to_string())],
        )
    } else {
        tr_args(
            "calendar-homework-estimate-h-min",
            &[
                ("hours", &(minutes / 60).to_string()),
                ("min", &(minutes % 60).to_string()),
            ],
        )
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
    intern_static(tr(match status {
        HomeworkStatus::NotStarted => "calendar-homework-advance-start",
        HomeworkStatus::InProgress => "calendar-homework-advance-complete",
        HomeworkStatus::Completed => "calendar-homework-advance-reopen",
    }))
}
