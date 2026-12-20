//! The PDF screen: a toolbar, a side panel (outline or page thumbnails) and the page.

pub(super) mod ink;
mod link;
mod more_menu;
mod review;
mod search_bar;
mod toolbar_nav;
mod write_touch;
use self::link::link_question;
use self::more_menu::more;
use self::search_bar::search;
use self::toolbar_nav::navigation;
use eframe::egui::{self, RichText};

use crate::msg::Msg;
use crate::pdf_types::{PdfMsg, PdfView, Side};
use crate::state::State;
use crate::view::{
    gradient_panel, home_hero, pdf_arrange, pdf_notes, pdf_page, pdf_side, pdf_touch,
};

/// The height of the headline panel, in points.
const HEADER_HEIGHT: f32 = 64.0;

/// Queues a PDF message for the update loop.
fn msg(out: &mut Vec<Msg>, m: PdfMsg) {
    out.push(Msg::Pdf(m));
}

/// The document's title and page counter on the gradient panel (EPIC-073, STORY-0235).
fn headline(view: &PdfView, ui: &mut egui::Ui) {
    gradient_panel::panel(ui, HEADER_HEIGHT, |ui, s| {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(crate::pdf_names::label(&view.path, &view.title))
                    .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                    .strong()
                    .color(s.gradient_text),
            );
            if let Some(info) = &view.info {
                ui.label(
                    RichText::new(format!("Page {} of {}", view.page + 1, info.page_count))
                        .color(s.gradient_text),
                );
            }
        });
    });
}

/// The header shows three buttons: Previous, Next and More. Back to library, zoom, search hits, copy,
/// arrange and the side panels are in More. The row sits in a redesign card.
fn toolbar(view: &PdfView, ui: &mut egui::Ui, out: &mut Vec<Msg>, requested: bool) {
    home_hero::card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            navigation(view, ui, out);
            ui.separator();
            search(view, ui, out, requested);
            ui.separator();
            more(view, ui, out);
        });
    });
}

/// Draw the viewer for the open PDF.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    studyfrog_debugging::checkpoint("ui", "pdf viewer shown");
    let _timer = studyfrog_debugging::timed("ui", "pdf draw");
    if pdf_touch::observe(ui.ctx(), state.app.touch_seen) {
        out.push(Msg::Vault(crate::msg::MsgVault::TouchSeen));
    }
    write_touch::observe(ui.ctx());
    let stacks = state
        .vault
        .as_ref()
        .map_or(&[][..], |v| v.overview.stacks.as_slice());
    let Some(view) = &state.pdf else {
        ui.weak("No PDF is open. Choose one from the search or the library.");
        return;
    };
    if let Some(error) = &view.error {
        ui.colored_label(
            ui.visuals().error_fg_color,
            format!("This PDF cannot be shown: {error}"),
        );
    }
    review::show(view, stacks, &state.lang, ui, out);
    headline(view, ui);
    ui.add_space(8.0);
    pdf_touch::scope(ui, |ui| {
        toolbar(view, ui, out, state.chrome.search_focus);
        home_hero::card(ui, |ui| {
            pdf_notes::bar(view, ui, out);
            ink::bar(view, ui, out);
        });
        link_question(view, ui, out);
    });
    ui.separator();
    if view.info.is_none() {
        if view.error.is_none() {
            ui.weak("Opening the file ...");
        }
        return;
    }
    if !view.scanned.is_empty() {
        let n = view.scanned.len();
        ui.weak(format!(
            "{n} {} of this PDF only {} pictures, without text. {} cannot be searched, selected or turned into notes (reading text from pictures is not part of StudyFrog yet).",
            if n == 1 { "page" } else { "pages" },
            if n == 1 { "holds" } else { "hold" },
            if n == 1 { "It" } else { "They" },
        ));
    }
    let rtl = crate::view::mirror::on(state);
    if view.side != Side::Closed {
        crate::view::mirror::start_panel("pdf-side", rtl)
            .default_size(170.0)
            .show(ui, |ui| {
                let mut mirrored = crate::view::mirror::child(ui, rtl);
                let ui = mirrored.as_mut().unwrap_or(ui);
                pdf_side::draw(view, stacks, ui, out)
            });
    }
    egui::CentralPanel::default().show(ui, |ui| match &view.arrange {
        Some(a) => pdf_arrange::draw(view, a, ui, out),
        None => pdf_page::draw(view, ui, out),
    });
}
