//! Converting a session form to a calendar session: each field is validated, and what is wrong is reported.

use studyfrog_calendar::session::{Ends, Repeat, Session};
use studyfrog_core::civil::{LocalTime, parse_date, parse_minute};
use studyfrog_core::uid::Uid;

use super::types::{EndsKind, RepeatKind, SessionForm};
use crate::view::help::{tr, tr_args};

/// Parse `text` (trimmed) as a number of type `T`; the error names `what_key` as the field that must be a whole number.
fn number<T: std::str::FromStr>(text: &str, what_key: &str) -> Result<T, String> {
    text.trim().parse().map_err(|_| {
        let what = tr(what_key);
        tr_args("calendar-session-must-be-whole-number", &[("what", &what)])
    })
}

/// The repeat rule of the form, with its interval read as a whole number.
fn repeat_of(f: &SessionForm) -> Result<Repeat, String> {
    let every = || number::<u16>(&f.every, "calendar-session-field-repeat-interval");
    Ok(match f.repeat {
        RepeatKind::Never => Repeat::Never,
        RepeatKind::Daily => Repeat::Daily { every: every()? },
        RepeatKind::Weekly => Repeat::Weekly {
            every: every()?,
            days: f.days,
        },
        RepeatKind::Monthly => Repeat::Monthly { every: every()? },
    })
}

/// The end rule of the form: never, on a date, or after a number of occurrences.
fn ends_of(f: &SessionForm) -> Result<Ends, String> {
    Ok(match f.ends {
        EndsKind::Forever => Ends::Forever,
        EndsKind::On => Ends::On(
            parse_date(f.ends_value.trim()).ok_or_else(|| tr("calendar-session-bad-end-date"))?,
        ),
        EndsKind::After => {
            Ends::After(number(&f.ends_value, "calendar-session-field-occurrences")?)
        }
    })
}

/// The session the form describes; a new one gets `Uid(0)` and the executor assigns its id.
pub fn session_from_form(f: &SessionForm) -> Result<Session, String> {
    let date = parse_date(f.date.trim()).ok_or_else(|| tr("calendar-session-bad-date"))?;
    let minute = parse_minute(f.time.trim()).ok_or_else(|| tr("calendar-session-bad-time"))?;
    let repeat = if f.repeat == RepeatKind::Never {
        Repeat::Never
    } else {
        repeat_of(f)?
    };
    Ok(Session {
        id: f.editing.unwrap_or(Uid(0)),
        title: f.title.trim().to_owned(),
        stack: f.stack,
        start: LocalTime { date, minute },
        duration_min: number(&f.duration, "calendar-session-field-duration")?,
        repeat,
        ends: if f.repeat == RepeatKind::Never {
            Ends::Forever
        } else {
            ends_of(f)?
        },
        cancelled: f.cancelled.clone(),
        notes: f.notes.clone(),
        kind: f.kind,
        reminders: f.reminders.clone(),
    })
}
