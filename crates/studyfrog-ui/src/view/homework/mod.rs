//! The homework planner screen (STORY-0167): status tabs, the list with urgency and countdowns,
//! and the create and edit dialog.

mod chips;
mod labels;
mod row;

use eframe::egui::{self};
use studyfrog_calendar::homework::HomeworkItem;
use studyfrog_calendar::homework_query::{planner_order, tab_filter};
use studyfrog_core::civil::LocalTime;

use crate::model::ui_language::label;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::calendar_timetable::timetable_panel;
use crate::view::{home_hero, homework_form_view, homework_header};

pub(crate) use self::labels::course_name;
pub use self::labels::estimate_text;

use self::chips::subject_chips;
use self::row::row;

/// Below this width the timetable goes above the list instead of beside it.
const SIDE_BY_SIDE_MIN_WIDTH: f32 = 640.0;

/// Draw the homework screen.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let _timer = studyfrog_debugging::timed("ui", "homework draw");
    studyfrog_logging::debug!("homework shown");
    let clock = state.planner.homework_now;
    homework_header::headline(state, clock, ui);
    ui.add_space(8.0);
    let Some(now) = clock else {
        ui.label(label(&state.lang, "calendar-homework-loading"));
        return;
    };
    let pal = palette_of(ui);
    if let Some(e) = &state.planner.homework_ui.error {
        ui.colored_label(pal.danger, e);
    }
    homework_header::tab_row(state, ui, out);
    subject_chips(state, ui, out);
    ui.add_space(8.0);
    if let Some(form) = &state.planner.homework_ui.form {
        // Scrolls when the window is short, so the delete row and the buttons below the fields stay reachable.
        let height = ui.available_height().min(480.0);
        egui::ScrollArea::vertical()
            .id_salt("homework-dialog")
            .max_height(height)
            .auto_shrink([false, true])
            .show(ui, |ui| homework_form_view::draw(state, form, ui, out));
        ui.add_space(8.0);
    }
    let ui_state = &state.planner.homework_ui;
    let filter = tab_filter(ui_state.tab, ui_state.subject);
    let items = planner_order(&state.planner.homework, &filter, now);
    if ui.available_width() >= SIDE_BY_SIDE_MIN_WIDTH {
        ui.columns(2, |cols| {
            list(state, &items, now, &mut cols[0], out);
            timetable_card(state, &mut cols[1]);
        });
    } else {
        egui::ScrollArea::vertical()
            .id_salt("homework-timetable")
            .max_height(200.0)
            .auto_shrink([false, true])
            .show(ui, |ui| timetable_card(state, ui));
        ui.add_space(8.0);
        list(state, &items, now, ui, out);
    }
}

/// The timetable of the lessons, on a card of its own beside the list (its layout is the Calendar's).
fn timetable_card(state: &State, ui: &mut egui::Ui) {
    home_hero::card_filling(ui, |ui| {
        ui.set_width(ui.available_width());
        timetable_panel(state, ui);
    });
}

/// The filtered items, with the urgency and the lessons on each due date.
fn list(
    state: &State,
    items: &[HomeworkItem],
    now: LocalTime,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    if items.is_empty() {
        home_hero::card_filling(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(label(&state.lang, "calendar-homework-empty"));
        });
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt("homework-list")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for item in items {
                row(state, item, now, ui, out);
            }
        });
}
