//! The Start rehearsal button of the review step, and the live count of matching items beside the buttons.
use eframe::egui::{self, RichText};

use crate::model::ui_language::{label, label_args};
use crate::msg::{Msg, MsgRehearsal};
use crate::setup::Preview;
use crate::state::State;
use crate::theme::palette_of;

/// The button that starts the run; it is off until the count shows something to rehearse.
pub(super) fn start_button(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let any = matches!(state.rehearse.preview, Preview::Count(n) if n > 0);
    let ready = any && !state.rehearse.starting;
    let response = ui
        .add_enabled(
            ready,
            egui::Button::new(
                RichText::new(label(&state.lang, "setup-start-button"))
                    .strong()
                    .color(palette_of(ui).on_accent),
            )
            .fill(palette_of(ui).accent),
        )
        .on_hover_text(label(&state.lang, "setup-start-hint"));
    if response.clicked() {
        out.push(Msg::Rehearsal(MsgRehearsal::StartRunClicked));
    }
    if state.rehearse.starting {
        ui.spinner();
    }
}

/// The live count, shown beside the buttons on every step.
pub(super) fn count_hint(state: &State, ui: &mut egui::Ui) {
    let weak = palette_of(ui).text_weak;
    let lang = &state.lang;
    match &state.rehearse.preview {
        Preview::Unknown | Preview::Counting => {
            ui.label(RichText::new(label(lang, "setup-count-counting")).color(weak))
        }
        Preview::Count(n) => {
            let count = n.to_string();
            let text = label_args(lang, "setup-count-matches", &[("count", &count)]);
            ui.label(RichText::new(text).color(weak))
        }
        Preview::Invalid(reason) => ui.colored_label(ui.visuals().error_fg_color, reason),
        Preview::Failed(reason) => {
            let text = label_args(lang, "setup-count-failed", &[("reason", reason)]);
            ui.colored_label(ui.visuals().error_fg_color, text)
        }
    };
}
