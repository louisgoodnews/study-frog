//! The timetable entry form.
use super::*;
use crate::model::ui_language::label;

/// Punctuation separator between hour and minute inputs.
const TIME_COLON: &str = ":";

/// Draws the form for a timetable entry, a new lecture or an edit of an existing one, with its fields and any error.
pub(in crate::view::calendar_timetable) fn draw_form(
    state: &State,
    form: &TimetableForm,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let lang = &state.lang;
    let pal = palette_of(ui);
    let mut draft = form.clone();

    let heading_key = if form.id.is_some() {
        "calendar-timetable-edit-heading"
    } else {
        "calendar-timetable-new-heading"
    };
    ui.heading(label(lang, heading_key));
    ui.add_space(8.0);

    if let Some(err) = &state.planner.timetable_error {
        ui.label(RichText::new(err).color(pal.danger));
        ui.add_space(4.0);
    }

    home_hero::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(label(lang, "calendar-timetable-course-title"));
            ui.text_edit_singleline(&mut draft.title);
        });

        ui.horizontal(|ui| {
            ui.label(label(lang, "calendar-timetable-day"));
            egui::ComboBox::from_id_salt("tt-day")
                .selected_text(weekday_name(lang, draft.day_of_week))
                .show_ui(ui, |ui| {
                    for d in 0..7 {
                        ui.selectable_value(&mut draft.day_of_week, d, weekday_name(lang, d));
                    }
                });
        });

        ui.horizontal(|ui| {
            ui.label(label(lang, "calendar-timetable-start-time"));
            ui.add(egui::DragValue::new(&mut draft.start_hour).range(0..=23));
            ui.label(TIME_COLON);
            ui.add(egui::DragValue::new(&mut draft.start_minute).range(0..=59));
            ui.label(label(lang, "calendar-timetable-duration"));
            ui.add(egui::DragValue::new(&mut draft.duration_min).range(15..=480));
        });

        ui.horizontal(|ui| {
            ui.label(label(lang, "calendar-timetable-location"));
            ui.text_edit_singleline(&mut draft.location);
        });

        ui.horizontal(|ui| {
            ui.label(label(lang, "calendar-timetable-instructor-label"));
            ui.text_edit_singleline(&mut draft.instructor);
        });

        ui.horizontal(|ui| {
            ui.label(label(lang, "calendar-timetable-linked-stack"));
            let none_label = label(lang, "calendar-timetable-none");
            let cur_title = stack_title(state, draft.stack_uid)
                .unwrap_or_else(|| none_label.as_ref().to_owned());
            egui::ComboBox::from_id_salt("tt-stack")
                .selected_text(cur_title)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut draft.stack_uid, None, none_label);
                    if let Some(v) = &state.vault {
                        for s in &v.overview.stacks {
                            ui.selectable_value(&mut draft.stack_uid, Some(s.uid), &s.title);
                        }
                    }
                });
        });

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if kit::primary_button(ui, &label(lang, "calendar-timetable-save"))
                .on_hover_text(label(lang, "calendar-timetable-save-hint"))
                .clicked()
            {
                let res = crate::timetable_form::timetable_from_form(&draft);
                if let Ok(entry) = res {
                    out.push(Msg::Plan(PlanMsg::SaveTimetable(entry)));
                }
            }
            if ui
                .button(label(lang, "calendar-timetable-cancel"))
                .on_hover_text(label(lang, "calendar-timetable-cancel-hint"))
                .clicked()
            {
                out.push(Msg::Plan(PlanMsg::CloseTimetableForm));
            }
        });
    });
}
