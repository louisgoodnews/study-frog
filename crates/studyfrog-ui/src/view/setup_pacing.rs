//! The pacing choice of the run setup: no clock, a countdown with presets and a custom time, or a count up.
use eframe::egui;

use crate::model::ui_language::{label, label_args};
use crate::msg::{Msg, MsgRehearsal};
use crate::setup::SetupEdit;
use crate::setup_pacing::{PRESET_MINUTES, PacingEdit, PacingKind};
use crate::state::State;
use crate::view::widgets::text_field;

/// Pushes a pacing edit onto the output, wrapped as a setup edit.
fn edit(out: &mut Vec<Msg>, e: PacingEdit) {
    out.push(Msg::Rehearsal(MsgRehearsal::Setup(SetupEdit::Pacing(e))));
}

/// The section.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let form = &state.rehearse.form;
    ui.label(label(lang, "setup-time-label"));
    ui.horizontal_wrapped(|ui| {
        for (kind, key) in [
            (PacingKind::Free, "setup-pacing-free"),
            (PacingKind::Countdown, "setup-pacing-countdown"),
            (PacingKind::CountUp, "setup-pacing-count-up"),
        ] {
            if ui
                .selectable_label(form.pacing.kind == kind, label(lang, key))
                .clicked()
            {
                edit(out, PacingEdit::Kind(kind));
            }
        }
    });
    match form.pacing.kind {
        PacingKind::Free => {}
        PacingKind::CountUp => {
            ui.weak(label(lang, "setup-pacing-count-up-note"));
        }
        PacingKind::Countdown => countdown(state, ui, out),
    }
}

/// The countdown: its note, the presets in minutes and the field for another number of minutes.
fn countdown(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let form = &state.rehearse.form;
    ui.weak(label(lang, "setup-pacing-countdown-note"));
    ui.horizontal_wrapped(|ui| {
        for m in PRESET_MINUTES {
            let on = form.pacing.minutes.trim() == m.to_string();
            let minutes = m.to_string();
            let text = label_args(lang, "setup-pacing-minutes", &[("minutes", &minutes)]);
            if ui.selectable_label(on, text).clicked() {
                edit(out, PacingEdit::Minutes(minutes));
            }
        }
    });
    let field = label(lang, "setup-pacing-minutes-field");
    if let Some(text) = text_field(ui, &field, &form.pacing.minutes, "", 1) {
        edit(out, PacingEdit::Minutes(text));
    }
}
