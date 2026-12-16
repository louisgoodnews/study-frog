//! Applying one edit to a session form: each edit sets its field and leaves the other fields as they were.

use super::types::{FormEdit, SessionForm};

/// Apply one edit.
pub fn apply_form_edit(f: SessionForm, edit: FormEdit) -> SessionForm {
    match edit {
        FormEdit::Title(title) => SessionForm { title, ..f },
        FormEdit::Date(date) => SessionForm { date, ..f },
        FormEdit::Time(time) => SessionForm { time, ..f },
        FormEdit::Duration(duration) => SessionForm { duration, ..f },
        FormEdit::Stack(stack) => SessionForm { stack, ..f },
        FormEdit::Repeat(repeat) => SessionForm { repeat, ..f },
        FormEdit::Every(every) => SessionForm { every, ..f },
        FormEdit::Day(i, on) => SessionForm {
            days: if on {
                f.days | (1 << i)
            } else {
                f.days & !(1 << i)
            },
            ..f
        },
        FormEdit::Ends(ends) => SessionForm { ends, ..f },
        FormEdit::EndsValue(ends_value) => SessionForm { ends_value, ..f },
        FormEdit::Notes(notes) => SessionForm { notes, ..f },
        FormEdit::Kind(kind) => SessionForm { kind, ..f },
        FormEdit::Reminder(m) => SessionForm {
            reminders: crate::modal_form::toggled(&f.reminders, m),
            ..f
        },
    }
}
