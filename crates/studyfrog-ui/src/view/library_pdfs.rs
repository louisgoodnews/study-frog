//! PDFs in the library and on the home page: a list per stack with page counts, adding, renaming.

#[path = "library_pdfs_row.rs"]
mod library_pdfs_row;

use eframe::egui::{self, RichText};
use studyfrog_store::pdf_index::PdfRow;

use crate::model::ui_language::label;
use crate::msg::Msg;
use crate::pdf_library_types::LibraryMsg;
use crate::pdf_names::{file_name, informative_title};
use crate::pdf_types::PdfMsg;
use crate::state::State;
use crate::view::kit;

use self::library_pdfs_row::{pages_word, row};

/// Pushes a PDF library message onto the output.
fn send(out: &mut Vec<Msg>, m: LibraryMsg) {
    out.push(Msg::Pdf(PdfMsg::Library(m)));
}

/// The PDFs that sit directly in the stack's folder, with the button that adds one.
pub fn stack_section(state: &State, folder: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    ui.separator();
    ui.horizontal(|ui| {
        ui.strong(label(lang, "library-pdfs-heading").into_owned());
        if ui
            .button(label(lang, "library-pdfs-add").as_ref())
            .on_hover_text(label(lang, "library-pdfs-add-hint").into_owned())
            .clicked()
        {
            send(out, LibraryMsg::AddTo(folder.to_owned()));
        }
    });
    let prefix = format!("{folder}/");
    let here = state.pdf_library.rows.iter().filter(|r| {
        r.path
            .strip_prefix(&prefix)
            .is_some_and(|rest| !rest.contains('/'))
    });
    let mut any = false;
    for r in here {
        any = true;
        row(state, r, ui, out);
    }
    if !any {
        ui.weak(label(lang, "library-pdfs-empty").into_owned());
    }
}

/// The PDFs that changed most recently, for the home page.
pub fn recent_card(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let mut rows: Vec<&PdfRow> = state
        .pdf_library
        .rows
        .iter()
        .filter(|r| r.error.is_none())
        .collect();
    if rows.is_empty() {
        return;
    }
    let lang = &state.lang;
    rows.sort_by_key(|r| std::cmp::Reverse(r.mtime_ns));
    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(label(lang, "library-pdfs-heading").into_owned()).strong());
        for r in rows.into_iter().take(5) {
            ui.horizontal_wrapped(|ui| {
                let link_label = format!("{} ({})", file_name(&r.path), pages_word(lang, r));
                if ui.link(link_label).on_hover_text(&r.path).clicked() {
                    out.push(Msg::Pdf(PdfMsg::Open(r.path.clone(), 0)));
                }
                if let Some(title) = informative_title(&r.path, &r.title) {
                    ui.weak(title);
                }
            });
        }
    });
}
