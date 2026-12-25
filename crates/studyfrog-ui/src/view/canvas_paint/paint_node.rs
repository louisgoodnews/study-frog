use super::*;

/// Paints a single canvas node card with selection and hover styling.
pub fn paint_node(
    painter: &Painter,
    node: &CanvasNode,
    tx: &CanvasTransform,
    center: (f32, f32),
    (selected, hovered): (bool, bool),
    p: &Palette,
) {
    let (sx, sy) = world_to_screen(tx, node.x, node.y, center);
    let sw = (node.width * tx.zoom) as f32;
    let sh = (node.height * tx.zoom) as f32;
    let rect = EguiRect::from_min_size(Pos2::new(sx, sy), Vec2::new(sw, sh));

    let stroke = if selected {
        Stroke::new(2.5, p.accent)
    } else if hovered {
        Stroke::new(1.8, tint(p.accent, 160))
    } else {
        Stroke::new(1.0, p.border)
    };

    let bg = if hovered { p.surface_hover } else { p.surface };
    painter.rect_filled(rect, 6.0, bg);
    painter.rect_stroke(rect, 6.0, stroke, eframe::egui::StrokeKind::Inside);

    if sw < 30.0 || sh < 15.0 {
        return;
    }

    let kind_label = crate::view::help::tr(match node.kind {
        CanvasNodeKind::Item | CanvasNodeKind::Card => "ui-misc-canvas-badge-card",
        CanvasNodeKind::Note => "ui-misc-canvas-badge-note",
        CanvasNodeKind::Text => "ui-misc-canvas-badge-text",
    });
    let kind_color = match node.kind {
        CanvasNodeKind::Item | CanvasNodeKind::Card => p.success,
        CanvasNodeKind::Note => p.alt,
        CanvasNodeKind::Text => p.text_weak,
    };

    let title_text = node
        .label
        .as_deref()
        .unwrap_or_else(|| node.item_id.as_deref().unwrap_or(&node.id));

    let badge_font = FontId::proportional((9.0 * tx.zoom as f32).clamp(8.0, 11.0));
    let badge_galley = painter.layout_no_wrap(kind_label, badge_font, kind_color);
    painter.galley(Pos2::new(sx + 8.0, sy + 6.0), badge_galley, kind_color);

    if sh > 35.0 {
        let title_font = FontId::proportional((12.0 * tx.zoom as f32).clamp(10.0, 14.0));
        let title_galley = painter.layout(
            title_text.to_string(),
            title_font,
            p.text,
            (sw - 16.0).max(10.0),
        );
        painter.galley(Pos2::new(sx + 8.0, sy + 22.0), title_galley, p.text);
    }
}
