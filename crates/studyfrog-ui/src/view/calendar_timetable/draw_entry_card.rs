use super::*;
use crate::model::ui_language::{label, label_args};

/// Keys for short weekday names in the timetable panel, Monday first.
const WEEKDAY_SHORT_KEYS: [&str; 7] = [
    "calendar-weekday-short-mon",
    "calendar-weekday-short-tue",
    "calendar-weekday-short-wed",
    "calendar-weekday-short-thu",
    "calendar-weekday-short-fri",
    "calendar-weekday-short-sat",
    "calendar-weekday-short-sun",
];

/// Draws the card of one timetable entry with its class pill, time span and stack.
pub(in super::super) fn draw_entry_card(
    state: &State,
    entry: &TimetableEntry,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let lang = &state.lang;
    let pal = palette_of(ui);
    let end_min = entry.start_minute + entry.duration_min;
    let time_span = format!(
        "{}–{}",
        format_minute(entry.start_minute),
        format_minute(end_min % 1440)
    );
    let stack_name = stack_title(state, entry.stack_uid);

    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            kit::pill(ui, &label(lang, "calendar-timetable-class"), pal.accent);
            ui.label(RichText::new(&entry.title).strong());
            ui.label(
                RichText::new(label_args(
                    lang,
                    "calendar-timetable-time-span",
                    &[
                        ("span", &time_span),
                        ("duration", &entry.duration_min.to_string()),
                    ],
                ))
                .weak(),
            );
        });

        let mut meta = Vec::new();
        if let Some(loc) = &entry.location {
            meta.push(label_args(
                lang,
                "calendar-timetable-room",
                &[("room", loc)],
            ));
        }
        if let Some(inst) = &entry.instructor {
            meta.push(label_args(
                lang,
                "calendar-timetable-instructor",
                &[("instructor", inst)],
            ));
        }
        if let Some(st) = &stack_name {
            meta.push(label_args(
                lang,
                "calendar-day-stack-info",
                &[("stack", st)],
            ));
        }
        if !meta.is_empty() {
            ui.label(RichText::new(meta.join("  ·  ")).color(pal.text_weak));
        }

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if let Some(stack_id) = entry.stack_uid {
                let clicked = ui
                    .button(label(lang, "calendar-reviews-rehearse-stack"))
                    .on_hover_text(label(lang, "calendar-reviews-rehearse-stack-hint"))
                    .clicked();
                if clicked {
                    out.push(Msg::Plan(PlanMsg::Rehearse(stack_id)));
                }
            }
            if ui
                .small_button(label(lang, "calendar-day-edit"))
                .on_hover_text(label(lang, "calendar-day-edit-hint"))
                .clicked()
            {
                out.push(Msg::Plan(PlanMsg::OpenTimetableForm(Some(entry.clone()))));
            }
            if ui
                .small_button(label(lang, "calendar-day-delete"))
                .on_hover_text(label(lang, "calendar-timetable-delete-hint"))
                .clicked()
            {
                out.push(Msg::Plan(PlanMsg::DeleteTimetable(entry.id)));
            }
        });
    });
    ui.add_space(4.0);
}

/// The weekly timetable, one heading per weekday that has lessons.
pub(in super::super) fn timetable_panel(state: &State, ui: &mut egui::Ui) {
    let lang = &state.lang;
    ui.label(RichText::new(label(lang, "calendar-timetable-panel-title")).strong());
    let entries = &state.planner.timetable;
    if entries.is_empty() {
        ui.label(label(lang, "calendar-timetable-empty"));
        return;
    }
    for (day, _) in DAY_NAMES.iter().enumerate() {
        let lessons = lessons_on_weekday(entries, day as u8);
        if lessons.is_empty() {
            continue;
        }
        ui.add_space(4.0);
        let day_label = WEEKDAY_SHORT_KEYS.get(day).map_or("", |k| *k);
        ui.label(RichText::new(label(lang, day_label)).strong());
        for lesson in lessons {
            ui.label(lesson_label(lesson));
        }
    }
}
