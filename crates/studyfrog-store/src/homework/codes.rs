//! Stored codes of homework priority and status, and the corrupt-row error.

use crate::error::StoreError;
use studyfrog_calendar::homework::{HomeworkPriority, HomeworkStatus};

/// Build the error for a stored value that cannot be read back.
pub(super) fn corrupt(what: &str, v: &str) -> StoreError {
    StoreError::Corrupt(format!("{what}: {v:?}"))
}

/// The stored code of a homework priority.
pub(crate) fn priority_code(p: HomeworkPriority) -> &'static str {
    match p {
        HomeworkPriority::Low => "low",
        HomeworkPriority::Medium => "medium",
        HomeworkPriority::High => "high",
    }
}

/// The homework priority for a stored code, or a corrupt-value error.
pub(crate) fn priority_from_code(code: &str) -> Result<HomeworkPriority, StoreError> {
    match code {
        "low" => Ok(HomeworkPriority::Low),
        "medium" => Ok(HomeworkPriority::Medium),
        "high" => Ok(HomeworkPriority::High),
        other => Err(corrupt("priority", other)),
    }
}

/// The stored code of a homework status.
pub(crate) fn status_code(s: HomeworkStatus) -> &'static str {
    match s {
        HomeworkStatus::NotStarted => "not_started",
        HomeworkStatus::InProgress => "in_progress",
        HomeworkStatus::Completed => "completed",
    }
}

/// The homework status for a stored code, or a corrupt-value error.
pub(crate) fn status_from_code(code: &str) -> Result<HomeworkStatus, StoreError> {
    match code {
        "not_started" => Ok(HomeworkStatus::NotStarted),
        "in_progress" => Ok(HomeworkStatus::InProgress),
        "completed" => Ok(HomeworkStatus::Completed),
        other => Err(corrupt("status", other)),
    }
}
