//! The reminder choices of the Schedule tab: each toggles one reminder time for a stack's due date.
use eframe::egui;

use crate::editor::Editor;
use crate::msg::Msg;
use crate::plan_msg::PlanMsg;
use crate::session_form::REMINDER_CHOICES;
use crate::view::image::placeholder;

/// The Remind me choices for a due date: each one toggles its reminder time on or off.
pub(super) fn reminders_section(
    e: &Editor,
    ui: &mut egui::Ui,
    session: &studyfrog_calendar::session::Session,
    out: &mut Vec<Msg>,
) {
    ui.label(placeholder("ui-items-schedule-remind-me", &[]));
    ui.horizontal_wrapped(|ui| {
        for (mins, key) in REMINDER_CHOICES {
            let active = session.reminders.contains(&mins);
            if ui.selectable_label(active, placeholder(key, &[])).clicked() {
                let mut reminders = session.reminders.clone();
                if active {
                    reminders.retain(|m| *m != mins);
                } else {
                    reminders.push(mins);
                }
                out.push(Msg::Plan(PlanMsg::SetStackDueDate {
                    stack: e.uid,
                    date: Some(session.start.date),
                    reminders,
                }));
            }
        }
    });
}
