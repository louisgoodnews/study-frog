//! Pure text formatters for calendar and homework reminders.

use studyfrog_calendar::homework_reminders::DueHomeworkReminder;
use studyfrog_calendar::reminders::DueReminder;
use studyfrog_core::civil::format_minute;

use crate::model::ui_language::LangState;

#[path = "text_src.rs"]
mod text_src;
use self::text_src::{Src, args_of, count_of, text_of};

/// The lead of a calendar entry, as the time before it starts: "in 15 min", "in 2 h", "in 1 day".
fn lead_text_with(src: Src<'_>, minutes: u32) -> String {
    match minutes {
        0 => text_of(src, "reports-cmrr-now"),
        1..=59 => args_of(
            src,
            "calendar-reminder-in-min",
            &[("min", &minutes.to_string())],
        ),
        60..=1439 => args_of(
            src,
            "calendar-reminder-in-hours",
            &[("hours", &(minutes / 60).to_string())],
        ),
        _ => count_of(
            src,
            "calendar-reminder-in-days",
            "n",
            (minutes / 1440) as usize,
        ),
    }
}

/// The lead of a calendar entry formatted in `lang`.
pub fn lead_text_lang(lang: &LangState, minutes: u32) -> String {
    lead_text_with(Src::Lang(lang), minutes)
}

/// The time left before a due time, formatted using `src`.
fn left_text_with(src: Src<'_>, minutes: u32) -> String {
    match minutes {
        0..=59 => args_of(
            src,
            "calendar-homework-estimate-min",
            &[("min", &minutes.to_string())],
        ),
        60..=1439 => match minutes % 60 {
            0 => args_of(
                src,
                "calendar-homework-estimate-h",
                &[("hours", &(minutes / 60).to_string())],
            ),
            m => args_of(
                src,
                "calendar-homework-estimate-h-min",
                &[
                    ("hours", &(minutes / 60).to_string()),
                    ("min", &m.to_string()),
                ],
            ),
        },
        _ => count_of(src, "reports-retention-day", "n", (minutes / 1440) as usize),
    }
}

/// The time left before a due time: "45 min", "1 h 8 min", "11 h", "1 day".
pub fn left_text(minutes: u32) -> String {
    left_text_with(Src::Frame, minutes)
}

/// The time left before a due time formatted in `lang`.
pub fn left_text_lang(lang: &LangState, minutes: u32) -> String {
    left_text_with(Src::Lang(lang), minutes)
}

/// Formats one reminder using `src`.
fn reminder_text_with(src: Src<'_>, r: &DueReminder) -> String {
    let date = studyfrog_core::civil::format_date(r.date);
    let at = format_minute(r.start_minute);
    let lead = lead_text_with(src, r.minutes_before);
    args_of(
        src,
        "calendar-reminder-line",
        &[
            ("title", &r.title),
            ("lead", &lead),
            ("date", &date),
            ("time", &at),
        ],
    )
}

/// The words of one reminder: "Due: Exam prep (in 1 day, 2027-03-01 09:00)".
pub fn reminder_text(r: &DueReminder) -> String {
    reminder_text_with(Src::Frame, r)
}

/// The words of one reminder formatted in `lang`.
pub fn reminder_text_lang(lang: &LangState, r: &DueReminder) -> String {
    reminder_text_with(Src::Lang(lang), r)
}

/// Formats one homework reminder using `src`.
fn homework_text_with(src: Src<'_>, r: &DueHomeworkReminder) -> String {
    let date = studyfrog_core::civil::format_date(r.due.date);
    let at = format_minute(r.due.minute);
    let left = left_text_with(src, r.remaining_min);
    args_of(
        src,
        "calendar-reminder-homework-line",
        &[
            ("title", &r.title),
            ("left", &left),
            ("date", &date),
            ("time", &at),
        ],
    )
}

/// The words of one homework reminder, saying the time left before the due time, not the lead it
/// fired at: "Homework: Kurzquiz (due in 1 h 8 min, 2026-11-23 22:30)".
pub fn homework_text(r: &DueHomeworkReminder) -> String {
    homework_text_with(Src::Frame, r)
}

/// The words of one homework reminder formatted in `lang`.
pub fn homework_text_lang(lang: &LangState, r: &DueHomeworkReminder) -> String {
    homework_text_with(Src::Lang(lang), r)
}
