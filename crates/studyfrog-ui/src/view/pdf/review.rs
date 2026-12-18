//! The review of converted handwriting (STORY-0267): a dialog over the viewer with the typed Markdown,
//! the stack it goes into, and Save or Cancel. Nothing is written until Save.

use eframe::egui::{self, Align2, ComboBox, TextEdit};
use studyfrog_store::overview::StackRow;

use crate::msg::Msg;
use crate::pdf_extract_types::ExtractMsg;
use crate::pdf_types::{PdfMsg, PdfView};
use crate::pdf_ui::review_types::ReviewMsg;

/// Pushes a review message, wrapped as a PDF message, onto the output.
fn send(out: &mut Vec<Msg>, m: ReviewMsg) {
    out.push(Msg::Pdf(PdfMsg::Review(m)));
}

/// Draws the drop-down that picks the stack the note from the PDF goes into.
fn stack_choice(view: &PdfView, stacks: &[StackRow], ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let chosen = stacks.iter().find(|s| s.folder == view.extract.folder);
    let label = chosen.map_or("Choose a stack", |s| s.title.as_str());
    ComboBox::from_label("Stack for the note")
        .selected_text(label)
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

/// The dialog, when a review is open.
pub fn show(view: &PdfView, stacks: &[StackRow], ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(review) = &view.review else {
        return;
    };
    let mut text = review.text.clone();
    let title = format!("Convert handwriting, page {}", review.page + 1);
    egui::Window::new(title)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .show(ui.ctx(), |ui| {
            ui.label("Type the text of the handwriting as Markdown. Nothing is saved until you press Save.");
            let field = ui.add(
                TextEdit::multiline(&mut text)
                    .hint_text("Text of the handwriting")
                    .desired_rows(8)
                    .desired_width(460.0),
            );
            field.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Text of the handwriting")
            });
            if text != review.text {
                send(out, ReviewMsg::Text(text.clone()));
            }
            stack_choice(view, stacks, ui, out);
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!review.busy, egui::Button::new("Save"))
                    .on_hover_text("Writes the note in the chosen stack, linked to this page.")
                    .clicked()
                {
                    send(out, ReviewMsg::Save);
                }
                if ui
                    .add_enabled(!review.busy, egui::Button::new("Cancel"))
                    .on_hover_text("Closes this review. Nothing is written and the handwriting stays.")
                    .clicked()
                {
                    send(out, ReviewMsg::Cancel);
                }
            });
        });
}
