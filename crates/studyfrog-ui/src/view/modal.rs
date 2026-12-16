//! The dialogs: create an item (see `modal_create`), import, and choose the vault.
use crate::msg::MsgEditor;
use crate::msg::MsgVault;

use eframe::egui::{self, Align, Layout, RichText};

use crate::modal::{Modal, ModalMsg};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::icons::{Glyph, icon_button};
use crate::view::widgets::text_field;

pub(super) const WIDTH: f32 = 560.0;

fn send(out: &mut Vec<Msg>, m: ModalMsg) {
    out.push(Msg::Modal(m));
}

/// The open dialog, over a dimmed window; Escape or a click outside closes it.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(modal) = &state.modal else { return };
    let response = egui::Modal::new(egui::Id::unique("dialog")).show(ui.ctx(), |ui| {
        ui.set_width(match modal {
            Modal::Create(f) => super::modal_size::width(ui.ctx(), f.kind),
            Modal::PdfExport(_) => 620.0,
            Modal::Transfer | Modal::Import => WIDTH.min(ui.ctx().content_rect().width() - 32.0),
            Modal::LearnEditor(_) => 780.0,
            Modal::ScriptJobs(_) => 780.0,
            Modal::MockExamFormat(_) => 620.0,
            _ => WIDTH,
        });
        match modal {
            Modal::Create(form) => super::modal_create::create(state, form, ui, out),
            Modal::Vault => vault(state, ui, out),
            Modal::Import => super::modal_import::import(state, ui, out),
            Modal::Transfer => super::modal_transfer::transfer(state, ui, out),
            Modal::ConfirmUnmark(plan) => super::modal_unmark::draw(plan, ui, out),
            Modal::MemorySummary(v, prior) => {
                super::memory::end::summary_dialog(v, *prior, ui, out)
            }
            Modal::PdfExport(form) => super::modal_pdf_export::draw(state, form, ui, out),
            Modal::EditItem(form) => super::modal_edit_item::draw(state, form, ui, out),
            Modal::DeleteItem(_uid, title) => delete_item_dialog(title, ui, out),
            Modal::LearnEditor(editor) => super::learn_editor::draw(editor, ui, out),
            Modal::ScriptJobs(editor) => super::console::jobs::draw(editor, ui, out),
            Modal::MockExamFormat(modal) => super::modal_mock_format::draw(modal, ui, out),
        }
    });
    if response.should_close() {
        if matches!(modal, Modal::EditItem(_)) {
            out.push(Msg::RehearsalEdit(
                crate::rehearsal_edit::RehearsalEditMsg::Close,
            ));
        } else {
            send(out, ModalMsg::Close);
        }
    }
}

fn header(ui: &mut egui::Ui, out: &mut Vec<Msg>, add: impl FnOnce(&mut egui::Ui, &mut Vec<Msg>)) {
    ui.horizontal(|ui| {
        add(ui, out);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button(ui, Glyph::Close, "Close", false).clicked() {
                send(out, ModalMsg::Close);
            }
        });
    });
}

fn vault(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    header(ui, out, |ui, _| {
        ui.strong("Open or create a vault");
    });
    ui.add_space(8.0);
    super::kit::card(ui, |ui| {
        ui.label(
            "A vault is a folder of Markdown files that StudyFrog reads and writes. Choose an existing folder, or an empty one to start a new vault.",
        );
        ui.add_space(6.0);
        if let Some(t) = text_field(
            ui,
            "Vault folder",
            &state.path_input,
            "/path/to/your/vault",
            1,
        ) {
            out.push(Msg::Vault(MsgVault::PathEdited(t)));
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let browse_btn = egui::Button::new("Choose folder…").min_size(egui::vec2(120.0, 28.0));
            if ui
                .add_enabled(!state.opening, browse_btn)
                .on_hover_text("Opens a dialog to pick a folder for the vault.")
                .clicked()
            {
                out.push(Msg::Vault(MsgVault::BrowseVaultClicked));
            }

            if ui
                .add_enabled(
                    !state.opening,
                    egui::Button::new(RichText::new("Open vault").color(p.on_accent).strong())
                        .fill(p.accent)
                        .min_size(egui::vec2(100.0, 28.0)),
                )
                .on_hover_text("Opens the vault in the folder you typed.")
                .clicked()
            {
                out.push(Msg::Vault(MsgVault::OpenVaultClicked));
            }

            if state.opening {
                ui.spinner();
                ui.weak("Opening and indexing…");
            }
        });
    });

    if !state.app.recent.is_empty() {
        ui.add_space(8.0);
        super::kit::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong("Recent vaults");
                super::kit::pill(ui, &format!("{}", state.app.recent.len()), p.text_weak);
            });
            ui.add_space(4.0);
            for path in &state.app.recent {
                let width = ui.available_width();

                if ui
                    .add_enabled(
                        !state.opening,
                        egui::Button::new(path.as_str()).min_size(egui::vec2(width, 26.0)),
                    )
                    .on_hover_text("Opens this recent vault.")
                    .clicked()
                {
                    out.push(Msg::Vault(MsgVault::OpenRecent(path.clone())));
                }
            }
        });
    }
}

fn delete_item_dialog(title: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        ui.strong("Delete item");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if icon_button(ui, Glyph::Close, "Close", false).clicked() {
                send(out, ModalMsg::Close);
            }
        });
    });
    ui.add_space(8.0);
    ui.label(format!(
        "Are you sure you want to delete \"{title}\"? This action cannot be undone."
    ));
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        let del = egui::Button::new(RichText::new("Delete").color(ui.visuals().error_fg_color));
        if ui
            .add(del)
            .on_hover_text("Deletes it for good, after you confirm.")
            .clicked()
        {
            send(out, ModalMsg::Close);
            out.push(Msg::Editor(MsgEditor::Edit(
                crate::msg::EditAction::ConfirmDelete,
            )));
        }
        if ui
            .button("Cancel")
            .on_hover_text("Closes this without making the change.")
            .clicked()
        {
            send(out, ModalMsg::Close);
        }
    });
}
