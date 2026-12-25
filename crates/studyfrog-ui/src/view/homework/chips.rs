//! The subject chips above the homework list: "All", then one chip for each subject that has homework.

use eframe::egui;
use studyfrog_calendar::homework_query::subjects;
use studyfrog_core::uid::Uid;

use crate::homework_msg::HomeworkMsg;
use crate::model::ui_language::label;
use crate::msg::Msg;
use crate::state::State;

use super::course_name;

/// "All", then one chip per subject the homework belongs to. The chosen subject stays chosen when
/// the status tab changes.
pub(super) fn subject_chips(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let current = state.planner.homework_ui.subject;
    let unnamed = label(lang, "calendar-homework-unnamed-subject");
    let mut stacks: Vec<(Uid, String)> = subjects(&state.planner.homework)
        .into_iter()
        .map(|uid| {
            let name = course_name(state, Some(uid)).unwrap_or_else(|| unnamed.as_ref().to_owned());
            (uid, name)
        })
        .collect();
    stacks.sort_by(|a, b| a.1.cmp(&b.1));
    ui.horizontal_wrapped(|ui| {
        ui.label(label(lang, "calendar-homework-subject-label"));
        let all = current.is_none();
        if ui
            .selectable_label(all, label(lang, "calendar-homework-all"))
            .on_hover_text(label(lang, "calendar-homework-all-hint"))
            .clicked()
            && !all
        {
            out.push(Msg::Homework(HomeworkMsg::Subject(None)));
        }
        for (uid, name) in &stacks {
            let active = current == Some(*uid);
            if ui
                .selectable_label(active, name)
                .on_hover_text(label(lang, "calendar-homework-subject-hint"))
                .clicked()
                && !active
            {
                out.push(Msg::Homework(HomeworkMsg::Subject(Some(*uid))));
            }
        }
        if stacks.is_empty() {
            ui.label(label(lang, "calendar-homework-no-subjects"));
        }
    });
}
