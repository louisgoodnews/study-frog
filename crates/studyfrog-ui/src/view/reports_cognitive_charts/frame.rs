//! The frame shared by the cognitive charts: the plotting area with its room for labels, the two
//! axes, and the text labels drawn with the painter.
use eframe::egui::{self, Align2, Pos2, Rect, Sense, Stroke, Vec2};

/// Height of a chart, in points.
const HEIGHT: f32 = 220.0;
/// Room left of the plot for the value labels, in points.
const LEFT: f32 = 88.0;
/// Room below the plot for the value labels, in points.
const BOTTOM: f32 = 30.0;
/// Widest a chart is drawn, in points.
const MAX_WIDTH: f32 = 560.0;

/// The plotting area, with a frame allocated at the available width.
pub(super) fn area(ui: &mut egui::Ui) -> (Rect, egui::Painter) {
    let width = ui.available_width().min(MAX_WIDTH);
    let (resp, painter) = ui.allocate_painter(Vec2::new(width, HEIGHT), Sense::hover());
    let r = resp.rect;
    let plot = Rect::from_min_max(
        Pos2::new(r.left() + LEFT, r.top() + 12.0),
        Pos2::new(r.right() - 12.0, r.bottom() - BOTTOM),
    );
    (plot, painter)
}

/// The two axes, drawn from the plotting area's bottom-left corner.
pub(super) fn axes(painter: &egui::Painter, r: Rect, color: egui::Color32) {
    let stroke = Stroke::new(1.0, color);
    painter.line_segment([r.left_bottom(), r.right_bottom()], stroke);
    painter.line_segment([r.left_bottom(), r.left_top()], stroke);
}

/// One text label on the chart, anchored at `at` with the given alignment and caption size.
pub(super) fn label(
    painter: &egui::Painter,
    at: Pos2,
    align: Align2,
    text: &str,
    color: egui::Color32,
) {
    painter.text(
        at,
        align,
        text,
        crate::typo::painter_font(painter, crate::typo::Tier::Caption),
        color,
    );
}
