use super::*;
use crate::model::ui_language::{label, label_args};

/// The catalogue keys for the months, from January to December.
const MONTH_KEYS: [&str; 12] = [
    "calendar-month-1",
    "calendar-month-2",
    "calendar-month-3",
    "calendar-month-4",
    "calendar-month-5",
    "calendar-month-6",
    "calendar-month-7",
    "calendar-month-8",
    "calendar-month-9",
    "calendar-month-10",
    "calendar-month-11",
    "calendar-month-12",
];

/// The catalogue keys for the weekday abbreviations, starting with Monday.
const DAY_KEYS: [&str; 7] = [
    "calendar-weekday-short-mon",
    "calendar-weekday-short-tue",
    "calendar-weekday-short-wed",
    "calendar-weekday-short-thu",
    "calendar-weekday-short-fri",
    "calendar-weekday-short-sat",
    "calendar-weekday-short-sun",
];

/// The number of event chips shown in one day cell before the rest are left out.
pub(in super::super) const CHIPS: usize = 3;

/// Pushes a plan message onto the output.
pub(in super::super) fn plan(out: &mut Vec<Msg>, m: PlanMsg) {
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
pub(in super::super) fn month_label(state: &State) -> String {
    let m = state.planner.month;
    let month_name = label(&state.lang, MONTH_KEYS[usize::from(m.1) - 1]);
    label_args(
        &state.lang,
        "calendar-month-year",
        &[("month", &month_name), ("year", &m.0.to_string())],
    )
}

/// Draws the month grid of the calendar with its navigation and day cells, for the whole calendar or for one stack.
pub fn month(state: &State, scope: Option<Uid>, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = &state.planner;
    let lang = &state.lang;
    ui.horizontal_wrapped(|ui| {
        // The whole calendar shows its period on the headline; a stack's calendar shows it here.
        if scope.is_some() {
            ui.strong(month_label(state));
            ui.add_space(12.0);
        }
        if ui
            .button(label(lang, "calendar-grid-prev-month"))
            .on_hover_text(label(lang, "calendar-grid-prev-month-hint"))
            .clicked()
        {
            plan(out, PlanMsg::Month(-1));
        }
        if ui
            .button(label(lang, "calendar-grid-next-month"))
            .on_hover_text(label(lang, "calendar-grid-next-month-hint"))
            .clicked()
        {
            plan(out, PlanMsg::Month(1));
        }
        if ui
            .button(label(lang, "calendar-grid-today"))
            .on_hover_text(label(lang, "calendar-grid-today-hint"))
            .clicked()
        {
            plan(out, PlanMsg::Today);
        }
    });
    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
    let width = ((ui.available_width() - 6.0 * 4.0) / 7.0).max(44.0);
    let height = ((ui.available_height() - 24.0 - 6.0 * 4.0) / 6.0).clamp(64.0, 160.0);
    ui.horizontal(|ui| {
        for key in DAY_KEYS {
            ui.add_sized(
                [width, 18.0],
                egui::Label::new(RichText::new(label(lang, key)).strong()),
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
