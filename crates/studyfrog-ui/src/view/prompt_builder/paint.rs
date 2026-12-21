//! Paints a prompt graph on the Builder canvas (EPIC-095 slice 3, DEC-0111): the edges first, then each node with its
//! kind, what it holds and its ports. Our own painter; the positions come from the canvas transform.

use eframe::egui::{self, Align2, CornerRadius, Pos2, Rect, Stroke, StrokeKind, Vec2};
use studyfrog_core::prompt_graph::{Edge, Node, PortType, PromptGraph, ports_of};

use super::labels::{kind_text, source_text};
use super::layout::{NODE_H, NODE_W, index_of, port_fraction};
use crate::canvas_types::{CanvasTransform, world_to_screen};
use crate::model::ui_language::LangState;
use crate::typo::{self, Tier};

/// Radius of a port's dot, in points.
const PORT_RADIUS: f32 = 4.5;

/// Paints the whole graph in `rect`. `points` holds each node's top-left corner in world units, in the order of the nodes.
pub fn paint(
    ui: &egui::Ui,
    rect: Rect,
    lang: &LangState,
    graph: &PromptGraph,
    points: &[(f64, f64)],
    tx: &CanvasTransform,
) {
    let painter = ui.painter_at(rect);
    let center = (rect.center().x, rect.center().y);
    let boxes: Vec<Rect> = points.iter().map(|&(x, y)| node_rect(tx, x, y, center)).collect();
    for edge in &graph.edges {
        edge_line(ui, &painter, graph, &boxes, edge);
    }
    for (node, node_box) in graph.nodes.iter().zip(&boxes) {
        node_box_paint(ui, &painter, lang, node, *node_box);
    }
}

/// The screen rectangle of the node whose top-left corner is at `(x, y)` in world units.
fn node_rect(tx: &CanvasTransform, x: f64, y: f64, center: (f32, f32)) -> Rect {
    let (x0, y0) = world_to_screen(tx, x, y, center);
    let (x1, y1) = world_to_screen(tx, x + NODE_W, y + NODE_H, center);
    Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x1, y1))
}

/// The point of port `index` of `count` on the left (input) or right (output) side of a node's box.
fn port_at(node_box: Rect, output: bool, index: usize, count: usize) -> Pos2 {
    let y = node_box.top() + node_box.height() * port_fraction(index, count);
    let x = if output { node_box.right() } else { node_box.left() };
    Pos2::new(x, y)
}

/// The colour of a port type: the source material and the text a step makes.
fn port_color(ui: &egui::Ui, port: PortType) -> egui::Color32 {
    let visuals = ui.visuals();
    match port {
        PortType::Source => visuals.hyperlink_color,
        PortType::Text => visuals.selection.stroke.color,
    }
}

/// Draws one edge from its output port to its input port. An edge whose nodes or ports are unknown is skipped.
fn edge_line(ui: &egui::Ui, painter: &egui::Painter, graph: &PromptGraph, boxes: &[Rect], edge: &Edge) {
    let (Some(a), Some(b)) = (index_of(graph, &edge.from), index_of(graph, &edge.to)) else {
        return;
    };
    let from_ports = ports_of(graph.nodes[a].kind);
    let to_ports = ports_of(graph.nodes[b].kind);
    let start = port_at(boxes[a], true, edge.from_port, from_ports.outputs.len());
    let end = port_at(boxes[b], false, edge.to_port, to_ports.inputs.len());
    let port = from_ports.outputs.get(edge.from_port).copied().unwrap_or(PortType::Source);
    painter.line_segment([start, end], Stroke::new(1.5, port_color(ui, port)));
}

/// Draws one node: its box, its kind and what it holds, and a dot for each port.
fn node_box_paint(
    ui: &egui::Ui,
    painter: &egui::Painter,
    lang: &LangState,
    node: &Node,
    node_box: Rect,
) {
    let visuals = ui.visuals();
    let radius = CornerRadius::same(8);
    painter.rect_filled(node_box, radius, visuals.extreme_bg_color);
    painter.rect_stroke(node_box, radius, Stroke::new(1.0, visuals.weak_text_color()), StrokeKind::Inside);
    let top = node_box.left_top();
    painter.text(
        top + Vec2::new(10.0, 8.0),
        Align2::LEFT_TOP,
        kind_text(lang, node.kind),
        typo::painter_font(painter, Tier::Label),
        visuals.strong_text_color(),
    );
    painter.text(
        top + Vec2::new(10.0, 28.0),
        Align2::LEFT_TOP,
        source_text(lang, node),
        typo::painter_font(painter, Tier::Caption),
        visuals.weak_text_color(),
    );
    let ports = ports_of(node.kind);
    for (output, list) in [(false, ports.inputs), (true, ports.outputs)] {
        for (index, port) in list.iter().enumerate() {
            let at = port_at(node_box, output, index, list.len());
            painter.circle_filled(at, PORT_RADIUS, port_color(ui, *port));
        }
    }
}
