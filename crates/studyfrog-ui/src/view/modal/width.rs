use super::*;
use crate::model::ui_language::{LangState, label};

/// The width of the modal dialogs, in points.
pub(in super::super) const WIDTH: f32 = 560.0;

/// Pushes a modal message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: ModalMsg) {
    out.push(Msg::Modal(m));
}

/// The open dialog, over a dimmed window; Escape or a click outside closes it.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(modal) = &state.modal else { return };
    let response = egui::Modal::new(egui::Id::unique("dialog")).show(ui.ctx(), |ui| {
        ui.set_width(match modal {
            Modal::Create(f) => super::super::modal_size::width(ui.ctx(), f.kind),
            Modal::PdfExport(_) => 620.0,
            Modal::Transfer | Modal::Import => WIDTH.min(ui.ctx().content_rect().width() - 32.0),
            Modal::LearnEditor(_) | Modal::ScriptJobs(_) => 780.0,
            Modal::MockExamFormat(_) => 620.0,
            _ => WIDTH,
        });
        if let Modal::Create(_) = modal {
            // Capped up front: the modal centres itself on last frame's size, so an uncapped create dialog
            // kept growing and moving its controls for several frames.
            ui.set_max_height((ui.ctx().content_rect().height() - 20.0).max(240.0));
        }
        match modal {
            Modal::Create(form) => super::super::modal_create::create(state, form, ui, out),
            Modal::Vault => vault(state, ui, out),
            Modal::Import => super::super::modal_import::import(state, ui, out),
            Modal::Transfer => super::super::modal_transfer::transfer(state, ui, out),
            Modal::ConfirmUnmark(p) => super::super::modal_unmark::draw(p, &state.lang, ui, out),
            Modal::MemorySummary(v, p) => super::super::memory::end::summary_dialog(v, *p, ui, out),
            Modal::PdfExport(form) => super::super::modal_pdf_export::draw(state, form, ui, out),
            Modal::EditItem(form) => super::super::modal_edit_item::draw(state, form, ui, out),
            Modal::DeleteItem(_, title) => delete_item_dialog(title, &state.lang, ui, out),
            Modal::LearnEditor(editor) => super::super::learn_editor::draw(editor, ui, out),
            Modal::ScriptJobs(editor) => super::super::console::jobs::draw(editor, ui, out),
            Modal::MockExamFormat(m) => {
                super::super::modal_mock_format::draw(m, &state.lang, ui, out)
            }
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

/// Draws the header row of a modal dialog: the given content on the left and the close button on the right.
pub(in super::super) fn header(
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
    add: impl FnOnce(&mut egui::Ui, &mut Vec<Msg>),
) {
    ui.horizontal(|ui| {
        add(ui, out);
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if icon_button(ui, Glyph::Close, &label(lang, "ui-modals-close"), false).clicked() {
                send(out, ModalMsg::Close);
            }
        });
    });
}

/// Draws the modal that opens or creates a vault.
pub(in super::super) fn vault(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    let lang = &state.lang;
    let l = |k| label(lang, k);
    header(lang, ui, out, |ui, _| {
        ui.strong(l("ui-modals-vault-title"));
    });
    ui.add_space(8.0);
    super::super::kit::card(ui, |ui| {
        ui.label(l("ui-modals-vault-intro"));
        ui.add_space(6.0);
        if let Some(t) = text_field(
            ui,
            &l("ui-modals-vault-folder"),
            &state.path_input,
            &l("ui-modals-vault-folder-hint"),
            1,
        ) {
            out.push(Msg::Vault(MsgVault::PathEdited(t)));
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let browse_btn =
                egui::Button::new(l("ui-modals-choose-folder")).min_size(egui::vec2(120.0, 28.0));
            if ui
                .add_enabled(!state.opening, browse_btn)
                .on_hover_text(l("ui-modals-vault-browse-hint"))
                .clicked()
            {
                out.push(Msg::Vault(MsgVault::BrowseVaultClicked));
            }
            let open_btn = egui::Button::new(
                RichText::new(l("ui-modals-vault-open"))
                    .color(p.on_accent)
                    .strong(),
            )
            .fill(p.accent)
            .min_size(egui::vec2(100.0, 28.0));
            if ui
                .add_enabled(!state.opening, open_btn)
                .on_hover_text(l("ui-modals-vault-open-hint"))
                .clicked()
            {
                out.push(Msg::Vault(MsgVault::OpenVaultClicked));
            }
            if state.opening {
                ui.spinner();
                ui.weak(l("ui-modals-vault-opening"));
            }
        });
    });

    if !state.app.recent.is_empty() {
        ui.add_space(8.0);
        super::super::kit::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(l("ui-modals-vault-recent"));
                super::super::kit::pill(ui, &format!("{}", state.app.recent.len()), p.text_weak);
            });
            ui.add_space(4.0);
            for path in &state.app.recent {
                let width = ui.available_width();
                if ui
                    .add_enabled(
                        !state.opening,
                        egui::Button::new(path.as_str()).min_size(egui::vec2(width, 26.0)),
                    )
                    .on_hover_text(l("ui-modals-vault-recent-hint"))
                    .clicked()
                {
                    out.push(Msg::Vault(MsgVault::OpenRecent(path.clone())));
                }
            }
        });
    }
}
