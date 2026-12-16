//! The due date of a new stack, and the calendar deadline that a new item gets for it.

use studyfrog_calendar::session::{Ends, EventKind, Repeat, Session, validate_session};
use studyfrog_core::civil::{Date, LocalTime};
use studyfrog_md::ulid::compose_ulid;
use studyfrog_store::sessions::save_session;

use crate::create::IdSource;
use crate::create_more::{Created, NewKind};
use crate::session::{ServiceError, VaultInfo, VaultSession};

use super::links::{folder_of, stack_uid};

/// When a new stack is due and when to remind about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueDate {
    /// The local date.
    pub date: Date,
    /// Local minute of the day it is due.
    pub minute: u16,
    /// Lead times of the reminders, in minutes.
    pub reminders: Vec<u32>,
}

/// Default time of day a due date falls on: 09:00.
pub const DEFAULT_DUE_MINUTE: u16 = 540;

/// A deadline on the calendar, with its reminders.
pub fn add_deadline(
    session: &mut VaultSession,
    info: &VaultInfo,
    (kind, created, parent): (NewKind, &Created, Option<&str>),
    due: &DueDate,
    ids: IdSource,
) -> Result<(), ServiceError> {
    let stack = folder_of(kind, created, parent).and_then(|f| stack_uid(info, &f));
    let mut random = ids.random;
    random[8] ^= 0x5a;
    let mut reminders = due.reminders.clone();
    reminders.sort_unstable();
    reminders.dedup();
    let entry = Session {
        id: compose_ulid(ids.now_ms, random),
        title: format!("Due: {}", created.title),
        stack,
        start: LocalTime {
            date: due.date,
            minute: due.minute,
        },
        duration_min: 15,
        repeat: Repeat::Never,
        ends: Ends::Forever,
        cancelled: Vec::new(),
        notes: String::new(),
        kind: EventKind::Deadline,
        reminders,
    };
    validate_session(&entry).map_err(ServiceError::Invalid)?;
    save_session(&mut session.conn, &entry).map_err(ServiceError::Store)
}
