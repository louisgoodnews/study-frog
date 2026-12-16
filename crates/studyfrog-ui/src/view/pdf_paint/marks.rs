//! The highlights and notes of the page: each mark as a translucent band or a solid note box.
use eframe::egui::{self, Rect, Vec2};
use studyfrog_config::pdf_marks::MarkKind;

use crate::pdf_types::PdfView;
use crate::view::pdf_notes;

/// Paint every mark of the shown page, highlights translucent and notes solid with an outline.
pub fn paint_marks(view: &PdfView, ui: &egui::Ui, rect: Rect, logical: f32) {
    for m in view.marks.iter().filter(|m| m.page == view.page) {
        let color = pdf_notes::color_of(&m.color);
        for r in &m.rects {
            let area = Rect::from_min_size(
                rect.min + Vec2::new(r.x, r.y) * logical,
                Vec2::new(r.width, r.height) * logical,
            );
            match m.kind {
                MarkKind::Highlight => {
                    ui.painter()
                        .rect_filled(area, 2.0, color.gamma_multiply(0.45));
                }
                MarkKind::Note => {
                    ui.painter().rect_filled(area, 3.0, color);
                    ui.painter().rect_stroke(
                        area,
                        3.0,
                        ui.visuals().widgets.active.fg_stroke,
                        egui::StrokeKind::Inside,
                    );
                }
            }
        }
    }
}
