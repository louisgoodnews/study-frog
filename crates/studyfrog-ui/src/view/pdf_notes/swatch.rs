//! One colour swatch of the mark bar: a square in the mark's colour, outlined when it is selected.
use eframe::egui::{self, Sense, Vec2};

use super::{SWATCH_DESKTOP, color_of};
use crate::view::pdf_touch;

/// Draw a colour swatch, sized for the active layout, and return its response for the click.
pub(super) fn swatch(ui: &mut egui::Ui, name: &str, selected: bool) -> egui::Response {
    let side = pdf_touch::min_height(SWATCH_DESKTOP, pdf_touch::active(ui.ctx()));
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
    let stroke = if selected {
        ui.visuals().selection.stroke
    } else {
        ui.visuals().widgets.inactive.bg_stroke
    };
    ui.painter()
        .rect_filled(rect.shrink(3.0), 4.0, color_of(name));
    ui.painter()
        .rect_stroke(rect.shrink(1.0), 5.0, stroke, egui::StrokeKind::Inside);
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Button,
            true,
            selected,
            crate::view::help::tr_args("ui-pdf-notes-colour-a11y", &[("name", name)]),
        )
    });
    response.on_hover_text(name)
}
