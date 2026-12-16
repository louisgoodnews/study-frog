//! The words of a page picture: the search hits and the words the user has selected.
use eframe::egui::{self, Color32, Rect, Vec2};

use crate::pdf_select::matching_words;
use crate::pdf_types::PdfView;
use crate::theme::{palette_of, tint};

/// Paint the search hits in yellow and the selected words in the accent tint.
pub fn paint_words(view: &PdfView, ui: &egui::Ui, rect: Rect, logical: f32) {
    let Some(text) = &view.text else { return };
    let p = palette_of(ui);
    let boxed = |i: usize| {
        let w = &text.words[i];
        Rect::from_min_size(
            rect.min + Vec2::new(w.x, w.y) * logical,
            Vec2::new(w.width, w.height) * logical,
        )
    };
    for i in matching_words(&text.words, &view.query) {
        ui.painter().rect_filled(
            boxed(i),
            2.0,
            Color32::from_rgba_unmultiplied(255, 214, 0, 110),
        );
    }
    for i in view.selection.iter().filter(|i| **i < text.words.len()) {
        ui.painter().rect_filled(boxed(*i), 2.0, tint(p.accent, 90));
    }
}
