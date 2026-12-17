//! The import and export dialog: pick the format and the scope, see the preview, choose what to do with duplicates, see the result.
mod rest;
pub use rest::*;

use eframe::egui::{self, ComboBox, RichText, vec2};

use crate::library_ui::LibraryMsg;
use crate::modal::ModalMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::transfer_ui::{Format, Tab, TransferMsg};
use crate::view::widgets::text_field;
use crate::view::{gradient_panel, home_hero};

/// Pushes a transfer message, wrapped as a library message, onto the output.
fn send(out: &mut Vec<Msg>, m: TransferMsg) {
    out.push(Msg::Library(LibraryMsg::Transfer(m)));
}

/// Draws the drop-down that picks what an export covers or where an import goes: the whole library or a stack, labelled by the given label.
pub(super) fn scope_menu(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>, label: &str) {
    let stacks: Vec<_> = state
        .vault
        .iter()
        .flat_map(|v| v.overview.stacks.iter())
        .collect();
    let (none, name) = if label == "Export" {
        ("Whole library", "Export what")
    } else {
        ("As the file says", "Import into")
    };
    let current = state
        .transfer
        .scope
        .as_ref()
        .and_then(|f| stacks.iter().find(|s| s.folder == *f))
        .map_or_else(|| none.to_owned(), |s| s.title.clone());
    ComboBox::from_label(name)
        .selected_text(current)
        .show_ui(ui, |ui| {
            if ui
                .selectable_label(state.transfer.scope.is_none(), none)
                .clicked()
            {
                send(out, TransferMsg::Scope(None));
            }
            for s in &stacks {
                if ui
                    .selectable_label(state.transfer.scope.as_deref() == Some(&s.folder), &s.title)
                    .clicked()
                {
                    send(out, TransferMsg::Scope(Some(s.folder.clone())));
                }
            }
        });
}

/// Draws the export mode choice, default without scheduling or advanced with it, with the export and cancel buttons.
fn mode_question(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let t = &state.transfer;
    ui.add_space(8.0);
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new("Export mode")
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong(),
        );
        ui.add_space(6.0);
        if ui
            .radio(!t.scheduling, "Default: without scheduling")
            .clicked()
        {
            send(out, TransferMsg::Mode(false));
        }
        if ui.radio(t.scheduling, "Advanced").clicked() {
            send(out, TransferMsg::Mode(true));
        }
        if t.scheduling {
            ui.add_space(4.0);
            ui.weak(
                "Advanced includes scheduling: the review history and the schedule (JSON only).",
            );
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui
                .add(egui::Button::new("Export").min_size(vec2(100.0, 32.0)))
                .on_hover_text("Writes the data to a file you choose.")
                .clicked()
            {
                send(out, TransferMsg::Export);
            }
            ui.add_space(6.0);
            if ui
                .add(egui::Button::new("Back").min_size(vec2(80.0, 32.0)))
                .on_hover_text("Goes back to the export options.")
                .clicked()
            {
                send(out, TransferMsg::BackToExport);
            }
        });
    });
}
