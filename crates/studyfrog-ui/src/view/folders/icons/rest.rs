use super::*;

/// Paints the file icon of an entry into the given rectangle, in the colour of its kind.
pub(in crate::view::folders::icons) fn paint_file(
    painter: &egui::Painter,
    rect: Rect,
    kind: &EntryKind,
    pal: &Palette,
) {
    let w = rect.width();
    let h = rect.height();
    let page = Rect::from_min_max(
        pos2(rect.left() + w * 0.16, rect.top() + h * 0.08),
        pos2(rect.right() - w * 0.16, rect.bottom() - h * 0.08),
    );
    let r = (w * 0.08).clamp(2.0, 6.0) as u8;
    painter.rect_filled(page, CornerRadius::same(r), pal.surface_hover);
    painter.rect_stroke(
        page,
        CornerRadius::same(r),
        Stroke::new(1.0, pal.border),
        egui::StrokeKind::Inside,
    );

    // Folded top-right corner accent
    let fold = (page.width() * 0.28).max(4.0);
    let corner = vec![
        Pos2::new(page.right() - fold, page.top()),
        Pos2::new(page.right(), page.top() + fold),
        Pos2::new(page.right() - fold, page.top() + fold),
    ];
    painter.add(egui::Shape::convex_polygon(
        corner,
        pal.border,
        Stroke::NONE,
    ));

    match kind {
        EntryKind::Markdown => {
            for idx in 0..3 {
                let y = page.top() + page.height() * (0.42 + idx as f32 * 0.16);
                let x2 = if idx == 2 {
                    page.right() - page.width() * 0.30
                } else {
                    page.right() - page.width() * 0.18
                };
                painter.line_segment(
                    [pos2(page.left() + page.width() * 0.18, y), pos2(x2, y)],
                    Stroke::new(1.5, pal.text_weak),
                );
            }
        }
        EntryKind::Pdf => {
            let band = Rect::from_min_max(
                pos2(page.left() + 2.0, page.center().y - page.height() * 0.10),
                pos2(page.right() - 2.0, page.center().y + page.height() * 0.22),
            );
            painter.rect_filled(band, CornerRadius::same(2), pal.accent);
            if w >= 28.0 {
                painter.text(
                    band.center(),
                    Align2::CENTER_CENTER,
                    "PDF",
                    FontId::proportional((h * 0.20).clamp(8.0, 12.0)),
                    pal.text,
                );
            }
        }
        EntryKind::Image => {
            let inner = page.shrink2(Vec2::new(page.width() * 0.16, page.height() * 0.22));
            painter.circle_filled(
                pos2(
                    inner.left() + inner.width() * 0.28,
                    inner.top() + inner.height() * 0.28,
                ),
                (inner.width() * 0.14).max(2.0),
                pal.warning,
            );
            let hill = vec![
                pos2(inner.left(), inner.bottom()),
                pos2(inner.center().x, inner.top() + inner.height() * 0.35),
                pos2(inner.right(), inner.bottom()),
            ];
            painter.add(egui::Shape::convex_polygon(hill, pal.accent, Stroke::NONE));
        }
        EntryKind::Other(ext) => {
            if w >= 28.0 {
                let tag: String = ext.chars().take(4).collect();
                painter.text(
                    page.center(),
                    Align2::CENTER_CENTER,
                    tag,
                    FontId::proportional((h * 0.20).clamp(8.0, 12.0)),
                    pal.text_weak,
                );
            }
        }
        EntryKind::Folder => {}
    }
}
