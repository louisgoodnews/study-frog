//! Highlights and notes in the PDF screen: the colour and tool bar, and the list of every mark.

use eframe::egui::{self, Color32};
use studyfrog_config::pdf_marks::{MARK_COLORS, mark_rgb};

use crate::model::ui_language::{LangState, label};
use crate::msg::Msg;
use crate::pdf_mark_types::MarkMsg;
use crate::pdf_types::{PdfMsg, PdfView};

mod entry;
mod swatch;

use entry::entry;
use swatch::swatch;

/// Push a mark message onto the output list of the panel.
fn send(out: &mut Vec<Msg>, m: MarkMsg) {
    out.push(Msg::Pdf(PdfMsg::Marks(m)));
}

/// The colour of a mark as an egui colour.
pub fn color_of(name: &str) -> Color32 {
    let [r, g, b] = mark_rgb(name);
    Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

/// The side of a colour swatch on the desktop layout, in points: the DEC-0008 floor of 24 pt (BUG-0062).
/// The touch layout raises it to 44 pt through `pdf_touch::min_height`.
pub const SWATCH_DESKTOP: f32 = 24.0;

/// The row under the toolbar: colour, highlight the selection, place a note.
pub fn bar(view: &PdfView, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        ui.label(label(lang, "ui-pdf-notes-mark-with"));
        for (name, _) in MARK_COLORS {
            if swatch(ui, name, view.color == name).clicked() {
                send(out, MarkMsg::Color(name.to_owned()));
            }
        }
        let can = !view.selection.is_empty();
        if ui
            .add_enabled(
                can,
                egui::Button::new(label(lang, "ui-pdf-notes-highlight")),
            )
            .on_hover_text(label(lang, "ui-pdf-notes-highlight-hint"))
            .clicked()
        {
            send(out, MarkMsg::Highlight);
        }
        let place = egui::Button::selectable(view.placing_note, label(lang, "ui-pdf-notes-place"));
        if ui
            .add(place)
            .on_hover_text(label(lang, "ui-pdf-notes-place-hint"))
            .clicked()
        {
            send(out, MarkMsg::ToggleNoteMode);
        }
    });
}

/// Every mark of the file, in page order.
pub fn list(view: &PdfView, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if view.marks.is_empty() {
        ui.weak(label(lang, "ui-pdf-notes-empty"));
        return;
    }
    let mut order: Vec<usize> = (0..view.marks.len()).collect();
    order.sort_by_key(|i| (view.marks[*i].page, view.marks[*i].id));
    for at in order {
        entry(view, at, &view.marks[at], lang, ui, out);
    }
}
