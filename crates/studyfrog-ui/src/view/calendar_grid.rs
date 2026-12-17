//! The month grid of the calendar: a header, six weeks of day cells with the entries as coloured chips.
mod rest;
use rest::*;

use eframe::egui::{self, Align2, Color32, Rect, RichText, Role, Sense, Stroke, WidgetInfo, vec2};
use studyfrog_calendar::session::{EventKind, Occurrence, Session};
use studyfrog_core::civil::{Date, format_date};
use studyfrog_core::uid::Uid;

use crate::msg::Msg;
use crate::planner::{PlanMsg, grid_of};
use crate::state::State;
use crate::theme::{Palette, palette_of, tint};
use crate::view::calendar_reviews;
use crate::view::homework_marks;

/// The English month names, from January to December.
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
/// The weekday abbreviations, starting with Monday.
const DAY_NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
/// The number of event chips shown in one day cell before the rest are left out.
const CHIPS: usize = 3;

/// Pushes a plan message onto the output.
fn plan(out: &mut Vec<Msg>, m: PlanMsg) {
    out.push(Msg::Plan(m));
}

/// The colour an entry kind is drawn in.
pub fn kind_color(p: &Palette, kind: EventKind) -> Color32 {
    match kind {
        EventKind::Study => p.accent,
        EventKind::Task => p.success,
        EventKind::Appointment => p.alt,
        EventKind::Exam => p.danger,
        EventKind::Deadline => p.warning,
    }
}

/// The shown month as words, such as "November 2026".
pub(super) fn month_label(state: &State) -> String {
    let m = state.planner.month;
    format!("{} {}", MONTHS[usize::from(m.1) - 1], m.0)
}

/// Draws the month grid of the calendar with its navigation and day cells, for the whole calendar or for one stack.
pub fn month(state: &State, scope: Option<Uid>, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = &state.planner;
    ui.horizontal_wrapped(|ui| {
        // The whole calendar shows its period on the headline; a stack's calendar shows it here.
        if scope.is_some() {
            ui.strong(month_label(state));
            ui.add_space(12.0);
        }
        if ui
            .button("Previous month")
            .on_hover_text("Goes to the month before this one.")
            .clicked()
        {
            plan(out, PlanMsg::Month(-1));
        }
        if ui
            .button("Next month")
            .on_hover_text("Goes to the month after this one.")
            .clicked()
        {
            plan(out, PlanMsg::Month(1));
        }
        if ui.button("Today").on_hover_text("Goes to today.").clicked() {
            plan(out, PlanMsg::Today);
        }
    });
    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
    let width = ((ui.available_width() - 6.0 * 4.0) / 7.0).max(44.0);
    let height = ((ui.available_height() - 24.0 - 6.0 * 4.0) / 6.0).clamp(64.0, 160.0);
    ui.horizontal(|ui| {
        for name in DAY_NAMES {
            ui.add_sized(
                [width, 18.0],
                egui::Label::new(RichText::new(name).strong()),
            );
        }
    });
    let (mut cells, mut dropped) = (Vec::new(), Vec::new());
    for week in grid_of(p.month).chunks(7) {
        ui.horizontal(|ui| {
            for day in week {
                let size = vec2(width, height);
                let (rect, more) = day_cell(state, (*day, scope), size, (ui, out));
                cells.push((*day, rect));
                dropped.extend(more);
            }
        });
    }
    calendar_reviews::resolve(&dropped, &cells, out);
}
