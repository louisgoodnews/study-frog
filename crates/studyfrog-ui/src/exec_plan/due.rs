//! Reminders that are due: peeking at them without marking them shown, and taking them.
use studyfrog_core::time::UnixMs;
use studyfrog_service::reminders::{due_now, take_due_reminders};
use studyfrog_service::timezone::local_offset_minutes;

use crate::exec::Worker;
use crate::msg::{Msg, MsgVault};

/// The reminders due now, read without marking them shown.
pub fn peek_reminders(w: &Worker, now_ns: i64) -> Msg {
    let now = UnixMs(now_ns / 1_000_000);
    let result = match &w.session {
        Some(session) => {
            due_now(session, now, local_offset_minutes(now)).map_err(|e| e.to_string())
        }
        None => Ok(studyfrog_calendar::reminders::DueAll::default()),
    };
    Msg::Plan(crate::plan_msg::PlanMsg::DuePeeked(result))
}

/// Reminders that came due; each is marked shown, so it is returned once.
pub fn reminders(w: &Worker, now_ns: i64) -> Msg {
    let now = UnixMs(now_ns / 1_000_000);
    let result = match &w.session {
        Some(session) => {
            take_due_reminders(session, now, local_offset_minutes(now)).map_err(|e| e.to_string())
        }
        None => Ok(studyfrog_calendar::reminders::DueAll::default()),
    };
    Msg::Vault(MsgVault::RemindersDue(result))
}
