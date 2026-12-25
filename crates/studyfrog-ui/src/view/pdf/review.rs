//! The review of converted handwriting (STORY-0267): a dialog over the viewer with the typed Markdown,
//! the stack it goes into, and Save or Cancel. Nothing is written until Save.

use eframe::egui::{self, Align2, ComboBox, TextEdit};
use studyfrog_store::overview::StackRow;

use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::pdf_extract_types::ExtractMsg;
use crate::pdf_types::{PdfMsg, PdfView};
use crate::pdf_ui::review_types::{Reading, ReviewMsg};

/// Pushes a review message, wrapped as a PDF message, onto the output.
fn send(out: &mut Vec<Msg>, m: ReviewMsg) {
    out.push(Msg::Pdf(PdfMsg::Review(m)));
}

/// Draws the drop-down that picks the stack the note from the PDF goes into.
fn stack_choice(
    view: &PdfView,
    stacks: &[StackRow],
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let chosen = stacks.iter().find(|s| s.folder == view.extract.folder);
    let fallback = label(lang, "ui-pdf-choose-stack");
    let chosen_label = chosen.map_or(fallback.as_ref(), |s| s.title.as_str());
    ComboBox::from_label(label(lang, "ui-pdf-stack-for-note"))
        .selected_text(chosen_label)
        .show_ui(ui, |ui| {
            for s in stacks.iter().filter(|s| !s.folder.is_empty()) {
                let picked = ui.selectable_label(s.folder == view.extract.folder, &s.title);
                if picked.clicked() {
                    out.push(Msg::Pdf(PdfMsg::Extract(ExtractMsg::Folder(
                        s.folder.clone(),
                    ))));
                }
            }
        });
}

/// The catalogue key of the line that says how the text came to be, or nothing when it needs no line.
fn reading_key(reading: Reading) -> Option<&'static str> {
    match reading {
        Reading::Busy => Some("convert-handwriting-reading"),
        Reading::Read => Some("convert-handwriting-read"),
        Reading::Kept => Some("convert-handwriting-kept"),
        Reading::Blank => Some("convert-handwriting-blank"),
        Reading::NoModel => Some("convert-handwriting-no-model"),
        Reading::NotApproved => Some("convert-handwriting-not-approved"),
        Reading::Failed => Some("convert-handwriting-failed"),
    }
}

/// The dialog, when a review is open.
pub fn show(
    view: &PdfView,
    stacks: &[StackRow],
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let Some(review) = &view.review else {
        return;
    };
    let mut text = review.text.clone();
    let page = (review.page + 1).to_string();
    let title = label_args(lang, "ui-pdf-review-title", &[("page", &page)]);
    egui::Window::new(title)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .show(ui.ctx(), |ui| {
            ui.label(label(lang, "ui-pdf-review-instructions"));
            if let Some(key) = reading_key(review.reading) {
                ui.weak(label(lang, key).into_owned());
            }
            let hint = label(lang, "ui-pdf-review-hint");
            let field = ui.add(
                TextEdit::multiline(&mut text)
                    .hint_text(hint.as_ref())
                    .desired_rows(8)
                    .desired_width(460.0),
            );
            let field_a11y = hint.into_owned();
            field.widget_info(move || {
                egui::WidgetInfo::labeled(egui::Role::TextInput, true, field_a11y.clone())
            });
            if text != review.text {
                send(out, ReviewMsg::Text(text.clone()));
            }
            stack_choice(view, stacks, lang, ui, out);
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        !review.busy,
                        egui::Button::new(label(lang, "ui-pdf-review-save")),
                    )
                    .on_hover_text(label(lang, "ui-pdf-review-save-hint"))
                    .clicked()
                {
                    send(out, ReviewMsg::Save);
                }
                if ui
                    .add_enabled(
                        !review.busy,
                        egui::Button::new(label(lang, "ui-pdf-cancel")),
                    )
                    .on_hover_text(label(lang, "ui-pdf-review-cancel-hint"))
                    .clicked()
                {
                    send(out, ReviewMsg::Cancel);
                }
            });
        });
}
