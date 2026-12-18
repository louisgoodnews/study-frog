//! The item limit and the schedule choice of the run setup (STORY-0212 layout): the limit chips and field, and
//! whether the ratings update the review schedule.
use eframe::egui;
use studyfrog_core::plan::ScheduleEffect;
use studyfrog_core::run::RunMode;

use crate::model::ui_language::label;
use crate::msg::{Msg, MsgRehearsal};
use crate::setup::SetupEdit;
use crate::state::State;
use crate::view::widgets::text_field;

/// Queue one setup edit as a message.
fn edit(out: &mut Vec<Msg>, e: SetupEdit) {
    out.push(Msg::Rehearsal(MsgRehearsal::Setup(e)));
}

/// The limit chips, the field for another number, and the warning when the field is not a whole number.
pub(in crate::view::setup_how) fn limit_controls(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let form = &state.rehearse.form;
    let lang = &state.lang;
    ui.horizontal_wrapped(|ui| {
        ui.label(label(lang, "setup-limit-label"));
        for val in ["", "10", "20", "30", "50"] {
            let text = if val.is_empty() {
                label(lang, "setup-limit-none")
            } else {
                val.into()
            };
            let active = form.limit.trim() == val;
            if ui
                .selectable_label(active, text)
                .on_hover_text(label(lang, "setup-limit-hint"))
                .clicked()
            {
                edit(out, SetupEdit::Limit(val.to_owned()));
            }
        }
    });
    let placeholder = label(lang, "setup-limit-placeholder");
    if let Some(text) = text_field(
        ui,
        &label(lang, "setup-limit-field"),
        &form.limit,
        &placeholder,
        1,
    ) {
        edit(out, SetupEdit::Limit(text));
    }
    let trimmed = form.limit.trim();
    if !trimmed.is_empty() && trimmed.parse::<usize>().ok().filter(|&n| n > 0).is_none() {
        ui.colored_label(
            crate::theme::palette_of(ui).danger,
            label(lang, "setup-limit-invalid"),
        );
    }
}

/// Whether the ratings update the review schedule, or the run is practice only.
pub(in crate::view::setup_how) fn schedule(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let form = &state.rehearse.form;
    let lang = &state.lang;
    if form.mode == RunMode::Exam {
        ui.weak(label(lang, "setup-exam-schedule"));
        return;
    }
    if form.mode == RunMode::Match {
        ui.weak(label(lang, "setup-match-schedule"));
        return;
    }
    let mut update = form.effect == ScheduleEffect::UpdateSchedule;
    if ui
        .checkbox(&mut update, label(lang, "setup-schedule-update-checkbox"))
        .changed()
    {
        let effect = if update {
            ScheduleEffect::UpdateSchedule
        } else {
            ScheduleEffect::PracticeOnly
        };
        edit(out, SetupEdit::Effect(effect));
    }
    if !update {
        ui.weak(label(lang, "setup-schedule-practice-note"));
    }
}
