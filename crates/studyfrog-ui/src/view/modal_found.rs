//! The suggestions of the import dialog: what was found on this computer to import.

use eframe::egui::{self, RichText};
use studyfrog_service::xfer_discover::{Found, FoundKind};

use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::transfer_ui::TransferMsg;
use crate::view::kit;

/// Returns the catalogue key of a found source kind: an Obsidian vault, an Anki package or an Anki profile.
fn kind_key(kind: FoundKind) -> &'static str {
    match kind {
        FoundKind::ObsidianVault => "ui-modals-found-obsidian",
        FoundKind::AnkiPackage => "ui-modals-found-anki-pkg",
        FoundKind::AnkiProfile => "ui-modals-found-anki-profile",
    }
}

/// Draws one found source with its kind and details, and a Use button that picks it, except for an Anki profile, which is only named.
fn one(f: &Found, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        let what = label(lang, kind_key(f.kind));
        kit::pill(ui, what.as_ref(), palette_of(ui).accent);
        ui.add_space(4.0);
        if f.kind == FoundKind::AnkiProfile {
            let line = label_args(
                lang,
                "ui-modals-found-profile-line",
                &[
                    ("name", &f.name),
                    ("kind", what.as_ref()),
                    ("detail", &f.detail),
                ],
            );
            ui.label(RichText::new(line).strong());
            return;
        }
        let line = label_args(
            lang,
            "ui-modals-found-line",
            &[
                ("name", &f.name),
                ("kind", what.as_ref()),
                ("detail", &f.detail),
            ],
        );
        let lbl = ui.label(RichText::new(&line).strong());
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if ui
                .button(label(lang, "ui-modals-found-use"))
                .on_hover_text(f.path.as_str())
                .labelled_by(lbl.id)
                .clicked()
            {
                out.push(Msg::Library(crate::library_ui::LibraryMsg::Transfer(
                    TransferMsg::Pick(f.path.clone()),
                )));
            }
        });
    });
    ui.add_space(2.0);
}

/// What was found, or that the search is running or found nothing.
pub fn found(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let t = &state.transfer;
    let lang = &state.lang;
    kit::section(ui, &label(lang, "ui-modals-found-heading"));
    match &t.found {
        None => {
            ui.weak(label(lang, "ui-modals-found-searching"));
        }
        Some(list) if list.is_empty() => {
            ui.weak(label(lang, "ui-modals-found-empty"));
        }
        Some(list) => {
            ui.weak(label(lang, "ui-modals-found-note"));
            ui.add_space(2.0);
            for f in list {
                one(f, lang, ui, out);
            }
        }
    }
    ui.separator();
}
