//! The first card of the homework dialog: the heading, title, course, due date, estimate and priority.

use eframe::egui::{self, RichText};
use studyfrog_calendar::homework::HomeworkPriority;

use crate::homework_form::{HomeworkEdit, HomeworkForm};
use crate::homework_msg::HomeworkMsg;
use crate::model::ui_language::label;
use crate::msg::Msg;
use crate::state::State;

/// Queues an edit to the homework form.
fn edit(out: &mut Vec<Msg>, e: HomeworkEdit) {
    out.push(Msg::Homework(HomeworkMsg::Edit(e)));
}

/// The catalogue key of a priority, as the form's buttons show it.
fn priority_key(p: HomeworkPriority) -> &'static str {
    match p {
        HomeworkPriority::Low => "calendar-homework-priority-low",
        HomeworkPriority::Medium => "calendar-homework-priority-medium",
        HomeworkPriority::High => "calendar-homework-priority-high",
    }
}

/// The heading, title, course, due date, estimate and priority fields of the dialog.
pub(super) fn fields(state: &State, form: &HomeworkForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    ui.set_width(ui.available_width());
    let heading_key = if form.existing.is_some() {
        "calendar-homework-form-edit-heading"
    } else {
        "calendar-homework-form-new-heading"
    };
    ui.label(RichText::new(label(lang, heading_key)).strong());
    ui.horizontal(|ui| {
        ui.label(label(lang, "calendar-homework-form-title"));
        let mut title = form.title.clone();
        if ui
            .add(egui::TextEdit::singleline(&mut title).desired_width(320.0))
            .changed()
        {
            edit(out, HomeworkEdit::Title(title));
        }
    });
    ui.horizontal(|ui| {
        ui.label(label(lang, "calendar-homework-form-course"));
        let no_course = label(lang, "calendar-homework-form-no-course");
        let current = state
            .vault
            .as_ref()
            .and_then(|v| {
                v.overview
                    .stacks
                    .iter()
                    .find(|s| Some(s.uid) == form.course)
            })
            .map_or_else(|| no_course.as_ref().to_owned(), |s| s.title.clone());
        egui::ComboBox::from_id_salt("homework-course")
            .selected_text(current)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(form.course.is_none(), no_course)
                    .clicked()
                {
                    edit(out, HomeworkEdit::Course(None));
                }
                let stacks = state.vault.as_ref().map(|v| v.overview.stacks.as_slice());
                for stack in stacks.unwrap_or_default() {
                    let picked = form.course == Some(stack.uid);
                    if ui.selectable_label(picked, &stack.title).clicked() {
                        edit(out, HomeworkEdit::Course(Some(stack.uid)));
                    }
                }
            });
    });
    ui.horizontal(|ui| {
        ui.label(label(lang, "calendar-homework-form-due"));
        let mut date = form.due_date.clone();
        let date_edit = egui::TextEdit::singleline(&mut date)
            .hint_text(label(lang, "calendar-homework-form-date-hint"))
            .desired_width(110.0);
        if ui.add(date_edit).changed() {
            edit(out, HomeworkEdit::DueDate(date));
        }
        let mut time = form.due_time.clone();
        let time_edit = egui::TextEdit::singleline(&mut time)
            .hint_text(label(lang, "calendar-homework-form-time-hint"))
            .desired_width(64.0);
        if ui.add(time_edit).changed() {
            edit(out, HomeworkEdit::DueTime(time));
        }
    });
    ui.horizontal(|ui| {
        ui.label(label(lang, "calendar-homework-form-estimate"));
        let mut minutes = form.estimate_min;
        let suffix = format!(" {}", label(lang, "calendar-homework-form-min-unit"));
        if ui
            .add(egui::Slider::new(&mut minutes, 5..=600).suffix(suffix))
            .changed()
        {
            edit(out, HomeworkEdit::Estimate(minutes));
        }
    });
    ui.horizontal(|ui| {
        ui.label(label(lang, "calendar-homework-form-priority"));
        for p in [
            HomeworkPriority::Low,
            HomeworkPriority::Medium,
            HomeworkPriority::High,
        ] {
            if ui
                .selectable_label(form.priority == p, label(lang, priority_key(p)))
                .clicked()
            {
                edit(out, HomeworkEdit::Priority(p));
            }
        }
    });
}
