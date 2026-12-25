//! One mark in the list of the PDF notes panel: its jump link, its actions and its note text.
use eframe::egui::{self, RichText, Sense, TextEdit, Vec2};
use studyfrog_config::pdf_marks::{MarkKind, PdfMark};

use super::{color_of, send};
use crate::model::ui_language::{LangState, label, label_args};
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
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.push_id(mark.id, |ui| {
        let page = (mark.page + 1).to_string();
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
            ui.painter().rect_filled(rect, 3.0, color_of(&mark.color));
            let kind_key = if mark.kind == MarkKind::Note {
                "ui-pdf-notes-kind-note"
            } else {
                "ui-pdf-notes-kind-highlight"
            };
            if ui
                .link(label_args(lang, kind_key, &[("page", &page)]))
                .on_hover_text(label(lang, "ui-pdf-notes-jump-hint"))
                .clicked()
            {
                send(out, MarkMsg::Jump(mark.id));
            }
            if mark.kind == MarkKind::Highlight {
                for (kind, key) in [
                    (DraftKind::Card, "ui-pdf-notes-card"),
                    (DraftKind::Question, "ui-pdf-notes-question"),
                ] {
                    if ui
                        .small_button(label(lang, key))
                        .on_hover_text(label(lang, "ui-pdf-notes-draft-hint"))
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
                ui.label(RichText::new(label(lang, "ui-pdf-notes-delete-ask")).strong());
                if ui
                    .small_button(label(lang, "ui-pdf-notes-delete-confirm"))
                    .on_hover_text(label(lang, "ui-pdf-notes-delete-confirm-hint"))
                    .clicked()
                {
                    send(out, MarkMsg::Delete(mark.id));
                }
                if ui
                    .small_button(label(lang, "ui-pdf-notes-keep"))
                    .on_hover_text(label(lang, "ui-pdf-notes-keep-hint"))
                    .clicked()
                {
                    send(out, MarkMsg::KeepMark);
                }
            } else if ui
                .small_button(label(lang, "ui-pdf-notes-delete"))
                .on_hover_text(label(lang, "ui-pdf-notes-delete-hint"))
                .clicked()
            {
                send(out, MarkMsg::AskDelete(mark.id));
            }
        });
        match view.marks_now.get(at).copied().flatten() {
            Some(p) if p != mark.page => {
                let moved = (p + 1).to_string();
                ui.weak(label_args(lang, "ui-pdf-notes-moved", &[("page", &moved)]));
            }
            None if !mark.covered.is_empty() => {
                ui.weak(label(lang, "ui-pdf-notes-missing"));
            }
            _ => {}
        }
        if !mark.covered.is_empty() {
            ui.label(RichText::new(excerpt(&mark.covered)).italics());
        }
        let mut note = mark.note.clone();
        let field = ui.add(
            TextEdit::multiline(&mut note)
                .hint_text(label(lang, "ui-pdf-notes-placeholder").as_ref())
                .desired_rows(2)
                .desired_width(f32::INFINITY),
        );
        let field_a11y = label_args(lang, "ui-pdf-notes-field-a11y", &[("page", &page)]);
        field.widget_info(move || {
            egui::WidgetInfo::labeled(egui::Role::TextInput, true, field_a11y.clone())
        });
        if note != mark.note {
            send(out, MarkMsg::EditNote(mark.id, note));
        }
        ui.separator();
    });
}
