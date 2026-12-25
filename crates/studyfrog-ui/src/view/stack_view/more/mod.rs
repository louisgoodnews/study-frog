//! The stack page's overflow menu and its move submenu.
use super::*;
use crate::model::ui_language::label;
use crate::msg::MsgBrowse;
use crate::msg::MsgVault;

mod choices;
mod move_menu;

use choices::{format_switch_item, presentation_menu};
use move_menu::move_stack_menu;

/// The More actions menu of a stack row, with the less common actions.
pub(super) fn more_actions(state: &State, stack: &StackRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let button = ui
        .menu_button(label(lang, "ui-items-more-actions"), |ui| {
            if ui
                .button(label(lang, "ui-items-more-memory"))
                .on_hover_text(label(lang, "ui-items-more-memory-hint"))
                .clicked()
            {
                out.push(Msg::Vault(MsgVault::Navigate(
                    crate::state::Screen::Rehearse,
                )));
                out.push(Msg::Memory(crate::setup::memory::MemoryMsg::StartStack(
                    stack.folder.clone(),
                )));
                ui.close();
            }
            ui.separator();
            if let Some(pick) = status_menu(ui, stack.status, None) {
                send(out, StackViewMsg::SetStatus(stack.uid, pick));
            }
            if ui
                .button(label(lang, "ui-items-more-details"))
                .on_hover_text(label(lang, "ui-items-more-details-hint"))
                .clicked()
            {
                out.push(Msg::Browse(MsgBrowse::OpenItem(stack.uid)));
                ui.close();
            }
            if ui
                .button(label(lang, "ui-items-more-select-all"))
                .on_hover_text(label(lang, "ui-items-more-select-all-hint"))
                .clicked()
            {
                send(out, StackViewMsg::Select(StackTab::List));
                out.push(Msg::Library(LibraryMsg::Bulk(
                    crate::library_bulk::BulkMsg::SelectAll(true),
                )));
                ui.close();
            }
            if ui
                .button(label(lang, "ui-items-export"))
                .on_hover_text(label(lang, "ui-items-export-hint"))
                .clicked()
            {
                let open = crate::transfer_ui::TransferMsg::Open(
                    crate::transfer_ui::Tab::Export,
                    Some(stack.folder.clone()),
                );
                out.push(Msg::Library(LibraryMsg::Transfer(open)));
                ui.close();
            }
            let ext = &state.extensions;
            if !(ext.card_types.is_empty() && ext.importers.is_empty())
                && ui
                    .button(label(lang, "ui-items-add-extension"))
                    .on_hover_text(label(lang, "ui-items-add-extension-hint"))
                    .clicked()
            {
                out.push(Msg::Modal(ModalMsg::OpenImport));
                ui.close();
            }
            if ui
                .button(label(lang, "ui-items-more-export-pdf"))
                .on_hover_text(label(lang, "ui-items-more-export-pdf-hint"))
                .clicked()
            {
                out.push(Msg::Pdf(crate::pdf_types::PdfMsg::Export(
                    crate::pdf_export_types::PdfExportMsg::Open(
                        studyfrog_service::pdf_export::ExportTarget::Stack(stack.folder.clone()),
                    ),
                )));
                ui.close();
            }
            if ui
                .button(label(lang, "ui-items-more-unmark"))
                .on_hover_text(label(lang, "ui-items-more-unmark-hint"))
                .clicked()
            {
                out.push(Msg::Modal(ModalMsg::AskUnmark(stack.folder.clone())));
                ui.close();
            }
            presentation_menu(lang, stack, ui, out);
            format_switch_item(lang, stack, ui, out);
            move_stack_menu(state, stack, ui, out);
        })
        .response
        .on_hover_text(label(lang, "ui-items-more-actions-hint"));
    crate::app_shot::stack_menu::open_if_asked(ui.ctx(), &stack.folder, &button);
}
