//! Helper row rendering and page-count formatting for library PDF lists.

use eframe::egui::{self, TextEdit};
use studyfrog_store::pdf_index::PdfRow;

use crate::model::ui_language::{LangState, label, label_count_args};
use crate::msg::Msg;
use crate::pdf_library_types::LibraryMsg;
use crate::pdf_names::{file_name, informative_title};
use crate::pdf_types::PdfMsg;
use crate::state::State;
use crate::view::kit;

use super::send;

/// Returns the page count of a PDF as words, or says that it cannot be read.
pub(super) fn pages_word(lang: &LangState, row: &PdfRow) -> String {
    match (&row.error, row.pages) {
        (Some(_), _) => label(lang, "library-pdfs-unreadable").into_owned(),
        (None, n) => label_count_args(lang, "library-pdfs-pages", "n", n, &[]),
    }
}

/// Draws the rename field under a PDF row while that row is being renamed, with Rename and Cancel buttons.
fn rename_row(state: &State, row: &PdfRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some((_, name)) = state
        .pdf_library
        .rename
        .as_ref()
        .filter(|(p, _)| *p == row.path)
    else {
        return;
    };
    let lang = &state.lang;
    let mut text = name.clone();
    ui.horizontal(|ui| {
        let lbl = ui.label(label(lang, "library-pdfs-new-name").into_owned());
        ui.add(TextEdit::singleline(&mut text).desired_width(260.0))
            .labelled_by(lbl.id);
        if ui
            .button(label(lang, "folders-menu-rename").as_ref())
            .on_hover_text(label(lang, "folders-menu-rename-hint").into_owned())
            .clicked()
        {
            send(out, LibraryMsg::DoRename);
        }
        if ui
            .button(label(lang, "common-cancel").as_ref())
            .on_hover_text(label(lang, "folders-dialog-cancel-hint").into_owned())
            .clicked()
        {
            send(out, LibraryMsg::CancelRename);
        }
    });
    if &text != name {
        send(out, LibraryMsg::RenameEdit(text));
    }
}

/// Draws one PDF row with its name, page count and title, an open link and a rename button.
pub(super) fn row(state: &State, row: &PdfRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    ui.horizontal(|ui| {
        kit::pill(
            ui,
            label(lang, "library-pdfs-pill").as_ref(),
            crate::theme::palette_of(ui).accent,
        );
        let link_label = format!("{} ({})", file_name(&row.path), pages_word(lang, row));
        if ui.link(link_label).on_hover_text(&row.path).clicked() {
            out.push(Msg::Pdf(PdfMsg::Open(row.path.clone(), 0)));
        }
        if let Some(title) = informative_title(&row.path, &row.title) {
            ui.weak(title);
        }
        if ui
            .small_button(label(lang, "folders-menu-rename").as_ref())
            .on_hover_text(label(lang, "folders-menu-rename-hint").into_owned())
            .clicked()
        {
            send(out, LibraryMsg::StartRename(row.path.clone()));
        }
    });
    rename_row(state, row, ui, out);
}
