//! Split-screen PDF viewer layout: the side-by-side views with the rehearsal card or the editor,
//! and the keyboard shortcuts of the split. The jump button and the embedded pane are submodules.
use eframe::egui;

use crate::msg::Msg;
pub use crate::pdf_split_ui::{clamp_page_index, close_split, open_crop, set_split_ratio};
use crate::pdf_types::{PdfMsg, SplitPdfView};
use crate::state::State;

mod container;
mod header;
mod link;
mod pane;

pub use link::{jump_button, source_link};

/// Handle keyboard shortcuts for split pane resizing and dismissing.
pub fn handle_split_keys(split: &SplitPdfView, ui: &egui::Ui, out: &mut Vec<Msg>) {
    if ui.ctx().egui_wants_keyboard_input() {
        return;
    }
    let alt = |k| ui.input(|i| i.modifiers.alt && i.key_pressed(k));
    if alt(egui::Key::W) || alt(egui::Key::P) {
        out.push(Msg::Pdf(PdfMsg::CloseSplit));
    }
    if alt(egui::Key::OpenBracket) || alt(egui::Key::Minus) {
        out.push(Msg::Pdf(PdfMsg::SetSplitRatio(split.split_ratio - 0.05)));
    }
    if alt(egui::Key::CloseBracket) || alt(egui::Key::Plus) || alt(egui::Key::Equals) {
        out.push(Msg::Pdf(PdfMsg::SetSplitRatio(split.split_ratio + 0.05)));
    }
}

/// Render side-by-side split view with rehearsal card on left and PDF viewer on right.
pub fn draw_split_rehearse(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    container::draw_split_container(state, ui, out, super::run::draw);
}

/// Render side-by-side split view with document editor on left and PDF viewer on right.
pub fn draw_split_editor(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    container::draw_split_container(state, ui, out, super::editor::draw);
}
