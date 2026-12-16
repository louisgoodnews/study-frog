//! One row of the homework list: its title, urgency and countdown, the lessons on its due date, its steps and its buttons.

use eframe::egui::{self, RichText};
use studyfrog_calendar::homework::{HomeworkItem, checklist_progress};
use studyfrog_calendar::homework_query::{countdown, urgency};
use studyfrog_calendar::timetable::lessons_note;
use studyfrog_core::civil::LocalTime;

use crate::homework_msg::HomeworkMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::homework_marks::{urgency_colour, urgency_name};
use crate::view::{home_hero, kit};

use super::labels::{advance_label, priority_name};
use super::{course_name, estimate_text};

/// Queues a homework message for the update loop.
fn send(out: &mut Vec<Msg>, m: HomeworkMsg) {
    out.push(Msg::Homework(m));
}

/// Draws one homework row: the title, urgency and countdown, the lessons, the steps and the buttons.
pub(super) fn row(
    state: &State,
    item: &HomeworkItem,
    now: LocalTime,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let pal = palette_of(ui);
    let u = urgency(item, now);
    home_hero::card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(&item.title).strong());
            kit::pill(ui, urgency_name(u), urgency_colour(&pal, u));
            ui.label(countdown(item, now));
        });
        ui.label(lessons_note(&state.planner.timetable, item.due.date));
        ui.horizontal_wrapped(|ui| {
            if let Some(name) = course_name(state, item.course) {
                kit::pill(ui, &name, pal.accent);
            }
            ui.label(priority_name(item.priority));
            ui.label(format!("About {}", estimate_text(item.estimate_min)));
            let (done, total) = checklist_progress(item);
            if total > 0 {
                ui.label(format!("{done} of {total} steps done"));
            }
        });
        for (index, step) in item.checklist.iter().enumerate() {
            let mut ticked = step.done;
            if ui.checkbox(&mut ticked, &step.text).changed() {
                send(out, HomeworkMsg::ToggleStep(item.id, index));
            }
        }
        ui.horizontal(|ui| {
            if kit::quiet_button(ui, advance_label(item.status))
                .on_hover_text("Moves this item to its next status.")
                .clicked()
            {
                send(out, HomeworkMsg::Advance(item.id));
            }
            if kit::quiet_button(ui, "Edit")
                .on_hover_text("Opens this for editing.")
                .clicked()
            {
                send(out, HomeworkMsg::EditItem(item.id));
            }
        });
    });
    ui.add_space(6.0);
}
