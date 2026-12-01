//! The stack page's overflow menu and its move submenu.
use super::*;
use crate::msg::MsgBrowse;
use crate::msg::MsgVault;

pub(super) fn more_actions(state: &State, stack: &StackRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let button = ui
        .menu_button("More actions", |ui| {
        if ui
            .button("Memory game")
            .on_hover_text("Plays a memory game with the cards of this stack, with the timing chosen in Rehearse.")
            .clicked()
        {
            out.push(Msg::Vault(MsgVault::Navigate(crate::state::Screen::Rehearse)));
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
            .button("Details")
            .on_hover_text("Shows the details of this item.")
            .clicked()
        {
            out.push(Msg::Browse(MsgBrowse::OpenItem(stack.uid)));
            ui.close();
        }
        if ui
            .button("Select all items (bulk edit)")
            .on_hover_text("Selects every item in the list for a bulk edit.")
            .clicked()
        {
            send(out, StackViewMsg::Select(StackTab::List));
            out.push(Msg::Library(LibraryMsg::Bulk(
                crate::library_bulk::BulkMsg::SelectAll(true),
            )));
            ui.close();
        }
        if ui
            .button("Export…")
            .on_hover_text("Opens the export dialog: choose a format and where to write the file.")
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
                .button("Add from extension…")
                .on_hover_text(
                    "Adds cards from a card type or importer that an extension provides.",
                )
                .clicked()
        {
            out.push(Msg::Modal(ModalMsg::OpenImport));
            ui.close();
        }
        if ui
            .button("Export to PDF…")
            .on_hover_text("Writes this as a PDF file you choose.")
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
            .button("Make normal folder…")
            .on_hover_text("Turns this stack back into a normal folder.")
            .clicked()
        {
            out.push(Msg::Modal(ModalMsg::AskUnmark(stack.folder.clone())));
            ui.close();
        }
        presentation_menu(stack, ui, out);
        format_switch_item(stack, ui, out);
        move_stack_menu(state, stack, ui, out);
    })
        .response
        .on_hover_text("Shows the less common actions.");
    crate::app_shot::stack_menu::open_if_asked(ui.ctx(), &stack.folder, &button);
}

pub(super) fn move_stack_menu(
    state: &State,
    stack: &StackRow,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let Some(vault) = &state.vault else { return };
    let targets: Vec<_> = vault
        .overview
        .stacks
        .iter()
        .filter(|s| {
            s.folder != stack.folder
                && !studyfrog_service::folder_ops::is_subpath_or_equal(&stack.folder, &s.folder)
                && Some(s.folder.as_str()) != stack.parent.as_deref()
        })
        .collect();
    if stack.parent.is_none() && targets.is_empty() {
        return;
    }
    ui.menu_button("Move stack…", |ui| {
        if stack.parent.is_some()
            && ui
                .button("Make standalone (top-level)")
                .on_hover_text("Moves this stack to the top level.")
                .clicked()
        {
            send(
                out,
                StackViewMsg::MoveStack(stack.folder.clone(), String::new()),
            );
            ui.close();
        }
        for s in targets {
            if ui
                .button(format!("Move under {}", s.title))
                .on_hover_text("Moves this under the chosen stack.")
                .clicked()
            {
                send(
                    out,
                    StackViewMsg::MoveStack(stack.folder.clone(), s.folder.clone()),
                );
                ui.close();
            }
        }
    })
    .response
    .on_hover_text("Moves this stack under another one.");
}

/// The format-comparison switch of this deck (STORY-0260). Off by default; the switch is the user's own choice.
fn format_switch_item(stack: &StackRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let on = stack.format_comparison;
    let label = if on {
        "Format comparison: on"
    } else {
        "Format comparison: off"
    };
    if ui
        .selectable_label(on, label)
        .on_hover_text(
            "Presents each item of this deck in one of the formats and compares them. Off by default.",
        )
        .clicked()
    {
        let msg = crate::stack_view_ui::format_switch::FormatMsg::Set(stack.folder.clone(), !on);
        send(out, StackViewMsg::FormatSwitch(msg));
        ui.close();
    }
}

/// The presentation choice of this deck. Text first is the default; the cards show no diagram yet.
fn presentation_menu(stack: &StackRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    use studyfrog_core::presentation::{Presentation, presentation_or_default};
    let current = presentation_or_default(stack.presentation);
    ui.menu_button("Presentation", |ui| {
        for (p, label, hover) in [
            (
                Presentation::TextFirst,
                "Text first",
                "Cards show their text (the default).",
            ),
            (
                Presentation::TextDiagram,
                "Text with a diagram",
                "Saved for this deck. The cards do not show a diagram yet.",
            ),
        ] {
            if ui
                .selectable_label(current == p, label)
                .on_hover_text(hover)
                .clicked()
            {
                let msg = crate::stack_view_ui::presentation::PresentationMsg::Set(
                    stack.folder.clone(),
                    p,
                );
                send(out, StackViewMsg::Presentation(msg));
                ui.close();
            }
        }
    })
    .response
    .on_hover_text("How this deck is presented. You choose it; the app does not.");
}
