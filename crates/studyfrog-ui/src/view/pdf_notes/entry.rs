//! One mark in the list of the PDF notes panel: its jump link, its actions and its note text.
use eframe::egui::{self, RichText, Sense, TextEdit, Vec2};
use studyfrog_config::pdf_marks::{MarkKind, PdfMark};

use super::{color_of, send};
use crate::msg::Msg;
use crate::pdf_draft_types::{DraftKind, DraftMsg};
use crate::pdf_mark_types::MarkMsg;
use crate::pdf_types::{PdfMsg, PdfView};

/// A short form of the covered text for the list: its first 120 characters, with dots if it is longer.
fn excerpt(text: &str) -> String {
    let short: String = text.chars().take(120).collect();
    if text.chars().count() > 120 {
        format!("{short} ...")
    } else {
        short
    }
}

/// One mark as a row: its colour, jump link, card and question buttons, delete, excerpt and note.
pub(super) fn entry(
    view: &PdfView,
    at: usize,
    mark: &PdfMark,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.push_id(mark.id, |ui| {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
            ui.painter().rect_filled(rect, 3.0, color_of(&mark.color));
            let kind = if mark.kind == MarkKind::Note {
                "Note"
            } else {
                "Highlight"
            };
            if ui
                .link(format!("{kind}, page {}", mark.page + 1))
                .on_hover_text("Jumps to this mark on the page.")
                .clicked()
            {
                send(out, MarkMsg::Jump(mark.id));
            }
            if mark.kind == MarkKind::Highlight {
                for (kind, label) in [(DraftKind::Card, "Card"), (DraftKind::Question, "Question")]
                {
                    if ui
                        .small_button(label)
                        .on_hover_text("Starts a new draft of this kind from the selected text.")
                        .clicked()
                    {
                        out.push(Msg::Pdf(PdfMsg::Draft(DraftMsg::Start(
                            kind,
                            Some(mark.id),
                        ))));
                    }
                }
            }
            if view.mark_to_delete == Some(mark.id) {
                ui.label(RichText::new("Delete this note? It cannot be undone.").strong());
                if ui
                    .small_button("Delete it")
                    .on_hover_text("Deletes this note from the PDF for good.")
                    .clicked()
                {
                    send(out, MarkMsg::Delete(mark.id));
                }
                if ui
                    .small_button("Keep it")
                    .on_hover_text("Keeps this note.")
                    .clicked()
                {
                    send(out, MarkMsg::KeepMark);
                }
            } else if ui
                .small_button("Delete")
                .on_hover_text("Asks you to confirm before this note is deleted.")
                .clicked()
            {
                send(out, MarkMsg::AskDelete(mark.id));
            }
        });
        match view.marks_now.get(at).copied().flatten() {
            Some(p) if p != mark.page => {
                ui.weak(format!("The text is now on page {}.", p + 1));
            }
            None if !mark.covered.is_empty() => {
                ui.weak("The text is no longer in this PDF.");
            }
            _ => {}
        }
        if !mark.covered.is_empty() {
            ui.label(RichText::new(excerpt(&mark.covered)).italics());
        }
        let mut note = mark.note.clone();
        let field = ui.add(
            TextEdit::multiline(&mut note)
                .hint_text("Add a note")
                .desired_rows(2)
                .desired_width(f32::INFINITY),
        );
        field.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::Role::TextInput,
                true,
                format!("Note for page {}", mark.page + 1),
            )
        });
        if note != mark.note {
            send(out, MarkMsg::EditNote(mark.id, note));
        }
        ui.separator();
    });
}
