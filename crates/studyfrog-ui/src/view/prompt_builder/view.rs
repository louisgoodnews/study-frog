//! The Builder canvas region (EPIC-095 slice 3): it takes the rest of the Builder's space, pans on a drag and zooms on the
//! wheel. The transform is UI state kept in the egui memory, so the canvas sends no message to the application.

use eframe::egui::{self, Rect, Sense};
use studyfrog_core::prompt_graph::PromptGraph;

use super::layout::{initial_pan, positions};
use super::paint::paint;
use crate::canvas_types::CanvasTransform;
use crate::canvas_ui::{apply_pan, apply_zoom_at};
use crate::model::ui_language::LangState;

/// Shows the graph on a canvas that fills the rest of the space, and keeps the pan and zoom the user set.
pub fn show(ui: &mut egui::Ui, lang: &LangState, graph: &PromptGraph) {
    let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::drag());
    let points = positions(graph);
    let id = ui.id().with("prompt_builder_transform");
    let mut tx = ui.data(|d| d.get_temp::<CanvasTransform>(id)).unwrap_or_else(|| {
        let (pan_x, pan_y) = initial_pan(&points);
        CanvasTransform {
            pan_x,
            pan_y,
            zoom: 1.0,
        }
    });
    input(ui, &response, rect, &mut tx);
    ui.data_mut(|d| d.insert_temp(id, tx.clone()));
    paint(ui, rect, lang, graph, &points, &tx);
}

/// Pans by the drag and zooms about the pointer by the wheel, while the pointer is over the canvas.
fn input(ui: &egui::Ui, response: &egui::Response, rect: Rect, tx: &mut CanvasTransform) {
    if response.dragged() {
        let delta = response.drag_delta();
        apply_pan(tx, delta.x, delta.y);
    }
    if response.hovered() {
        let (scroll, cursor) = ui.input(|i| (i.smooth_scroll_delta.y, i.pointer.hover_pos()));
        if scroll != 0.0 {
            let at = cursor.unwrap_or(rect.center());
            let center = (rect.center().x, rect.center().y);
            apply_zoom_at(tx, (scroll * 0.002).exp(), (at.x, at.y), center);
        }
    }
}
