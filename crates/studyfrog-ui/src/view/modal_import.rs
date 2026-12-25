//! The Import dialog: cards from a card type an extension registered, and from a file with a registered importer.
use eframe::egui::{self, RichText, vec2};

use crate::modal::ModalMsg;
use crate::model::ui_language::{label, label_args};
use crate::msg::{DraftField, Msg, MsgBrowse, MsgImport, MsgVault};
use crate::state::{Selection, State};
use crate::view::icons::{Glyph, icon_button};
use crate::view::kit;
use crate::view::widgets::text_field;

/// Returns the title of the stack the import goes into, or its folder when it has no title, or an empty string when no stack is selected.
fn target(state: &State) -> String {
    let Selection::Stack(folder) = &state.browser.selection else {
        return String::new();
    };
    state
        .vault
        .as_ref()
        .and_then(|v| v.overview.stacks.iter().find(|s| s.folder == *folder))
        .map_or_else(|| folder.clone(), |s| s.title.clone())
}

/// Draws the card type choice and, once a type is chosen, its hint, the source text field and the Add cards button.
fn card_types(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let l = |k| label(&state.lang, k);
    let chosen = &state.browser.card_type;
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(l("ui-modals-import-card-type")).strong());
        for (id, name, _) in &state.extensions.card_types {
            let on = chosen.as_deref() == Some(id);
            if ui.selectable_label(on, name).clicked() {
                out.push(Msg::Vault(MsgVault::CardTypeChosen(
                    (!on).then(|| id.clone()),
                )));
            }
        }
    });
    let Some(hint) = chosen
        .as_deref()
        .and_then(|id| state.extensions.card_types.iter().find(|t| t.0 == id))
        .map(|t| t.2.clone())
    else {
        return;
    };
    ui.add_space(4.0);
    ui.weak(hint);
    ui.add_space(4.0);
    let src_lbl = l("ui-modals-import-source-text");
    if let Some(text) = text_field(ui, &src_lbl, &state.browser.draft.front, "", 4) {
        out.push(Msg::Browse(MsgBrowse::DraftEdited(DraftField::Front, text)));
    }
    ui.add_space(6.0);
    let add_btn = egui::Button::new(l("ui-modals-import-add-cards")).min_size(vec2(110.0, 32.0));
    if ui
        .add(add_btn)
        .on_hover_text(l("ui-modals-import-add-cards-hint"))
        .clicked()
    {
        out.push(Msg::Browse(MsgBrowse::AddCardClicked));
    }
}

/// Draws the import-from-file controls: the formats it reads, the file path field, and the Browse and Import cards buttons.
fn from_file(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let l = |k| label(&state.lang, k);
    let kinds: Vec<String> = state
        .extensions
        .importers
        .iter()
        .map(|i| i.1.clone())
        .collect();
    ui.weak(label_args(
        &state.lang,
        "ui-modals-import-reads",
        &[("kinds", &kinds.join("; "))],
    ));
    ui.add_space(6.0);
    let (lbl, hint) = (l("ui-modals-import-file"), l("ui-modals-import-file-hint"));
    if let Some(text) = text_field(ui, &lbl, &state.browser.import_path, &hint, 1) {
        out.push(Msg::Import(MsgImport::ImportPathEdited(text)));
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let btn = |ui: &mut egui::Ui, k, h, w| {
            let b = egui::Button::new(l(k)).min_size(vec2(w, 32.0));
            ui.add(b).on_hover_text(l(h)).clicked()
        };
        if btn(ui, "ui-modals-browse", "ui-modals-browse-hint", 100.0) {
            out.push(Msg::Import(MsgImport::BrowseImportClicked));
        }
        ui.add_space(6.0);
        if btn(
            ui,
            "ui-modals-import-cards",
            "ui-modals-import-cards-hint",
            110.0,
        ) {
            out.push(Msg::Import(MsgImport::ImportClicked));
        }
    });
}

/// The dialog.
pub fn import(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let l = |k| label(&state.lang, k);
    let heading = crate::typo::size(ui, crate::typo::Tier::Heading);
    ui.horizontal(|ui| {
        let title = label_args(
            &state.lang,
            "ui-modals-import-heading",
            &[("target", &target(state))],
        );
        ui.label(RichText::new(title).size(heading).strong());
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if icon_button(ui, Glyph::Close, &l("ui-modals-close"), false).clicked() {
                out.push(Msg::Modal(ModalMsg::Close));
            }
        });
    });
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(6.0);
    let room = (ui.ctx().content_rect().height() - 140.0).clamp(320.0, 680.0);
    let mut section = |ui: &mut egui::Ui, key, body: fn(&State, &mut egui::Ui, &mut Vec<Msg>)| {
        kit::card(ui, |ui| {
            ui.label(RichText::new(l(key)).size(heading).strong());
            ui.add_space(6.0);
            body(state, ui, out);
        });
        ui.add_space(8.0);
    };
    egui::ScrollArea::vertical()
        .id_salt("modal-import-scroll")
        .max_height(room)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if state.extensions.card_types.is_empty() && state.extensions.importers.is_empty() {
                ui.label(l("ui-modals-import-none"));
                ui.add_space(8.0);
            }
            if !state.extensions.card_types.is_empty() {
                section(ui, "ui-modals-import-from-type", card_types);
            }
            if !state.extensions.importers.is_empty() {
                section(ui, "ui-modals-import-from-file", from_file);
            }
        });
}
