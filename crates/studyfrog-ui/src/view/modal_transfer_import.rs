//! The Import tab of the transfer modal: discover, pick file/folder, pick scope, preview and import.

use eframe::egui::{self, RichText, vec2};

use crate::model::ui_language::label;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::transfer_ui::TransferMsg;
use crate::view::widgets::text_field;

#[path = "modal_transfer_tabs.rs"]
mod transfer_tabs;
use transfer_tabs::Pane;

/// Pushes a transfer message, wrapped as a library message, onto the output.
fn send(out: &mut Vec<Msg>, m: TransferMsg) {
    out.push(Msg::Library(crate::library_ui::LibraryMsg::Transfer(m)));
}

/// Where the items go: as the file says, the vault root, an existing stack, or a new stack.
fn destination_menu(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let t = &state.transfer;
    let l = |k| label(&state.lang, k);
    let stacks: Vec<_> = state
        .vault
        .iter()
        .flat_map(|v| v.overview.stacks.iter())
        .collect();
    let (as_file_txt, root_txt, new_stack_txt) = (
        l("ui-modals-import-as-file"),
        l("ui-modals-import-vault-root"),
        l("ui-modals-import-new-stack"),
    );
    let current = match (&t.new_stack, t.scope.as_deref()) {
        (Some(_), _) => new_stack_txt.as_ref().to_owned(),
        (None, None) => as_file_txt.as_ref().to_owned(),
        (None, Some("")) => root_txt.as_ref().to_owned(),
        (None, Some(folder)) => stacks
            .iter()
            .find(|s| s.folder == folder)
            .map_or_else(|| folder.to_owned(), |s| s.title.clone()),
    };
    egui::ComboBox::from_label(l("ui-modals-import-into"))
        .selected_text(current)
        .show_ui(ui, |ui| {
            let mut pick = |on, txt: &str| ui.selectable_label(on, txt).clicked();
            let no_new = t.new_stack.is_none();
            if pick(t.scope.is_none() && no_new, &as_file_txt) {
                send(out, TransferMsg::Scope(None));
            }
            if pick(t.scope.as_deref() == Some("") && no_new, &root_txt) {
                send(out, TransferMsg::Scope(Some(String::new())));
            }
            for s in &stacks {
                let on = t.scope.as_deref() == Some(s.folder.as_str()) && t.new_stack.is_none();
                if pick(on, &s.title) {
                    send(out, TransferMsg::Scope(Some(s.folder.clone())));
                }
            }
            if pick(t.new_stack.is_some(), &new_stack_txt) {
                send(out, TransferMsg::ChooseNewStack);
            }
        });
}

/// The Source pane: what to import, where it goes, and the Preview button.
fn source(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let t = &state.transfer;
    let l = |k| label(&state.lang, k);
    crate::view::kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        super::modal_found::found(state, ui, out);
        super::modal_formats::formats(&state.lang, ui, out);
        ui.add_space(6.0);
        let (lbl, hint) = (l("ui-modals-import-path"), l("ui-modals-import-path-hint"));
        if let Some(text) = text_field(ui, &lbl, &t.path, &hint, 1) {
            send(out, TransferMsg::Path(text));
        }
        if let Some(name) = &t.new_stack {
            let (lbl, hint) = (
                l("ui-modals-import-new-stack-name"),
                l("ui-modals-import-new-stack-hint"),
            );
            if let Some(text) = text_field(ui, &lbl, name, &hint, 1) {
                send(out, TransferMsg::NewStackName(text));
            }
        }
        if !t.path.trim().is_empty() {
            let dir = std::path::Path::new(t.path.trim()).is_dir();
            ui.weak(studyfrog_service::xfer_adapters::describe_input(
                &t.path, dir,
            ));
        }
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for (k, h, dir) in [
                ("ui-modals-choose-file", "ui-modals-choose-file-hint", false),
                (
                    "ui-modals-choose-folder",
                    "ui-modals-choose-folder-hint",
                    true,
                ),
            ] {
                let b =
                    egui::Button::new(l(k)).min_size(vec2(if dir { 120.0 } else { 110.0 }, 28.0));
                if ui.add(b).on_hover_text(l(h)).clicked() {
                    send(out, TransferMsg::Browse(true, dir));
                }
                ui.add_space(if dir { 8.0 } else { 4.0 });
            }
            destination_menu(state, ui, out);
            ui.add_space(8.0);
            let can_preview = !t.busy && !t.path.trim().is_empty();
            let sz = crate::typo::size(ui, crate::typo::Tier::Body);
            let txt = RichText::new(l("ui-modals-preview")).strong().size(sz);
            let btn = egui::Button::new(txt)
                .fill(palette_of(ui).surface_hover)
                .min_size(vec2(90.0, 28.0));
            if ui
                .add_enabled(can_preview, btn)
                .on_hover_text(l("ui-modals-preview-hint"))
                .clicked()
            {
                transfer_tabs::show_preview(ui);
                send(out, TransferMsg::Preview);
            }
        });
    });
}

/// The import tab content: a Source and a Preview tab, each pane in one scroll area that fits the window.
pub fn import_tab(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let pane = transfer_tabs::tabs(ui, state.transfer.preview.is_some());
    ui.add_space(4.0);
    match pane {
        Pane::Source => source(state, ui, out),
        Pane::Preview => {
            let room = (ui.ctx().content_rect().height() - 360.0).max(160.0);
            let scroll = egui::ScrollArea::vertical()
                .id_salt("transfer-preview-scroll")
                .max_height(room)
                .auto_shrink([false, true]);
            scroll.show(ui, |ui| {
                super::modal_transfer_preview::preview(state, ui, out)
            });
        }
    }
}
