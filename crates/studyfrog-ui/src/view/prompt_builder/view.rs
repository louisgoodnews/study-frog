//! The Builder canvas (EPIC-095 slice 4): it fills the rest of the Builder's space, pans on a drag from empty space and
//! zooms on the wheel. A drag from a title moves the node, and a drag from an output dot to an input dot connects them.
//! The transform and the drag are UI state kept in the egui memory; only the finished drag sends a message.

use eframe::egui::{self, Pos2, Rect, Sense, Stroke};
use std::collections::BTreeMap;
use studyfrog_core::prompt_graph::{PromptGraph, ports_of};

use super::drag::{Drag, finish, start, track};
use super::hit::{hit, points, port_at};
use super::layout::{initial_pan, positions};
use super::mark::mark;
use super::paint::paint;
use super::select::select_at;
use crate::canvas_types::{CanvasTransform, screen_to_world, world_to_screen};
use crate::canvas_ui::{apply_pan, apply_zoom_at};
use crate::model::ui_language::LangState;
use crate::msg::Msg;
use crate::prompt_edit::{EditMsg, Selection, Spot};
use crate::prompts_ui::PromptsMsg;

/// Shows the graph on a canvas that fills the rest of the space, and keeps the pan, the zoom and any drag in progress.
pub fn show(
    ui: &mut egui::Ui,
    lang: &LangState,
    graph: &PromptGraph,
    spots: &BTreeMap<String, Spot>,
    selection: Option<&Selection>,
    out: &mut Vec<Msg>,
) {
    let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
    let center = (rect.center().x, rect.center().y);
    let id = ui.id().with("prompt_builder_transform");
    let mut tx = ui
        .data(|d| d.get_temp::<CanvasTransform>(id))
        .unwrap_or_else(|| {
            let (pan_x, pan_y) = initial_pan(&positions(graph));
            CanvasTransform {
                pan_x,
                pan_y,
                zoom: 1.0,
            }
        });
    let drag_id = ui.id().with("prompt_builder_drag");
    let mut drag = ui
        .data(|d| d.get_temp::<Drag>(drag_id))
        .unwrap_or(Drag::Idle);
    let mut at = points(graph, spots);
    if response.drag_started() {
        let press = ui
            .input(|i| i.pointer.press_origin())
            .map(|p| to_world(&tx, p, center));
        drag = start(graph, press.and_then(|w| hit(graph, &at, w)), &at);
    }
    if response.dragged() {
        let d = response.drag_delta();
        if matches!(drag, Drag::Pan) {
            apply_pan(&mut tx, d.x, d.y);
        } else {
            track(&mut drag, d.x, d.y, tx.zoom);
        }
    }
    if response.drag_stopped() {
        let release = response
            .interact_pointer_pos()
            .and_then(|p| hit(graph, &at, to_world(&tx, p, center)));
        if let Some(msg) = finish(graph, &drag, release) {
            out.push(Msg::Prompts(PromptsMsg::Edit(msg)));
        }
        drag = Drag::Idle;
    }
    if response.clicked() {
        let press = response.interact_pointer_pos().map(|p| to_world(&tx, p, center));
        let sel = press.and_then(|w| select_at(graph, &at, w));
        out.push(Msg::Prompts(PromptsMsg::Edit(EditMsg::Select(sel))));
    }
    if let Drag::Move {
        id: node_id,
        origin,
        delta,
    } = &drag
    {
        if let Some(i) = graph.nodes.iter().position(|n| &n.id == node_id) {
            at[i] = (origin.0 + delta.0, origin.1 + delta.1);
        }
    }
    input(ui, &response, rect, &mut tx);
    ui.data_mut(|d| {
        d.insert_temp(id, tx.clone());
        d.insert_temp(drag_id, drag.clone());
    });
    paint(ui, rect, lang, graph, &at, &tx);
    mark(ui, graph, &at, &tx, center, selection);
    link_preview(ui, graph, &at, &tx, center, &drag);
}

/// A screen position in world units.
fn to_world(tx: &CanvasTransform, p: Pos2, center: (f32, f32)) -> (f64, f64) {
    screen_to_world(tx, p.x, p.y, center)
}

/// Draws the connection being dragged, from its output port to the pointer. Nothing is drawn for other drags.
fn link_preview(
    ui: &egui::Ui,
    graph: &PromptGraph,
    at: &[(f64, f64)],
    tx: &CanvasTransform,
    center: (f32, f32),
    drag: &Drag,
) {
    let Drag::Link { from } = drag else {
        return;
    };
    let Some(pointer) = ui.input(|i| i.pointer.latest_pos()) else {
        return;
    };
    let Some(i) = graph.nodes.iter().position(|n| n.id == from.0) else {
        return;
    };
    let count = ports_of(graph.nodes[i].kind).outputs.len();
    let (x, y) = port_at(at[i], true, from.1, count);
    let (sx, sy) = world_to_screen(tx, x, y, center);
    let stroke = Stroke::new(1.5, ui.visuals().hyperlink_color);
    ui.painter()
        .line_segment([Pos2::new(sx, sy), pointer], stroke);
}

/// Pans by a drag from empty space and zooms about the pointer by the wheel, while the pointer is over the canvas.
fn input(ui: &egui::Ui, response: &egui::Response, rect: Rect, tx: &mut CanvasTransform) {
    if response.hovered() {
        let (scroll, cursor) = ui.input(|i| (i.smooth_scroll_delta.y, i.pointer.hover_pos()));
        if scroll != 0.0 {
            let at = cursor.unwrap_or(rect.center());
            let center = (rect.center().x, rect.center().y);
            apply_zoom_at(tx, (scroll * 0.002).exp(), (at.x, at.y), center);
        }
    }
}
