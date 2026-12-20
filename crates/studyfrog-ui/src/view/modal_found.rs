//! The suggestions of the import dialog: what was found on this computer to import.

use eframe::egui::{self, RichText};
use studyfrog_service::xfer_discover::{Found, FoundKind};

use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::transfer_ui::TransferMsg;
use crate::view::kit;

/// Returns the display name of a found source kind: an Obsidian vault, an Anki package or an Anki profile.
fn kind_name(kind: FoundKind) -> &'static str {
    match kind {
        FoundKind::ObsidianVault => "Obsidian vault",
        FoundKind::AnkiPackage => "Anki package",
        FoundKind::AnkiProfile => "Anki profile",
    }
}

/// Draws one found source with its kind and details, and a Use button that picks it, except for an Anki profile, which is only named.
fn one(f: &Found, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        let what = kind_name(f.kind);
        kit::pill(ui, what, palette_of(ui).accent);
        ui.add_space(4.0);
        if f.kind == FoundKind::AnkiProfile {
            ui.label(RichText::new(format!("{} ({what}): {}", f.name, f.detail)).strong());
            return;
        }
        let label = format!("{} · {what} · {}", f.name, f.detail);
        let lbl = ui.label(RichText::new(&label).strong());
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if ui
                .button("Use")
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
    kit::section(ui, "Found on this computer");
    match &t.found {
        None => {
            ui.weak("Looking for Obsidian vaults and Anki files…");
        }
        Some(list) if list.is_empty() => {
            ui.weak("Nothing found here. Choose a file or folder below.");
        }
        Some(list) => {
            ui.weak("Nothing is read until you choose one; you see a preview first.");
            ui.add_space(2.0);
            for f in list {
                one(f, ui, out);
            }
        }
    }
    ui.separator();
}
