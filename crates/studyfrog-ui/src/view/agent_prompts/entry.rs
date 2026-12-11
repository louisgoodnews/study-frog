//! One prompt of the Prompts tab as a card, with its options and its buttons.

use eframe::egui::{self, RichText};
use studyfrog_service::prompts::Prompt;
use studyfrog_service::prompts_meta::params_of;

use super::{reading_measure, send};
use crate::msg::Msg;
use crate::prompt_run::PromptRunMsg;
use crate::prompts_ui::{PromptsMsg, PromptsView};
use crate::theme::palette_of;

/// The selectors of the options a prompt offers, such as the depth of an explanation.
fn options(view: &PromptsView, id: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    for param in params_of(id) {
        let picked = view.picks.iter().find(|(k, _)| k == param.key);
        let at = picked.map_or(0, |(_, at)| *at);
        ui.horizontal_wrapped(|ui| {
            ui.label(param.label);
            for (i, (name, _)) in param.options.iter().enumerate() {
                if ui
                    .selectable_label(i == at, *name)
                    .on_hover_text("Uses this value for the prompt.")
                    .clicked()
                {
                    send(out, PromptsMsg::Pick(param.key, i));
                }
            }
        });
    }
}

/// One prompt as a card: its title, the options it offers, the copy, save and run buttons and the text.
pub(super) fn entry(p: &Prompt, view: &PromptsView, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let id = p.id;
    crate::view::home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(&p.title).strong());
        let weak = palette_of(ui).text_weak;
        reading_measure(ui, |ui| {
            ui.label(RichText::new(&p.summary).color(weak));
        });
        options(view, id, ui, out);
        ui.horizontal(|ui| {
            if ui
                .button("Copy to clipboard")
                .on_hover_text("Paste it into any AI chat and attach your file.")
                .clicked()
            {
                ui.ctx().copy_text(p.text.clone());
            }
            if ui
                .button("Save as .md")
                .on_hover_text("Saves this as a Markdown file.")
                .clicked()
            {
                send(out, PromptsMsg::Save(id));
            }
            if ui
                .button("Run with the assistant")
                .on_hover_text("Choose it below, then attach a file.")
                .clicked()
            {
                send(out, PromptsMsg::Run(PromptRunMsg::Choose(id)));
            }
        });
        egui::CollapsingHeader::new("Show the prompt")
            .id_salt(("prompt", id))
            .show(ui, |ui| {
                reading_measure(ui, |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(&p.text)
                                .monospace()
                                .size(crate::typo::size(ui, crate::typo::Tier::Caption)),
                        )
                        .wrap(),
                    );
                });
            });
    });
}
