//! The rarer filters of the run setup, under "More options": requeueing, the item state, the difficulty range and
//! the familiarity limit.
use eframe::egui;

use crate::model::ui_language::label;
use crate::msg::{Msg, MsgRehearsal};
use crate::setup::SetupEdit;
use crate::state::State;
use crate::view::widgets::text_field;

/// Queue one setup edit as a message.
pub(in crate::view::setup_how) fn edit(out: &mut Vec<Msg>, e: SetupEdit) {
    out.push(Msg::Rehearsal(MsgRehearsal::Setup(e)));
}

/// The filters under "More options".
pub(in crate::view::setup_how) fn more(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let form = &state.rehearse.form;
    let lang = &state.lang;
    let mut requeue = form.requeue_again;
    if ui
        .checkbox(&mut requeue, label(lang, "setup-requeue-checkbox"))
        .changed()
    {
        edit(out, SetupEdit::Requeue(requeue));
    }
    ui.horizontal_wrapped(|ui| {
        for (s, key) in super::STATES {
            if ui
                .selectable_label(form.state == s, label(lang, key))
                .clicked()
            {
                edit(out, SetupEdit::State(s));
            }
        }
    });
    let mut on = form.difficulty_on;
    if ui
        .checkbox(&mut on, label(lang, "setup-difficulty-checkbox"))
        .changed()
    {
        edit(out, SetupEdit::DifficultyOn(on));
    }
    if form.difficulty_on {
        if let Some(text) = text_field(
            ui,
            &label(lang, "setup-difficulty-min-field"),
            &form.diff_min,
            "",
            1,
        ) {
            edit(out, SetupEdit::DiffMin(text));
        }
        if let Some(text) = text_field(
            ui,
            &label(lang, "setup-difficulty-max-field"),
            &form.diff_max,
            "",
            1,
        ) {
            edit(out, SetupEdit::DiffMax(text));
        }
    }
    let mut fam = form.fam_on;
    if ui
        .checkbox(&mut fam, label(lang, "setup-fam-checkbox"))
        .changed()
    {
        edit(out, SetupEdit::FamOn(fam));
    }
    if form.fam_on
        && let Some(text) = text_field(ui, &label(lang, "setup-fam-field"), &form.fam_below, "", 1)
    {
        edit(out, SetupEdit::FamBelow(text));
    }
}
