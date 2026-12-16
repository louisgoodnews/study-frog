//! The two-pane layout of the split view: the left pane from the caller, the embedded PDF pane on
//! the right, sized by the split ratio.
use eframe::egui;

use super::handle_split_keys;
use super::pane::draw_embedded_pdf_pane;
use crate::msg::Msg;
use crate::state::State;

/// Lay out the left pane through `draw_left` beside the embedded PDF pane, after the split keys.
pub(super) fn draw_split_container<F>(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
    draw_left: F,
) where
    F: FnOnce(&State, &mut egui::Ui, &mut Vec<Msg>),
{
    handle_split_keys(&state.split_pdf, ui, out);
    let total_w = ui.available_width();
    let ratio = state.split_pdf.split_ratio.clamp(0.2, 0.8);
    let left_w = (total_w * ratio).clamp(240.0, total_w - 200.0);
    let right_w = (total_w - left_w - 10.0).max(180.0);
    let height = ui.available_height();

    ui.horizontal_top(|ui| {
        let down = egui::Layout::top_down(egui::Align::Min);
        ui.allocate_ui_with_layout(egui::vec2(left_w, height), down, |ui| {
            draw_left(state, ui, out);
        });
        ui.separator();
        ui.allocate_ui_with_layout(egui::vec2(right_w, height), down, |ui| {
            draw_embedded_pdf_pane(state, ui, out);
        });
    });
}
