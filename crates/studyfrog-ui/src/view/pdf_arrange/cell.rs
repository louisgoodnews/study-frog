//! One page cell of the arrange grid: its thumbnail, its selection frame and its caption.

use eframe::egui::{self, Rect, Sense, Vec2};

use crate::msg::Msg;
use crate::pdf_arrange_types::{Arrange, ArrangeMsg};
use crate::pdf_types::{PageKey, PdfMsg, PdfView, THUMB_SCALE_MILLI};
use crate::view::pdf_page::{mark_used, picture_for, texture};

use super::send;

/// The side length of a cell, in points; the caption sits under it.
const CELL: f32 = 130.0;

/// Draws the cell for the page at position `at`: its picture, its selection frame and its caption.
pub(super) fn cell(view: &PdfView, a: &Arrange, at: usize, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let step = a.plan[at];
    let (rect, response) = ui.allocate_exact_size(Vec2::new(CELL, CELL + 18.0), Sense::click());
    let area = Rect::from_min_size(rect.min, Vec2::splat(CELL));
    let size = view
        .info
        .as_ref()
        .filter(|_| step.source == 0)
        .and_then(|i| i.pages.get(step.page));
    let fit = size.map_or(Vec2::splat(CELL * 0.8), |s| {
        let k = (CELL * 0.9) / s.width.max(s.height).max(1.0);
        Vec2::new(s.width * k, s.height * k)
    });
    if ui.is_rect_visible(rect) {
        let key = PageKey {
            page: step.page,
            scale_milli: THUMB_SCALE_MILLI,
        };
        match picture_for(view, key).filter(|_| step.source == 0) {
            Some(px) => {
                let tex = texture(ui.ctx(), &view.path, key, &px);
                let image = egui::Image::new(&tex)
                    .fit_to_exact_size(fit)
                    .rotate((step.rotate as f32).to_radians(), Vec2::splat(0.5));
                image.paint_at(ui, Rect::from_center_size(area.center(), fit));
                mark_used(view, key, out);
            }
            None => {
                ui.painter().rect_filled(
                    Rect::from_center_size(area.center(), fit),
                    2.0,
                    ui.visuals().extreme_bg_color,
                );
                if step.source == 0 {
                    out.push(Msg::Pdf(PdfMsg::Need(key)));
                }
            }
        }
    }
    if a.selected == Some(at) {
        ui.painter().rect_stroke(
            area,
            4.0,
            ui.visuals().selection.stroke,
            egui::StrokeKind::Inside,
        );
    }
    let from = if step.source == 0 {
        String::new()
    } else {
        format!(" (file {})", step.source + 1)
    };
    let turn = if step.rotate == 0 {
        String::new()
    } else {
        format!(", turned {}", step.rotate)
    };
    let text = format!("{}: page {}{from}{turn}", at + 1, step.page + 1);
    ui.painter().text(
        rect.left_bottom() + Vec2::new(4.0, -2.0),
        egui::Align2::LEFT_BOTTOM,
        &text,
        crate::typo::font(ui, crate::typo::Tier::Caption),
        ui.visuals().text_color(),
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Button,
            true,
            a.selected == Some(at),
            text.clone(),
        )
    });
    if response.clicked() {
        send(out, ArrangeMsg::Select(at));
    }
}
