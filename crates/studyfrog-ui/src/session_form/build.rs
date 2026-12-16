//! Building a session form: a blank form for a new session, or the form of a session that exists.

use studyfrog_calendar::session::{Ends, EventKind, Repeat, Session};
use studyfrog_core::civil::{Date, format_date, format_minute};

use super::types::{EndsKind, RepeatKind, SessionForm};

/// A blank form for a session starting on `date`.
pub fn form_new(date: Date) -> SessionForm {
    SessionForm {
        editing: None,
        title: String::new(),
        date: format_date(date),
        time: "09:00".to_owned(),
        duration: "30".to_owned(),
        stack: None,
        repeat: RepeatKind::Never,
        every: "1".to_owned(),
        days: 0,
        ends: EndsKind::Forever,
        ends_value: String::new(),
        notes: String::new(),
        kind: EventKind::default(),
        reminders: vec![15],
        cancelled: Vec::new(),
    }
}

/// The form showing an existing session.
pub fn form_from(s: &Session) -> SessionForm {
    let (repeat, every, days) = match s.repeat {
        Repeat::Never => (RepeatKind::Never, 1, 0),
        Repeat::Daily { every } => (RepeatKind::Daily, every, 0),
        Repeat::Weekly { every, days } => (RepeatKind::Weekly, every, days),
        Repeat::Monthly { every } => (RepeatKind::Monthly, every, 0),
    };
    let (ends, ends_value) = match s.ends {
        Ends::Forever => (EndsKind::Forever, String::new()),
        Ends::On(d) => (EndsKind::On, format_date(d)),
        Ends::After(n) => (EndsKind::After, n.to_string()),
    };
    SessionForm {
        editing: Some(s.id),
        title: s.title.clone(),
        date: format_date(s.start.date),
        time: format_minute(s.start.minute),
        duration: s.duration_min.to_string(),
        stack: s.stack,
        repeat,
        every: every.to_string(),
        days,
        ends,
        ends_value,
        notes: s.notes.clone(),
        kind: s.kind,
        reminders: s.reminders.clone(),
        cancelled: s.cancelled.clone(),
    }
}
