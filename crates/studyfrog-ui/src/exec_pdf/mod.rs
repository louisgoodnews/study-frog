//! Performing the PDF viewer's effects. The file is read once and kept for the page requests that follow.
use crate::exec::Worker;
use crate::msg::Msg;
use crate::pdf_arrange_types::ArrangeMsg;
use crate::pdf_extract_types::ExtractMsg;
use crate::pdf_types::{PdfEffect, PdfMsg};
use studyfrog_service::pdf_ops::{save_pdf_copy, split_pdf};
use studyfrog_service::pdf_pictures::{save_page_pictures, save_page_region};
use studyfrog_store::pdf_search::scanned_pages;

mod find;
mod marks;
mod merge;
mod notes;
mod read;
mod recognise;

pub use find::{find, search};
pub use read::{open, render, text};

use marks::{load_marks_msg, save_marks_msg};
use merge::pick_merge;
use notes::{make_note, sourced};

/// Perform one of the viewer's effects.
pub fn run(w: &mut Worker, effect: PdfEffect, now_ns: i64) -> Msg {
    match effect {
        PdfEffect::Open(path) => open(w, &path),
        PdfEffect::Render { path, key } => render(w, &path, key),
        PdfEffect::Text { path, page } => text(w, &path, page),
        PdfEffect::Find { path, query } => find(w, &path, &query),
        PdfEffect::Search(query) => search(w, query),
        PdfEffect::MakeNote {
            path,
            first,
            last,
            selection,
            folder,
            title,
            pictures,
        } => make_note(
            w,
            now_ns,
            &path,
            (first, last),
            (selection.as_deref(), &folder, &title, &pictures),
        ),
        PdfEffect::SavePictures { path, page } => {
            Msg::Pdf(PdfMsg::Extract(ExtractMsg::PicturesSaved(
                w.session
                    .as_ref()
                    .ok_or_else(|| crate::view::help::tr("ui-exec-no-vault"))
                    .and_then(|s| save_page_pictures(s, &path, page).map_err(|e| e.to_string())),
            )))
        }
        PdfEffect::SaveRegion { path, page, rect } => {
            Msg::Pdf(PdfMsg::Extract(ExtractMsg::SnapshotSaved(
                w.session
                    .as_ref()
                    .ok_or_else(|| crate::view::help::tr("ui-exec-no-vault"))
                    .and_then(|s| {
                        save_page_region(s, &path, page, rect).map_err(|e| e.to_string())
                    }),
            )))
        }
        PdfEffect::Library(job) => crate::exec_pdf_library::run(w, job, now_ns),
        PdfEffect::MakeItem(job) => crate::exec_pdf_items::make(w, &job, now_ns),
        PdfEffect::LoadScanned(path) => {
            let result = match &w.session {
                Some(s) => scanned_pages(&s.conn, &path).map_err(|e| e.to_string()),
                None => Ok(Vec::new()),
            };
            Msg::Pdf(PdfMsg::Scanned(path, result))
        }
        PdfEffect::LoadSourced(path) => sourced(w, &path),
        PdfEffect::Recognise { page, strokes } => recognise::recognise(w, page, &strokes),
        PdfEffect::RecogniseSelection { strokes, ids } => {
            recognise::recognise_selection(w, &strokes, &ids)
        }
        PdfEffect::PickMerge => pick_merge(w),
        PdfEffect::SaveCopy(req) => Msg::Pdf(PdfMsg::Arrange(ArrangeMsg::Saved(
            w.session
                .as_ref()
                .ok_or_else(|| crate::view::help::tr("ui-exec-no-vault"))
                .and_then(|s| save_pdf_copy(s, &req).map_err(|e| e.to_string())),
        ))),
        PdfEffect::Split { path, ranges } => Msg::Pdf(PdfMsg::Arrange(ArrangeMsg::Splitted(
            w.session
                .as_ref()
                .ok_or_else(|| crate::view::help::tr("ui-exec-no-vault"))
                .and_then(|s| split_pdf(s, &path, &ranges).map_err(|e| e.to_string())),
        ))),
        PdfEffect::LoadMarks(path) => load_marks_msg(w, &path),
        PdfEffect::LoadInk(path) => crate::exec::pdf_ink::load(w, &path),
        PdfEffect::SaveInk { .. } | PdfEffect::SaveInkNote(_) => {
            crate::exec::pdf_ink::write(w, effect, now_ns)
        }
        PdfEffect::SaveMarks { path, marks } => save_marks_msg(w, &path, &marks),
        PdfEffect::Export(job) => crate::exec_pdf_export::run(w, job),
    }
}
