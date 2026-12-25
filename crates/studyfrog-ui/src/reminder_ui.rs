//! Reminders arriving while the app is open, for calendar entries and homework deadlines alike: a
//! toast each, and a line in the notification list. Pure.
use crate::effect::EffectVault;

use studyfrog_calendar::homework_reminders::DueHomeworkReminder;
use studyfrog_calendar::reminders::{DueAll, DueReminder};

use crate::effect::Effect;
use crate::modal_types::{Toast, ToastAction};
use crate::model::ui_language::{label, label_args};
use crate::notify::NotifyTarget;
use crate::state::{Notice, NoticeKind, Screen, State};

mod text;
pub use text::{
    homework_text, homework_text_lang, lead_text_lang, left_text, left_text_lang, reminder_text,
    reminder_text_lang,
};

/// How many ticks (about a second each) pass between two looks at the calendar.
pub const CHECK_EVERY: u32 = 30;

/// Count ticks while a vault is open and ask for a calendar check on the first and every
/// [`CHECK_EVERY`]th one.
pub fn tick(state: &mut State) -> Vec<Effect> {
    if state.vault.is_none() {
        return Vec::new();
    }
    let due_now = state.reminder_ticks.is_multiple_of(CHECK_EVERY);
    state.reminder_ticks = state.reminder_ticks.wrapping_add(1);
    if due_now {
        vec![Effect::Vault(EffectVault::CheckReminders)]
    } else {
        Vec::new()
    }
}

/// Show what came due: a toast and a notification each. A failure is shown too, so a broken
/// calendar does not fail silently.
pub fn arrived(state: &mut State, result: Result<DueAll, String>) -> Vec<Effect> {
    match result {
        Ok(all) => {
            let mut effects = show_sessions(state, &all.sessions);
            effects.extend(show_homework(state, &all.homework));
            effects
        }
        Err(e) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: label_args(
                    &state.lang,
                    "calendar-reminder-check-failed",
                    &[("error", &e)],
                ),
            });
            Vec::new()
        }
    }
}

/// Shows a toast and a notification for each due calendar reminder, both leading to the calendar.
fn show_sessions(state: &mut State, list: &[DueReminder]) -> Vec<Effect> {
    let title = label(&state.lang, "calendar-reminder-title").into_owned();
    let details: Vec<String> = list
        .iter()
        .map(|r| reminder_text_lang(&state.lang, r))
        .collect();
    for detail in &details {
        state.toasts.push(Toast {
            title: title.clone(),
            detail: detail.clone(),
            action: ToastAction::OpenCalendar,
            expires_ms: None,
        });
    }
    let mut effects = Vec::new();
    for detail in details {
        let text = label_args(
            &state.lang,
            "calendar-reminder-notify",
            &[("detail", &detail)],
        );
        let target = Some(NotifyTarget::Screen(Screen::Calendar));
        effects.extend(crate::notify::push_in_place(
            state,
            (NoticeKind::Info, text),
            target,
        ));
    }
    effects
}

/// Shows a toast and a notification for each due homework reminder, both leading to the calendar.
fn show_homework(state: &mut State, list: &[DueHomeworkReminder]) -> Vec<Effect> {
    let title = label(&state.lang, "calendar-reminder-homework-title").into_owned();
    let details: Vec<String> = list
        .iter()
        .map(|r| homework_text_lang(&state.lang, r))
        .collect();
    for detail in &details {
        state.toasts.push(Toast {
            title: title.clone(),
            detail: detail.clone(),
            action: ToastAction::OpenCalendar,
            expires_ms: None,
        });
    }
    let mut effects = Vec::new();
    for detail in details {
        let text = label_args(
            &state.lang,
            "calendar-reminder-homework-notify",
            &[("detail", &detail)],
        );
        let target = Some(NotifyTarget::Screen(Screen::Calendar));
        effects.extend(crate::notify::push_in_place(
            state,
            (NoticeKind::Info, text),
            target,
        ));
    }
    effects
}
