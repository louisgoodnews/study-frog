//! The card or question draft of the extract panel: start one from the selection, then edit its
//! front and back, and make it or cancel.
use eframe::egui::{self, TextEdit};

use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::pdf_draft_types::{DraftKind, DraftMsg};
use crate::pdf_types::{PdfMsg, PdfView};

/// The draft section: the two start buttons when there is no draft, else its fields and buttons.
pub(super) fn draft(view: &PdfView, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(d) = &view.draft else {
        ui.separator();
        ui.strong(label(lang, "ui-pdf-draft-heading"));
        ui.horizontal(|ui| {
            for (kind, key) in [
                (DraftKind::Card, "ui-pdf-draft-card"),
                (DraftKind::Question, "ui-pdf-draft-question"),
            ] {
                if ui
                    .add_enabled(
                        !view.selection.is_empty(),
                        egui::Button::new(label(lang, key)),
                    )
                    .on_hover_text(label(lang, "ui-pdf-draft-start-hint"))
                    .clicked()
                {
                    out.push(Msg::Pdf(PdfMsg::Draft(DraftMsg::Start(kind, None))));
                }
            }
        });
        return;
    };
    ui.separator();
    let (front_key, back_key, title_key) = if d.kind == DraftKind::Card {
        (
            "ui-pdf-draft-front",
            "ui-pdf-draft-back",
            "ui-pdf-draft-new-card",
        )
    } else {
        (
            "ui-pdf-draft-prompt",
            "ui-pdf-draft-reference",
            "ui-pdf-draft-new-question",
        )
    };
    let page = (d.page + 1).to_string();
    ui.strong(label_args(lang, title_key, &[("page", &page)]));
    for (field_key, text, is_front) in [(front_key, &d.front, true), (back_key, &d.back, false)] {
        let mut t = text.clone();
        let name = ui.label(label(lang, field_key));
        ui.add(
            TextEdit::multiline(&mut t)
                .desired_rows(3)
                .desired_width(f32::INFINITY),
        )
        .labelled_by(name.id);
        if &t != text {
            let m = if is_front {
                DraftMsg::Front(t)
            } else {
                DraftMsg::Back(t)
            };
            out.push(Msg::Pdf(PdfMsg::Draft(m)));
        }
    }
    ui.horizontal(|ui| {
        if ui
            .add_enabled(!d.busy, egui::Button::new(label(lang, "ui-pdf-draft-make")))
            .on_hover_text(label(lang, "ui-pdf-draft-make-hint"))
            .clicked()
        {
            out.push(Msg::Pdf(PdfMsg::Draft(DraftMsg::Create)));
        }
        if ui
            .button(label(lang, "ui-pdf-cancel"))
            .on_hover_text(label(lang, "ui-pdf-close-no-change-hint"))
            .clicked()
        {
            out.push(Msg::Pdf(PdfMsg::Draft(DraftMsg::Cancel)));
        }
    });
}
