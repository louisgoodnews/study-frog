//! Setting or changing a stack's due date: it opens the calendar form on the stack's deadline entry
//! (or on a new one), so the date picker and the reminders are the same as anywhere else. Pure.
use crate::effect::EffectPlanner;

use studyfrog_calendar::session::{EventKind, Session};
use studyfrog_core::civil::{Date, add_days};
use studyfrog_core::uid::Uid;

use crate::effect::Effect;
use crate::model::ui_language::{label, label_args};
use crate::nav::navigate_in_place;
use crate::planner::Planner;
use crate::session_form::{SessionForm, form_from, form_new};
use crate::state::{Screen, State};

/// How far ahead a new due date starts out.
const DEFAULT_DAYS_AHEAD: i64 = 7;

/// The deadline entry of a stack, if it has one.
pub fn deadline_of(sessions: &[Session], stack: Uid) -> Option<&Session> {
    sessions
        .iter()
        .find(|s| s.kind == EventKind::Deadline && s.stack == Some(stack))
}

/// Builds the default title for a stack's deadline entry.
fn deadline_title(state: &State, stack: Uid) -> String {
    state
        .vault
        .iter()
        .flat_map(|v| v.overview.stacks.iter())
        .find(|s| s.uid == stack)
        .map_or_else(
            || label(&state.lang, "calendar-homework-form-due").into_owned(),
            |s| {
                label_args(
                    &state.lang,
                    "calendar-deadline-titled",
                    &[("title", &s.title)],
                )
            },
        )
}

/// Builds the default deadline form for a stack: titled after it, a 15-minute deadline with a one-day reminder, due a set number of days from today.
fn blank(state: &State, stack: Uid, today: Date) -> SessionForm {
    let title = deadline_title(state, stack);
    SessionForm {
        title,
        stack: Some(stack),
        kind: EventKind::Deadline,
        duration: "15".to_owned(),
        reminders: vec![1440],
        ..form_new(add_days(today, DEFAULT_DAYS_AHEAD))
    }
}

/// Go to the calendar with the stack's deadline in the form.
pub(crate) fn open_in_place(state: &mut State, stack: Uid) -> Vec<Effect> {
    let today = state.home.as_ref().map_or(state.planner.today, |h| h.today);
    let form = match deadline_of(&state.planner.sessions, stack) {
        Some(s) => form_from(s),
        None => blank(state, stack, today),
    };
    *state.planner = Planner {
        form: Some(form),
        form_error: None,
        ..(*state.planner).clone()
    };
    navigate_in_place(state, Screen::Calendar)
}

/// Set, update or clear a stack's due date directly without leaving the current screen.
pub fn set_due_date(
    state: &mut State,
    stack: Uid,
    date: Option<Date>,
    mut reminders: Vec<u32>,
) -> Vec<Effect> {
    let existing = deadline_of(&state.planner.sessions, stack).cloned();
    match (existing, date) {
        (Some(mut session), Some(d)) => {
            reminders.sort_unstable();
            reminders.dedup();
            session.start.date = d;
            session.reminders = reminders;
            vec![Effect::Planner(EffectPlanner::SaveSession(session))]
        }
        (None, Some(d)) => {
            if reminders.is_empty() {
                reminders.push(1440);
            }
            reminders.sort_unstable();
            reminders.dedup();
            let title = deadline_title(state, stack);
            let session = Session {
                id: Uid(0),
                title,
                stack: Some(stack),
                start: studyfrog_core::civil::LocalTime {
                    date: d,
                    minute: studyfrog_service::track::DEFAULT_DUE_MINUTE,
                },
                duration_min: 15,
                repeat: studyfrog_calendar::session::Repeat::Never,
                ends: studyfrog_calendar::session::Ends::Forever,
                cancelled: Vec::new(),
                notes: String::new(),
                kind: EventKind::Deadline,
                reminders,
            };
            vec![Effect::Planner(EffectPlanner::SaveSession(session))]
        }
        (Some(entry), None) => vec![Effect::Planner(EffectPlanner::DeleteSession(entry.id))],
        (None, None) => Vec::new(),
    }
}
