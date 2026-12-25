//! "Which files can I import?": every importer with the layout it expects, an example and a button to save it.
use crate::msg::MsgVault;

use eframe::egui::{self, RichText};
use studyfrog_service::xfer_adapters::{ADAPTERS, OBSIDIAN_LAYOUT};

use crate::agent_types::{AgentMsg, AgentTab};
use crate::library_ui::LibraryMsg;
use crate::modal::ModalMsg;
use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::state::Screen;
use crate::theme::palette_of;
use crate::transfer_ui::TransferMsg;

/// Draws one import format: its name, the files it reads, its layout, and an example with a button that saves the example and, for CSV, the prompt buttons.
fn format_entry(lang: &LangState, ui: &mut egui::Ui, i: usize, out: &mut Vec<Msg>) {
    let a = &ADAPTERS[i];
    ui.strong(a.name);
    let extensions = a.extensions.join(", ");
    ui.label(
        RichText::new(label_args(
            lang,
            "ui-modals-formats-files",
            &[("extensions", &extensions)],
        ))
        .color(palette_of(ui).text_weak),
    );
    ui.label(a.layout);
    if let Some(ex) = a.example {
        ui.add(
            egui::Label::new(
                RichText::new(ex.text.trim_end())
                    .monospace()
                    .size(crate::typo::size(ui, crate::typo::Tier::Caption)),
            )
            .wrap(),
        );
        if ui
            .button(label_args(
                lang,
                "ui-modals-formats-save-example",
                &[("file", ex.file)],
            ))
            .on_hover_text(label(lang, "ui-modals-formats-save-example-hint"))
            .clicked()
        {
            out.push(Msg::Library(LibraryMsg::Transfer(
                TransferMsg::SaveExample(i),
            )));
        }
        if a.name.starts_with("CSV") {
            prompt_buttons(lang, ui, out);
        }
    }
    ui.add_space(8.0);
}

/// For a CSV file: a prompt that makes an AI write one, and the way to all the prompts.
fn prompt_buttons(lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        if ui
            .button(label(lang, "ui-modals-formats-copy-prompt"))
            .on_hover_text(label(lang, "ui-modals-formats-copy-prompt-hint"))
            .clicked()
            && let Some(p) = studyfrog_service::prompts::PROMPTS.first()
        {
            ui.ctx()
                .copy_text(studyfrog_service::prompts::prompt_of(p).text);
        }
        if ui
            .button(label(lang, "ui-modals-formats-more-prompts"))
            .on_hover_text(label(lang, "ui-modals-formats-more-prompts-hint"))
            .clicked()
        {
            out.push(Msg::Agent(AgentMsg::Tab(AgentTab::Prompts)));
            out.push(Msg::Modal(ModalMsg::Close));
            out.push(Msg::Vault(MsgVault::Navigate(Screen::Agent)));
        }
    });
}

/// The list of formats, folded away until asked for.
pub fn formats(lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    egui::CollapsingHeader::new(label(lang, "ui-modals-formats-heading"))
        .id_salt("import-formats")
        .show(ui, |ui| {
            for i in 0..ADAPTERS.len() {
                format_entry(lang, ui, i, out);
            }
            ui.strong(label(lang, "ui-modals-formats-obsidian"));
            ui.label(OBSIDIAN_LAYOUT);
            ui.add_space(4.0);
            ui.weak(label(lang, "ui-modals-formats-note"));
        });
}
