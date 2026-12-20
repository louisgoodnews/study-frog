//! The page body of the help screen: the page's blocks, or the editor, or a note that it is gone.
//!
//! The top row and the editor span the row (TASK-0332, DEC-0069); the page's prose stays at the reading measure.

use eframe::egui::{self, RichText};

use super::bar::top_row;
use crate::help_types::{HelpMsg, HelpState};
use crate::msg::{Msg, MsgEditor};
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;

/// The page on the right: its top row, then its editor, or its blocks, or a note that it no longer exists.
pub(super) fn page(state: &State, help: &HelpState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    top_row(state, help, ui, out);
    ui.add_space(4.0);
    if let Some(edit) = &help.edit {
        crate::view::help_edit::editor(edit, ui, out);
        return;
    }
    kit::reading(ui, |ui| body(help, ui, out));
}

/// The page's blocks at the reading measure, or the note that the page no longer exists.
fn body(help: &HelpState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if help.blocks.is_empty() {
        let weak = palette_of(ui).text_weak;
        ui.label(RichText::new("This page no longer exists.").color(weak));
        return;
    }
    let mut links = Vec::new();
    crate::view::preview::draw_blocks(ui, &help.blocks, &mut links);
    out.extend(links.into_iter().map(|m| match m {
        Msg::Editor(MsgEditor::OpenLink(target)) => Msg::Help(HelpMsg::Link(target)),
        other => other,
    }));
}
