use super::*;

/// Draws a directed Bézier edge between source and target node rectangles.
pub fn draw_edge(
    painter: &Painter,
    edge: &CanvasEdge,
    from_rect: Rect,
    to_rect: Rect,
    color: Color32,
    bg_color: Color32,
) {
    let stroke = Stroke::new(1.5, color);
    let is_self_loop = from_rect == to_rect;

    let (p0, c1, c2, p1) = if is_self_loop {
        let w = from_rect.width();
        let top_y = from_rect.min.y;
        let pt0 = Pos2::new(from_rect.min.x + w * 0.3, top_y);
        let pt1 = Pos2::new(from_rect.min.x + w * 0.7, top_y);
        let ctrl1 = Pos2::new(from_rect.min.x + w * 0.1, top_y - 45.0);
        let ctrl2 = Pos2::new(from_rect.min.x + w * 0.9, top_y - 45.0);
        (pt0, ctrl1, ctrl2, pt1)
    } else {
        let (pt0, s0, pt1, s1) = best_anchors(from_rect, to_rect);
        let dist = pt0.distance(pt1);
        let delta = (dist * 0.35).clamp(20.0, 120.0);
        let ctrl1 = pt0 + anchor_normal(s0) * delta;
        let ctrl2 = pt1 + anchor_normal(s1) * delta;
        (pt0, ctrl1, ctrl2, pt1)
    };

    painter.add(CubicBezierShape::from_points_stroke(
        [p0, c1, c2, p1],
        false,
        Color32::TRANSPARENT,
        stroke,
    ));

    match edge.direction {
        CanvasEdgeDir::Forward => {
            draw_arrowhead(painter, p1, p1 - c2, color);
        }
        CanvasEdgeDir::Backward => {
            draw_arrowhead(painter, p0, p0 - c1, color);
        }
        CanvasEdgeDir::Bi => {
            draw_arrowhead(painter, p1, p1 - c2, color);
            draw_arrowhead(painter, p0, p0 - c1, color);
        }
        CanvasEdgeDir::Undirected => {}
    }

    if let Some(label) = &edge.label {
        let mid = eval_cubic_bezier(p0, c1, c2, p1, 0.5);
        draw_label_pill(painter, mid, label, bg_color, color);
    }
}
