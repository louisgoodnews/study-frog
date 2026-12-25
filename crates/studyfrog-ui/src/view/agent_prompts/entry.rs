//! One prompt of the Prompts tab as a card, with its options and its buttons.

use eframe::egui::{self, RichText};
use studyfrog_service::prompts::Prompt;
use studyfrog_service::prompts_meta::params_of;

use super::send;
use crate::model::ui_language::{LangState, label};
use crate::msg::Msg;
use crate::prompt_run::PromptRunMsg;
use crate::prompts_ui::{PromptsMsg, PromptsView};
use crate::theme::palette_of;

/// The selectors of the options a prompt offers, such as the depth of an explanation.
fn options(lang: &LangState, view: &PromptsView, id: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let hint = label(lang, "ui-agent-prompts-option-hint");
    for param in params_of(id) {
        let picked = view.picks.iter().find(|(k, _)| k == param.key);
        let at = picked.map_or(0, |(_, at)| *at);
        ui.horizontal_wrapped(|ui| {
            ui.label(param.label);
            for (i, (name, _)) in param.options.iter().enumerate() {
                if ui
                    .selectable_label(i == at, *name)
                    .on_hover_text(hint.as_ref())
                    .clicked()
                {
                    send(out, PromptsMsg::Pick(param.key, i));
                }
            }
        });
    }
}

/// One prompt as a card: its title, the options it offers, the copy, save and run buttons and the text.
pub(super) fn entry(
    lang: &LangState,
    p: &Prompt,
    view: &PromptsView,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let id = p.id;
    crate::view::home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(&p.title).strong());
        ui.label(RichText::new(&p.summary).color(palette_of(ui).text_weak));
        options(lang, view, id, ui, out);
        ui.horizontal(|ui| {
            if ui
                .button(label(lang, "ui-agent-prompts-copy").into_owned())
                .on_hover_text(label(lang, "ui-agent-prompts-copy-hint").into_owned())
                .clicked()
            {
                ui.ctx().copy_text(p.text.clone());
            }
            if ui
                .button(label(lang, "ui-agent-prompts-save-md").into_owned())
                .on_hover_text(label(lang, "ui-agent-prompts-save-md-hint").into_owned())
                .clicked()
            {
                send(out, PromptsMsg::Save(id));
            }
            if ui
                .button(label(lang, "ui-agent-prompts-run").into_owned())
                .on_hover_text(label(lang, "ui-agent-prompts-run-hint").into_owned())
                .clicked()
            {
                send(out, PromptsMsg::Run(PromptRunMsg::Choose(id)));
            }
        });
        egui::CollapsingHeader::new(label(lang, "ui-agent-prompts-show").into_owned())
            .id_salt(("prompt", id))
            .show(ui, |ui| {
                crate::view::kit::reading(ui, |ui| {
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
