//! The form of the extract panel: the stack the note goes into, the page range, the selection
//! switch and the title, and the button that makes the note.
use eframe::egui::{self, ComboBox, DragValue, TextEdit};
use studyfrog_store::overview::StackRow;

use super::send;
use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::pdf_extract_types::ExtractMsg;
use crate::pdf_types::PdfView;

/// The stack picker: lists the stacks that can take the note and sends the one clicked.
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
                    send(out, ExtractMsg::Folder(s.folder.clone()));
                }
            }
        });
}

/// The fields of the note form, and the Make note button, which is off while a note is being made.
pub(super) fn form(
    view: &PdfView,
    stacks: &[StackRow],
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let pages = view.info.as_ref().map_or(1, |i| i.page_count);
    stack_choice(view, stacks, lang, ui, out);
    let mut last = view.extract.last.unwrap_or(view.page).max(view.page) + 1;
    ui.horizontal(|ui| {
        let page = (view.page + 1).to_string();
        ui.label(label_args(
            lang,
            "ui-pdf-extract-from-page",
            &[("page", &page)],
        ));
        ui.add(DragValue::new(&mut last).range(view.page + 1..=pages));
    });
    if last != view.extract.last.unwrap_or(view.page).max(view.page) + 1 {
        send(out, ExtractMsg::Last(last - 1));
    }
    let mut use_selection = view.extract.use_selection;
    let count = view.selection.len().to_string();
    let words = label_args(lang, "ui-pdf-extract-use-selection", &[("count", &count)]);
    ui.add_enabled(
        !view.selection.is_empty(),
        egui::Checkbox::new(&mut use_selection, words),
    );
    if use_selection != view.extract.use_selection {
        send(out, ExtractMsg::UseSelection(use_selection));
    }
    let mut title = view.extract.title.clone();
    let name = ui.label(label(lang, "ui-pdf-extract-title"));
    ui.add(TextEdit::singleline(&mut title).desired_width(f32::INFINITY))
        .labelled_by(name.id);
    if title != view.extract.title {
        send(out, ExtractMsg::Title(title));
    }
    if ui
        .add_enabled(
            !view.extract.busy,
            egui::Button::new(label(lang, "ui-pdf-extract-make")),
        )
        .on_hover_text(label(lang, "ui-pdf-extract-make-hint"))
        .clicked()
    {
        send(out, ExtractMsg::Make);
    }
}
