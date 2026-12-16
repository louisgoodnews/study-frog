//! The card or question draft of the extract panel: start one from the selection, then edit its
//! front and back, and make it or cancel.
use eframe::egui::{self, TextEdit};

use crate::msg::Msg;
use crate::pdf_draft_types::{DraftKind, DraftMsg};
use crate::pdf_types::{PdfMsg, PdfView};

/// The draft section: the two start buttons when there is no draft, else its fields and buttons.
pub(super) fn draft(view: &PdfView, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(d) = &view.draft else {
        ui.separator();
        ui.strong("Card or question");
        ui.horizontal(|ui| {
            for (kind, label) in [
                (DraftKind::Card, "Card from selection"),
                (DraftKind::Question, "Question from selection"),
            ] {
                if ui
                    .add_enabled(!view.selection.is_empty(), egui::Button::new(label))
                    .on_hover_text("Makes a card of this kind from the selection.")
                    .clicked()
                {
                    out.push(Msg::Pdf(PdfMsg::Draft(DraftMsg::Start(kind, None))));
                }
            }
        });
        return;
    };
    ui.separator();
    let (front, back) = if d.kind == DraftKind::Card {
        ("Front", "Back")
    } else {
        ("Prompt", "Reference answer")
    };
    ui.strong(format!(
        "New {} from page {}",
        if d.kind == DraftKind::Card {
            "card"
        } else {
            "question"
        },
        d.page + 1
    ));
    for (label, text, is_front) in [(front, &d.front, true), (back, &d.back, false)] {
        let mut t = text.clone();
        let name = ui.label(label);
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
            .add_enabled(!d.busy, egui::Button::new("Make it"))
            .on_hover_text("Makes it.")
            .clicked()
        {
            out.push(Msg::Pdf(PdfMsg::Draft(DraftMsg::Create)));
        }
        if ui
            .button("Cancel")
            .on_hover_text("Closes this without making the change.")
            .clicked()
        {
            out.push(Msg::Pdf(PdfMsg::Draft(DraftMsg::Cancel)));
        }
    });
}
