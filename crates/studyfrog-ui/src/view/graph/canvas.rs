//! Paints the link graph on its canvas and reads the pointer: pan, zoom, hover and click.
//! The drawing is pure; the pointer's effects are messages.

use eframe::egui::{self, Color32, Pos2, Sense, Stroke};
use studyfrog_core::plan::ItemKind;
use studyfrog_graph::view::nearest;

use crate::graph::GraphState;
use crate::msg::{Msg, MsgGraph};

/// Radius of a node, in points.
const NODE_RADIUS: f32 = 3.5;
/// How close the pointer must be to a node to pick it, in points.
const PICK_RADIUS: f32 = 9.0;
/// Titles are drawn next to nodes only when zoomed in this far (and for the hovered node).
const LABEL_ZOOM: f32 = 3.0;
/// Most node titles drawn on one frame.
const MAX_LABELS: usize = 150;

/// The colour of a node: its kind picks one of the palette's colours.
fn kind_color(p: &crate::theme::Palette, kind: ItemKind) -> Color32 {
    match kind {
        ItemKind::Note => p.alt,
        ItemKind::Card => p.success,
        ItemKind::Question => p.warning,
    }
}

/// Draws the canvas: it reads the pointer and the scroll first, then paints the graph.
pub(super) fn canvas(g: &GraphState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let height = (ui.available_height() - 90.0).max(200.0);
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        Sense::click_and_drag(),
    );
    out.push(Msg::Graph(MsgGraph::GraphFrame {
        width: rect.width(),
        height: rect.height(),
    }));
    if response.dragged() {
        let d = response.drag_delta();
        out.push(Msg::Graph(MsgGraph::GraphPan(d.x, d.y)));
    }
    if response.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll != 0.0 {
            out.push(Msg::Graph(MsgGraph::GraphZoom((scroll * 0.002).exp())));
        }
    }
    let center = rect.center();
    let hover = response
        .hover_pos()
        .and_then(|p| nearest(&g.sx, &g.sy, p.x - center.x, p.y - center.y, PICK_RADIUS));
    if hover != g.hovered {
        out.push(Msg::Graph(MsgGraph::GraphHover(hover)));
    }
    if response.clicked()
        && let Some(i) = hover
    {
        out.push(Msg::Graph(MsgGraph::GraphClick(i)));
    }
    paint(g, ui, rect);
    if !g.settled {
        ui.ctx().request_repaint();
    }
}

/// Paints the frame, the edges and the nodes in view, and the titles of the nodes that are shown.
fn paint(g: &GraphState, ui: &egui::Ui, rect: egui::Rect) {
    let painter = ui.painter_at(rect);
    let pal = crate::theme::palette_of(ui);
    painter.rect(
        rect,
        8.0,
        ui.visuals().extreme_bg_color,
        Stroke::new(1.0, pal.border),
        egui::StrokeKind::Inside,
    );
    let c = rect.center();
    let at = |i: usize| Pos2::new(c.x + g.sx[i], c.y + g.sy[i]);
    let visible = rect.expand(40.0);
    let edge = Stroke::new(1.0, ui.visuals().weak_text_color().gamma_multiply(0.5));
    for &(a, b) in &g.graph.edges {
        let (pa, pb) = (at(a as usize), at(b as usize));
        if visible.contains(pa) || visible.contains(pb) {
            painter.line_segment([pa, pb], edge);
        }
    }
    let mut labels = 0;
    for (i, node) in g.graph.nodes.iter().enumerate() {
        let p = at(i);
        if !visible.contains(p) {
            continue;
        }
        let hovered = g.hovered == Some(i);
        painter.circle_filled(
            p,
            if hovered {
                NODE_RADIUS * 1.8
            } else {
                NODE_RADIUS
            },
            kind_color(&pal, node.kind),
        );
        if hovered || (g.view.zoom >= LABEL_ZOOM && labels < MAX_LABELS) {
            labels += 1;
            painter.text(
                p + egui::vec2(6.0, -6.0),
                egui::Align2::LEFT_BOTTOM,
                &node.title,
                crate::typo::font(ui, crate::typo::Tier::Caption),
                ui.visuals().text_color(),
            );
        }
    }
}
