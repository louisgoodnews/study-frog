//! The form of the extract panel: the stack the note goes into, the page range, the selection
//! switch and the title, and the button that makes the note.
use eframe::egui::{self, ComboBox, DragValue, TextEdit};
use studyfrog_store::overview::StackRow;

use super::send;
use crate::msg::Msg;
use crate::pdf_extract_types::ExtractMsg;
use crate::pdf_types::PdfView;

/// The stack picker: lists the stacks that can take the note and sends the one clicked.
fn stack_choice(view: &PdfView, stacks: &[StackRow], ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let chosen = stacks.iter().find(|s| s.folder == view.extract.folder);
    let label = chosen.map_or("Choose a stack", |s| s.title.as_str());
    ComboBox::from_label("Stack for the note")
        .selected_text(label)
        .show_ui(ui, |ui| {
            for s in stacks.iter().filter(|s| !s.folder.is_empty()) {
                let picked = ui.selectable_label(s.folder == view.extract.folder, &s.title);
                if picked.clicked() {
                    send(out, ExtractMsg::Folder(s.folder.clone()));
                }
            }
        });
}

/// The fields of the note form, and the Make note button, which is off while a note is being made.
pub(super) fn form(view: &PdfView, stacks: &[StackRow], ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let pages = view.info.as_ref().map_or(1, |i| i.page_count);
    stack_choice(view, stacks, ui, out);
    let mut last = view.extract.last.unwrap_or(view.page).max(view.page) + 1;
    ui.horizontal(|ui| {
        ui.label(format!("From page {} to page", view.page + 1));
        ui.add(DragValue::new(&mut last).range(view.page + 1..=pages));
    });
    if last != view.extract.last.unwrap_or(view.page).max(view.page) + 1 {
        send(out, ExtractMsg::Last(last - 1));
    }
    let mut use_selection = view.extract.use_selection;
    let words = format!("Use the {} selected words instead", view.selection.len());
    ui.add_enabled(
        !view.selection.is_empty(),
        egui::Checkbox::new(&mut use_selection, words),
    );
    if use_selection != view.extract.use_selection {
        send(out, ExtractMsg::UseSelection(use_selection));
    }
    let mut title = view.extract.title.clone();
    let name = ui.label("Title (optional)");
    ui.add(TextEdit::singleline(&mut title).desired_width(f32::INFINITY))
        .labelled_by(name.id);
    if title != view.extract.title {
        send(out, ExtractMsg::Title(title));
    }
    if ui
        .add_enabled(!view.extract.busy, egui::Button::new("Make note"))
        .on_hover_text("Makes a note from this text.")
        .clicked()
    {
        send(out, ExtractMsg::Make);
    }
}
