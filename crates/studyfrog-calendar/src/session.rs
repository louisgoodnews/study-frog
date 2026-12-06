//! Study sessions as plain data.

use studyfrog_core::civil::{Date, LocalTime};
use studyfrog_core::uid::Uid;

mod validate;

pub use validate::validate_session;

/// How a session repeats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repeat {
    /// Once, on the start date.
    Never,
    /// Every `every` days.
    Daily {
        /// Interval in days (at least 1).
        every: u16,
    },
    /// Every `every` weeks, on the chosen weekdays (bit 0 = Monday ... bit 6 = Sunday). An empty
    /// mask means the weekday of the start date.
    Weekly {
        /// Interval in weeks (at least 1).
        every: u16,
        /// Weekday bit mask.
        days: u8,
    },
    /// Every `every` months on the start date's day of the month; months without that day are skipped.
    Monthly {
        /// Interval in months (at least 1).
        every: u16,
    },
}

/// When a repeating session stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ends {
    /// Never.
    Forever,
    /// On this date (inclusive).
    On(Date),
    /// After this many occurrences, counted from the start (cancelled ones count).
    After(u32),
}

/// What a calendar entry is. Only study sessions are rehearsed; the others are plans to remember.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EventKind {
    /// A time set aside to study (optionally a stack to rehearse).
    #[default]
    Study,
    /// Something to do.
    Task,
    /// A meeting or lesson at a time.
    Appointment,
    /// An exam or test.
    Exam,
    /// A date something is due, such as a stack.
    Deadline,
}

/// Every kind, in the order the form offers them.
pub const EVENT_KINDS: [EventKind; 5] = [
    EventKind::Study,
    EventKind::Task,
    EventKind::Appointment,
    EventKind::Exam,
    EventKind::Deadline,
];

/// The word stored and shown for a kind.
pub fn event_kind_name(k: EventKind) -> &'static str {
    match k {
        EventKind::Study => "study",
        EventKind::Task => "task",
        EventKind::Appointment => "appointment",
        EventKind::Exam => "exam",
        EventKind::Deadline => "deadline",
    }
}

/// The kind with this stored name.
pub fn event_kind_from_name(name: &str) -> Option<EventKind> {
    EVENT_KINDS
        .into_iter()
        .find(|k| event_kind_name(*k) == name)
}

/// Most reminders one entry can have.
pub const MAX_REMINDERS: usize = 5;
/// Furthest ahead a reminder can fire (four weeks), in minutes.
pub const MAX_REMINDER_MIN: u32 = 40_320;

/// A planned study session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    /// Identity.
    pub id: Uid,
    /// Title.
    pub title: String,
    /// The stack to rehearse, if any.
    pub stack: Option<Uid>,
    /// Local date and minute of the first occurrence.
    pub start: LocalTime,
    /// Length in minutes.
    pub duration_min: u16,
    /// Repetition rule.
    pub repeat: Repeat,
    /// End of the repetition.
    pub ends: Ends,
    /// Dates on which this session does not take place.
    pub cancelled: Vec<Date>,
    /// Free-form notes.
    pub notes: String,
    /// What kind of entry it is.
    pub kind: EventKind,
    /// How many minutes before the start each reminder fires, ascending, without repeats.
    pub reminders: Vec<u32>,
}

/// One concrete occurrence of a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Occurrence {
    /// The session.
    pub session: Uid,
    /// Local date.
    pub date: Date,
    /// Local start, minutes since midnight.
    pub start_minute: u16,
    /// Length in minutes.
    pub duration_min: u16,
}

/// Most minutes a session can last (a day).
pub const MAX_DURATION_MIN: u16 = 1440;
