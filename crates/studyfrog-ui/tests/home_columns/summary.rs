//! The home summary with long titles that the column bounds tests draw.
use studyfrog_calendar::session::EventKind;
use studyfrog_core::plan::ItemKind;
use studyfrog_core::uid::Uid;
use studyfrog_service::home::{HomeSummary, StackDue, TodaySession, Upcoming};
use studyfrog_store::home::RunRow;
use studyfrog_store::overview::ItemRow;

const DAY: i64 = 86_400_000;

const LONG_DUE: &str = "Was passiert mit der Iteminformationsfunktion I_iv, wenn die Differenz zwischen Personenparameter und Itemschwierigkeit zunimmt?";
const LONG_UPCOMING: &str =
    "Klausur Psychologische Diagnostik und probabilistische Testtheorie mit praktischem Teil";
const LONG_RECENT: &str = "Probabilistische Testtheorien (PTT) sind wie ein intelligentes Messinstrument fuer latente Merkmale";

/// The summary of the home screen, with long titles in every column.
pub fn long_summary() -> HomeSummary {
    HomeSummary {
        now_ms: 10 * DAY,
        today: studyfrog_core::civil::date_new(2026, 11, 26).unwrap(),
        hour: 10,
        ready_today: 5,
        due_now: 3,
        new_items: 2,
        reviews_today: 4,
        streak_days: 3,
        stacks: vec![StackDue {
            uid: Uid(5),
            folder: "ptt".into(),
            title: "Probabilistische Testtheorien und psychologische Diagnostik".into(),
            due: 17,
            new: 56,
        }],
        attention: Vec::new(),
        due_items: vec![ItemRow {
            uid: Uid(8),
            title: LONG_DUE.into(),
            kind: ItemKind::Card,
            path: "ptt/a.md".into(),
            due: Some(studyfrog_core::time::UnixMs(8 * DAY)),
            status: studyfrog_core::status::Status::New,
        }],
        upcoming: vec![Upcoming {
            title: LONG_UPCOMING.into(),
            kind: EventKind::Exam,
            date: studyfrog_core::civil::date_new(2026, 11, 30).unwrap(),
            start_minute: 600,
        }],
        sessions_today: vec![TodaySession {
            title: "Wiederholung Diagnostik".into(),
            start_minute: 600,
            duration_min: 45,
            stack: Some("Probabilistische Testtheorien".into()),
        }],
        recent_items: vec![ItemRow {
            uid: Uid(7),
            title: LONG_RECENT.into(),
            kind: ItemKind::Note,
            path: "ptt/b.md".into(),
            due: None,
            status: studyfrog_core::status::Status::New,
        }],
        recent_runs: vec![RunRow {
            uid: Uid(9),
            mode: "flip".into(),
            state: "finished".into(),
            started_ms: 7 * DAY,
            rated: 14,
            skipped: 0,
        }],
    }
}
