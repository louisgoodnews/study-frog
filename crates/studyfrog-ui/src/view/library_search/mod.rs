//! The search bar above the library table: Standard fields or a query box with its errors and suggestions.

mod standard;
mod widgets;

use eframe::egui::{self, RichText};
use studyfrog_core::query_complete::complete;

use crate::library_search::{SearchMode, SearchMsg};
use crate::library_ui::LibraryMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;

use self::standard::standard;
use self::widgets::field;

/// Queues a search message for the update loop.
fn send(out: &mut Vec<Msg>, m: SearchMsg) {
    out.push(Msg::Library(LibraryMsg::Search(m)));
}

/// The query box on the row, and under it its error or the suggestions.
fn query_field(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let width = ui.available_width();
    let hint = "status = new AND due <= 7d ORDER BY due";
    let requested = state.chrome.search_focus;
    if let Some(text) = field(
        ui,
        out,
        requested,
        ("Query text", hint),
        &state.library.search.query,
        width,
    ) {
        send(out, SearchMsg::Query(text));
    }
}

/// The query's error in red, or the buttons that insert each suggested completion.
fn query_help(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lib = &state.library;
    if let Some(e) = &lib.query_error {
        let red = palette_of(ui).danger;
        ui.label(RichText::new(format!("Column {}: {}", e.column, e.message)).color(red));
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for (n, c) in complete(&lib.search.query).iter().enumerate() {
            if ui
                .small_button(format!("Insert {}", c.text))
                .on_hover_text("Puts this into the text at the cursor.")
                .clicked()
            {
                send(out, SearchMsg::Complete(n));
            }
        }
    });
}

/// The bar: the mode switch, then the fields or the query box on the same row.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let mode = state.library.search.mode;
    ui.horizontal(|ui| {
        if ui
            .selectable_label(mode == SearchMode::Standard, "Standard")
            .clicked()
            && mode != SearchMode::Standard
        {
            send(out, SearchMsg::Mode(false));
        }
        if ui
            .selectable_label(mode == SearchMode::Query, "Query")
            .clicked()
            && mode != SearchMode::Query
        {
            send(out, SearchMsg::Mode(true));
        }
        ui.add_space(6.0);
        match mode {
            SearchMode::Standard => standard(state, ui, out),
            SearchMode::Query => query_field(state, ui, out),
        }
    });
    if mode == SearchMode::Query {
        query_help(state, ui, out);
    }
}
