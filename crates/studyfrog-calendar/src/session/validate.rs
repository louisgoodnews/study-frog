//! Checks that a study session is acceptable before it is stored.

use super::{Ends, MAX_DURATION_MIN, MAX_REMINDER_MIN, MAX_REMINDERS, Repeat, Session};

/// Why a session is not acceptable, in words for the user.
pub fn validate_session(s: &Session) -> Result<(), String> {
    use crate::recurrence::MAX_AFTER;
    if s.title.trim().is_empty() || s.title.chars().any(|c| c.is_control()) {
        return Err("the title must be one non-empty line".to_owned());
    }
    if s.start.minute >= 1440 {
        return Err("the start time must be within the day".to_owned());
    }
    if s.duration_min == 0 || s.duration_min > MAX_DURATION_MIN {
        return Err("the duration must be between 1 minute and 24 hours".to_owned());
    }
    let every_ok = match s.repeat {
        Repeat::Never => true,
        Repeat::Daily { every } | Repeat::Monthly { every } | Repeat::Weekly { every, .. } => {
            every >= 1
        }
    };
    if !every_ok {
        return Err("the repeat interval must be at least 1".to_owned());
    }
    if matches!(s.repeat, Repeat::Weekly { days, .. } if days >= 128) {
        return Err("weekdays are Monday to Sunday".to_owned());
    }
    if s.reminders.len() > MAX_REMINDERS || s.reminders.iter().any(|m| *m > MAX_REMINDER_MIN) {
        return Err(format!(
            "at most {MAX_REMINDERS} reminders, none more than four weeks ahead"
        ));
    }
    match s.ends {
        Ends::On(last) if last < s.start.date => Err("the end date is before the start".to_owned()),
        Ends::After(n) if n == 0 || n > MAX_AFTER => Err(format!(
            "the number of occurrences must be 1 to {MAX_AFTER}"
        )),
        _ => Ok(()),
    }
}
