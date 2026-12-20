//! The library screen: stack list on the left, overview or the selected stack on the right.

mod cards;
mod list;
mod overview;

use eframe::egui::{self};
use studyfrog_store::overview::StackRow;

use crate::msg::Msg;
use crate::state::{Selection, State};
use crate::view::items;

use self::list::stack_list;
use self::overview::overview;

/// Both halves of the screen.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if state.vault.is_none() {
        return;
    }
    let rtl = crate::view::mirror::on(state);
    crate::view::mirror::start_panel("stack-list", rtl)
        .default_size(220.0)
        .size_range(170.0..=320.0)
        .show(ui, |ui| {
            let mut mirrored = crate::view::mirror::child(ui, rtl);
            let ui = mirrored.as_mut().unwrap_or(ui);
            stack_list(state, ui, out)
        });
    egui::Frame::new()
        .inner_margin(egui::Margin {
            left: 16,
            ..egui::Margin::ZERO
        })
        .show(ui, |ui| match &state.browser.selection {
            Selection::Nothing if state.library.show_overview => overview(state, ui, out),
            _ => items::draw(state, ui, out),
        });
}

/// Nesting depth of each stack: how many stacks it sits inside.
pub(super) fn depth(stacks: &[StackRow], s: &StackRow) -> usize {
    let mut n = 0;
    let mut up = s.parent.as_deref();
    while let Some(p) = up {
        n += 1;
        up = stacks
            .iter()
            .find(|x| x.folder == p)
            .and_then(|x| x.parent.as_deref());
    }
    n
}
