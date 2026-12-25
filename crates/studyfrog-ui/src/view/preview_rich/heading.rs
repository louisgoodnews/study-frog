//! Headings that can be scrolled to, and the table of contents that asks for them.
use eframe::egui::{self, Align, Id, RichText};
use studyfrog_md::blocks::{Span, plain_text};

use super::Heading;
use crate::msg::Msg;
use crate::theme::palette_of;
use crate::view::games::ui_text;
use crate::view::preview::spans_line;

/// The heading the table of contents asked to scroll to. Temporary data is keyed by its type, so the null id will do.
#[derive(Clone)]
struct ScrollTo(String);

/// A heading; when the table of contents asked for it, the preview scrolls here.
pub fn heading(ui: &mut egui::Ui, (level, spans): (u8, &[Span]), out: &mut Vec<Msg>) {
    let text = plain_text(spans);
    let r = ui
        .scope(|ui| spans_line(ui, spans, Some(level), out))
        .response;
    if level == 1 {
        // Levels 1 and 2 share the heading size; a hairline under the title tells them apart.
        ui.separator();
    }
    let wanted = ui.data(|d| d.get_temp::<ScrollTo>(Id::NULL));
    if wanted.is_some_and(|w| w.0 == text) {
        r.scroll_to_me(Some(Align::TOP));
        ui.data_mut(|d| d.remove::<ScrollTo>(Id::NULL));
    }
}

/// The table of contents: the headings with their indent; clicking one scrolls to it.
pub fn toc(ui: &mut egui::Ui, headings: &[Heading]) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(ui_text("ui-editor-preview-contents")).strong());
        if headings.is_empty() {
            ui.label(
                RichText::new(ui_text("ui-editor-preview-no-headings"))
                    .color(palette_of(ui).text_weak),
            );
        }
        let top = headings.iter().map(|(l, _)| *l).min().unwrap_or(1);
        for (level, text) in headings {
            ui.horizontal(|ui| {
                ui.add_space(f32::from(level - top) * 14.0);
                if ui
                    .link(text)
                    .on_hover_text(ui_text("ui-editor-preview-scroll-hint"))
                    .clicked()
                {
                    ui.data_mut(|d| d.insert_temp(Id::NULL, ScrollTo(text.clone())));
                    ui.ctx().request_repaint();
                }
            });
        }
    });
}
