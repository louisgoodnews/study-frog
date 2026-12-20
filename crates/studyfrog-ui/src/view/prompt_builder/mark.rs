//! Marks the selected node or edge on the Builder canvas (EPIC-095 removal and undo): a ring round a node, and a heavier
//! line for an edge. Drawn over the graph, in the selection colour.

use eframe::egui::{self, CornerRadius, Pos2, Rect, Stroke, StrokeKind};
use studyfrog_core::prompt_graph::PromptGraph;

use super::layout::{NODE_H, NODE_W};
use super::select::ends;
use crate::canvas_types::{CanvasTransform, world_to_screen};
use crate::prompt_edit::Selection;

/// Draws the mark of the selection, if there is one and it is still in the graph.
pub fn mark(
    ui: &egui::Ui,
    graph: &PromptGraph,
    points: &[(f64, f64)],
    tx: &CanvasTransform,
    center: (f32, f32),
    selection: Option<&Selection>,
) {
    let stroke = Stroke::new(2.5, ui.visuals().selection.stroke.color);
    match selection {
        Some(Selection::Node(id)) => {
            let Some(i) = graph.nodes.iter().position(|n| &n.id == id) else {
                return;
            };
            let (x, y) = points[i];
            let (x0, y0) = world_to_screen(tx, x, y, center);
            let (x1, y1) = world_to_screen(tx, x + NODE_W, y + NODE_H, center);
            let rect = Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x1, y1));
            ui.painter()
                .rect_stroke(rect, CornerRadius::same(8), stroke, StrokeKind::Outside);
        }
        Some(Selection::Edge(edge)) => {
            let Some((a, b)) = ends(graph, points, edge) else {
                return;
            };
            let (ax, ay) = world_to_screen(tx, a.0, a.1, center);
            let (bx, by) = world_to_screen(tx, b.0, b.1, center);
            ui.painter()
                .line_segment([Pos2::new(ax, ay), Pos2::new(bx, by)], stroke);
        }
        None => {}
    }
}
