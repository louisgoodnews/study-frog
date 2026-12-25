use eframe::egui::{self, Align2, FontId, RichText, Sense, Stroke};
use studyfrog_service::home::HomeSummary;

use super::card;
use crate::model::ui_language::{LangState, label};
use crate::theme::palette_of;
use crate::theme::style::style_of;
use crate::theme_space::rhythm_of;
use crate::view::home_ring;

/// The width and height of the statistic ring, in points.
const RING_SIZE: f32 = 150.0;
/// The width of the stroke of the statistic ring, in points.
const RING_WIDTH: f32 = 10.0;

/// The statistic ring card: the reviews done today against those still ready, with its label.
pub(super) fn ring_card(h: &HomeSummary, lang: &LangState, width: f32, ui: &mut egui::Ui) {
    let p = palette_of(ui);
    let s = style_of(&p);
    card(ui, |ui| {
        ui.set_width(width - 2.0 * rhythm_of(ui).card);
        ui.vertical_centered(|ui| {
            let fraction = home_ring::fraction(
                h.reviews_today,
                h.reviews_today + u32::try_from(h.ready_today).unwrap_or(u32::MAX),
            );
            let (rect, _) =
                ui.allocate_exact_size(egui::vec2(RING_SIZE, RING_SIZE), Sense::hover());
            let centre = rect.center();
            let radius = RING_SIZE / 2.0 - RING_WIDTH;
            let number_size = crate::typo::size(ui, crate::typo::Tier::Heading);
            let painter = ui.painter();
            painter.circle_stroke(centre, radius, Stroke::new(RING_WIDTH, s.ring_track));
            painter.add(egui::Shape::line(
                home_ring::arc_points(centre, radius, fraction, 64),
                Stroke::new(RING_WIDTH, s.ring_fill),
            ));
            painter.text(
                centre,
                Align2::CENTER_CENTER,
                h.reviews_today.to_string(),
                FontId::proportional(number_size),
                p.text,
            );
            ui.label(
                RichText::new(label(lang, "ui-settings-home-reviews-today")).color(p.text_weak),
            );
        });
    });
}
