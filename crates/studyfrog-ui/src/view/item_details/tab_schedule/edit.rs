//! The due-date editor of the Schedule tab: a date field, and the buttons that set or clear the date.
use eframe::egui;
use studyfrog_core::civil::{add_days, format_date, parse_date};

use crate::editor::Editor;
use crate::model::ui_language::label;
use crate::msg::Msg;
use crate::plan_msg::PlanMsg;
use crate::state::State;
use crate::view::date_picker::{date_field, today_of};

/// The due date field, and the buttons that set the date a week ahead or clear it.
pub(super) fn edit_section(
    state: &State,
    e: &Editor,
    ui: &mut egui::Ui,
    dl: Option<&studyfrog_calendar::session::Session>,
    today: studyfrog_core::civil::Date,
    out: &mut Vec<Msg>,
) {
    let lang = &state.lang;
    let cur_str = dl.map_or(String::new(), |s| format_date(s.start.date));
    let field_label = label(lang, "ui-items-schedule-due-date");
    if let Some(new_text) = date_field(ui, &field_label, &cur_str, today_of(state)) {
        let trimmed = new_text.trim();
        if trimmed.is_empty() {
            if dl.is_some() {
                out.push(Msg::Plan(PlanMsg::SetStackDueDate {
                    stack: e.uid,
                    date: None,
                    reminders: Vec::new(),
                }));
            }
        } else if let Some(date) = parse_date(trimmed) {
            let reminders = dl.map_or_else(|| vec![1440], |s| s.reminders.clone());
            out.push(Msg::Plan(PlanMsg::SetStackDueDate {
                stack: e.uid,
                date: Some(date),
                reminders,
            }));
        }
    }

    ui.horizontal(|ui| {
        if dl.is_none()
            && ui
                .button(label(lang, "ui-items-schedule-set-week"))
                .on_hover_text(label(lang, "ui-items-schedule-set-week-hint"))
                .clicked()
        {
            out.push(Msg::Plan(PlanMsg::SetStackDueDate {
                stack: e.uid,
                date: Some(add_days(today, 7)),
                reminders: vec![1440],
            }));
        }
        if dl.is_some()
            && ui
                .button(label(lang, "ui-items-schedule-clear"))
                .on_hover_text(label(lang, "ui-items-schedule-clear-hint"))
                .clicked()
        {
            out.push(Msg::Plan(PlanMsg::SetStackDueDate {
                stack: e.uid,
                date: None,
                reminders: Vec::new(),
            }));
        }
    });
}
