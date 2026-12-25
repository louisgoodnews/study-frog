//! The teachers and subjects section of the settings screen.

use eframe::egui::{self, ComboBox, RichText, Role, WidgetInfo};

use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::state::State;
use crate::subjects_ui::SubjectsMsg;
use crate::theme::palette_of;
use crate::view::kit;
use crate::view::widgets::text_field;

/// Pushes a subjects message onto the output.
fn send(out: &mut Vec<Msg>, m: SubjectsMsg) {
    out.push(Msg::Subjects(m));
}

/// A drop-down of the teachers (and "No teacher"), named for assistive technology.
fn teacher_picker(
    lang: &LangState,
    ui: &mut egui::Ui,
    (name, teachers): (&str, &[String]),
    current: Option<&str>,
) -> Option<Option<String>> {
    let mut picked = None;
    let no_teacher = label(lang, "ui-modals-subjects-no-teacher");
    let r = ComboBox::from_id_salt(("teacher-of", name))
        .selected_text(current.unwrap_or(no_teacher.as_ref()))
        .show_ui(ui, |ui| {
            if ui
                .selectable_label(current.is_none(), no_teacher.as_ref())
                .clicked()
            {
                picked = Some(None);
            }
            for t in teachers {
                if ui
                    .selectable_label(current == Some(t.as_str()), t)
                    .clicked()
                {
                    picked = Some(Some(t.clone()));
                }
            }
        });
    let a11y = label_args(
        lang,
        "ui-modals-subjects-teacher-of-a11y",
        &[("subject", name)],
    );
    r.response
        .widget_info(move || WidgetInfo::labeled(Role::ComboBox, true, &a11y));
    picked
}

/// The section: teachers, then subjects with their teacher.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let s = &state.subjects;
    let lang = &state.lang;
    let l = |k| label(lang, k);
    let weak = palette_of(ui).text_weak;
    kit::section(ui, &l("ui-modals-subjects-heading"));
    if let Some(e) = &s.error {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
    ui.label(RichText::new(l("ui-modals-subjects-intro")).color(weak));
    ui.add_space(4.0);
    ui.label(RichText::new(l("ui-modals-subjects-teachers")).strong());
    for t in &s.book.teachers {
        ui.horizontal(|ui| {
            ui.label(t);
            let rm = label_args(lang, "ui-modals-subjects-remove-teacher", &[("teacher", t)]);
            let hint = l("ui-modals-subjects-remove-teacher-hint");
            if ui.small_button(rm).on_hover_text(hint).clicked() {
                send(out, SubjectsMsg::RemoveTeacher(t.clone()));
            }
        });
    }
    let name_hint = l("ui-modals-subjects-name-hint");
    let new_t = l("ui-modals-subjects-new-teacher");
    if let Some(t) = text_field(ui, &new_t, &s.teacher_draft, &name_hint, 1) {
        send(out, SubjectsMsg::TeacherDraft(t));
    }
    if let Some(e) = &s.teacher_error {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
    if ui
        .button(l("ui-modals-subjects-add-teacher"))
        .on_hover_text(l("ui-modals-subjects-add-teacher-hint"))
        .clicked()
    {
        send(out, SubjectsMsg::AddTeacher);
    }
    ui.add_space(8.0);
    ui.label(RichText::new(l("ui-modals-subjects-subjects")).strong());
    for sub in &s.book.subjects {
        ui.horizontal(|ui| {
            ui.label(&sub.name);
            let teachers = &s.book.teachers;
            if let Some(new) =
                teacher_picker(lang, ui, (&sub.name, teachers), sub.teacher.as_deref())
            {
                send(out, SubjectsMsg::SetTeacher(sub.name.clone(), new));
            }
            let rm = label_args(
                lang,
                "ui-modals-subjects-remove-subject",
                &[("subject", &sub.name)],
            );
            let hint = l("ui-modals-subjects-remove-subject-hint");
            if ui.small_button(rm).on_hover_text(hint).clicked() {
                send(out, SubjectsMsg::RemoveSubject(sub.name.clone()));
            }
        });
    }
    let new_s = l("ui-modals-subjects-new-subject");
    if let Some(t) = text_field(ui, &new_s, &s.subject_draft, &name_hint, 1) {
        send(out, SubjectsMsg::SubjectDraft(t));
    }
    if let Some(e) = &s.subject_error {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
    ui.horizontal(|ui| {
        ui.label(l("ui-modals-subjects-taught-by"));
        let new_sub = l("ui-modals-subjects-the-new");
        let teachers = &s.book.teachers;
        if let Some(new) = teacher_picker(
            lang,
            ui,
            (new_sub.as_ref(), teachers),
            s.subject_teacher.as_deref(),
        ) {
            send(out, SubjectsMsg::SubjectTeacher(new));
        }
        if ui
            .button(l("ui-modals-subjects-add-subject"))
            .on_hover_text(l("ui-modals-subjects-add-subject-hint"))
            .clicked()
        {
            send(out, SubjectsMsg::AddSubject);
        }
    });
}
