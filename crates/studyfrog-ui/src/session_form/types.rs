//! The types of the session form: the fields as the user edits them, and the edits that change them.

use studyfrog_calendar::session::EventKind;
use studyfrog_core::civil::Date;
use studyfrog_core::uid::Uid;

/// The reminder lead times the forms offer, in minutes before the start, with their catalogue keys.
pub const REMINDER_CHOICES: [(u32, &str); 5] = [
    (0, "calendar-reminder-lead-at-time"),
    (15, "calendar-reminder-lead-15m"),
    (60, "calendar-reminder-lead-1h"),
    (1440, "calendar-reminder-lead-1d"),
    (10080, "calendar-reminder-lead-1w"),
];

/// How the session repeats, without the numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepeatKind {
    /// Once.
    Never,
    /// Every n days.
    Daily,
    /// Every n weeks on chosen weekdays.
    Weekly,
    /// Every n months.
    Monthly,
}

/// When the repetition stops, without the value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndsKind {
    /// Never.
    Forever,
    /// On a date.
    On,
    /// After a number of occurrences.
    After,
}

/// The fields as the user edits them (text stays text until it is validated).
#[derive(Debug, Clone, PartialEq)]
pub struct SessionForm {
    /// The session being edited; `None` for a new one.
    pub editing: Option<Uid>,
    /// Title.
    pub title: String,
    /// First date, `YYYY-MM-DD`.
    pub date: String,
    /// Start time, `HH:MM`.
    pub time: String,
    /// Length in minutes.
    pub duration: String,
    /// The stack to rehearse.
    pub stack: Option<Uid>,
    /// Repeat rule.
    pub repeat: RepeatKind,
    /// Interval as typed.
    pub every: String,
    /// Weekday bit mask (bit 0 = Monday).
    pub days: u8,
    /// End rule.
    pub ends: EndsKind,
    /// End date or count as typed.
    pub ends_value: String,
    /// Notes.
    pub notes: String,
    /// What kind of entry it is.
    pub kind: EventKind,
    /// Reminder lead times in minutes.
    pub reminders: Vec<u32>,
    /// Dates already cancelled (kept when editing).
    pub cancelled: Vec<Date>,
}

/// One change to the form.
#[derive(Debug, Clone, PartialEq)]
pub enum FormEdit {
    /// The title field.
    Title(String),
    /// The date field.
    Date(String),
    /// The time field.
    Time(String),
    /// The duration field.
    Duration(String),
    /// The stack choice.
    Stack(Option<Uid>),
    /// The repeat choice.
    Repeat(RepeatKind),
    /// The interval field.
    Every(String),
    /// A weekday (0 = Monday) on or off.
    Day(u8, bool),
    /// The end choice.
    Ends(EndsKind),
    /// The end value field.
    EndsValue(String),
    /// The notes field.
    Notes(String),
    /// The kind of entry.
    Kind(EventKind),
    /// A reminder lead time (minutes) on or off.
    Reminder(u32),
}
