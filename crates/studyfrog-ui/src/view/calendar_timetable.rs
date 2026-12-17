//! Timetable schedule planner for lectures and lessons (STORY-0141).
mod rest;
pub(crate) use rest::*;

mod form;
use self::form::draw_form;
use eframe::egui::{self, RichText};
use studyfrog_calendar::timetable::{DAY_NAMES, TimetableEntry, lesson_label, lessons_on_weekday};
use studyfrog_core::civil::format_minute;
use studyfrog_core::uid::Uid;

use crate::msg::Msg;
use crate::plan_msg::PlanMsg;
use crate::state::State;
use crate::theme::palette_of;
use crate::timetable_form::TimetableForm;
use crate::view::{home_hero, kit};

/// Returns the English name of a weekday index, where zero is Monday and any value above six is Sunday.
fn weekday_name(idx: u8) -> &'static str {
    match idx {
        0 => "Monday",
        1 => "Tuesday",
        2 => "Wednesday",
        3 => "Thursday",
        4 => "Friday",
        5 => "Saturday",
        _ => "Sunday",
    }
}

/// Returns the title of the stack with the given id, when the vault has it.
fn stack_title(state: &State, uid: Option<Uid>) -> Option<String> {
    let uid = uid?;
    let v = state.vault.as_ref()?;
    v.overview
        .stacks
        .iter()
        .find(|s| s.uid == uid)
        .map(|s| s.title.clone())
}

/// Draw the weekly academic timetable.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = &state.planner;

    if let Some(form) = &p.timetable_form {
        draw_form(state, form, ui, out);
        return;
    }

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Weekly Academic Timetable")
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong(),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if kit::primary_button(ui, "+ Add lecture / class")
                .on_hover_text("Adds a lecture or class to the timetable.")
                .clicked()
            {
                out.push(Msg::Plan(PlanMsg::OpenTimetableForm(None)));
            }
        });
    });

    ui.add_space(8.0);

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for day in 0..7 {
                let day_entries: Vec<&TimetableEntry> = p
                    .timetable
                    .iter()
                    .filter(|e| e.day_of_week == day)
                    .collect();

                if day >= 5 && day_entries.is_empty() {
                    continue; // Skip empty weekends
                }

                draw_day_group(state, day, &day_entries, ui, out);
            }
        });
}
