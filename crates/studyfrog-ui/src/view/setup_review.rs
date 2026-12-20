//! Step 3 of the run setup: the choices in words, each with a way back to change it.
use crate::msg::MsgRehearsal;

use eframe::egui::{self, RichText};

use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::setup::SetupStep;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;

mod words;
use words::{effect_line, how_line, what_line};

/// The summary card.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let form = &state.rehearse.form;
    let lang = &state.lang;
    let weak = palette_of(ui).text_weak;
    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        for (head, text, back) in [
            (
                "setup-review-what-head",
                what_line(state, form),
                SetupStep::What,
            ),
            (
                "setup-review-how-head",
                how_line(state, form),
                SetupStep::How,
            ),
            (
                "setup-review-schedule-head",
                effect_line(state, form),
                SetupStep::How,
            ),
        ] {
            let head = label(lang, head).into_owned();
            ui.horizontal(|ui| {
                ui.label(RichText::new(head.as_str()).strong());
                ui.label(RichText::new(text).color(weak));
                ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
                    let change = label_args(lang, "setup-review-change-button", &[("head", &head)]);
                    if ui
                        .small_button(change)
                        .on_hover_text(label(lang, "setup-review-change-hint"))
                        .clicked()
                    {
                        out.push(Msg::Rehearsal(MsgRehearsal::SetupStep(back)));
                    }
                });
            });
        }
    });
}
