//! The table of items under the search bar: sortable columns, a count and rows that are only built when they scroll into view.

mod cells;
mod columns;
mod rows;

use eframe::egui::{self, Align, Layout};
use egui_extras::{Column as Col, TableBuilder};

use crate::library_ui::{COLUMNS, Column, LibraryMsg};
use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;

use self::cells::{paint_fill, row_box, row_fill, select_all_box};
use self::columns::{heading, width};
use self::rows::cell_content;

/// The height of a table row and of the header, in points.
const ROW_HEIGHT: f32 = 24.0;

/// Queues a library message for the update loop.
fn send(out: &mut Vec<Msg>, m: LibraryMsg) {
    out.push(Msg::Library(m));
}

/// Resolves `key` from `state.lang`, falling back to the embedded English catalogue when a test draws the table without `model::frame`.
fn text_or_en(state: &State, key: &str) -> String {
    if state.lang.catalogue.is_some() {
        return label(&state.lang, key).into_owned();
    }
    thread_local! {
        static EN: Option<studyfrog_i18n::Catalogue> = studyfrog_i18n::load_embedded("en").ok();
    }
    EN.with(|en| match en {
        Some(cat) => studyfrog_i18n::t(cat, key).into_owned(),
        None => key.to_owned(),
    })
}

/// The "N of M items" line.
pub fn count_line(state: &State) -> String {
    let lib = &state.library;
    let shown = lib.shown.len().to_string();
    let total = lib.scope_total.to_string();
    label_args(
        &state.lang,
        "library-table-count-line",
        &[("shown", &shown), ("total", &total)],
    )
}

/// The column menu: which columns are shown.
pub fn column_menu(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    ui.menu_button(label(lang, "library-table-columns").as_ref(), |ui| {
        for (c, _, col_key) in COLUMNS {
            let mut on = state.library.columns.contains(&c);
            let r = ui.add_enabled(
                c != Column::Title,
                egui::Checkbox::new(&mut on, label(lang, col_key).as_ref()),
            );
            if r.changed() {
                send(out, LibraryMsg::ToggleColumn(c));
            }
        }
    })
    .response
    .on_hover_text(label(lang, "library-table-columns-hint").into_owned());
}

/// The table.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lib = &state.library;
    if lib.shown.is_empty() {
        let text = if lib.scope_total == 0 {
            text_or_en(state, "library-table-empty")
        } else {
            text_or_en(state, "library-table-no-match")
        };
        ui.centered_and_justified(|ui| ui.label(text));
        return;
    }
    let weak = palette_of(ui).text_weak;
    let (ui_palette, dark) = (palette_of(ui), ui.visuals().dark_mode);
    let mut table = TableBuilder::new(ui)
        .striped(true)
        .resizable(true)
        .cell_layout(Layout::left_to_right(Align::Center))
        .max_scroll_height(f32::INFINITY);
    table = table.column(Col::exact(28.0));
    for c in &lib.columns {
        table = table.column(Col::initial(width(*c)).at_least(60.0).clip(true));
    }
    table
        .header(ROW_HEIGHT, |mut header| {
            header.col(|ui| select_all_box(state, ui, out));
            for c in &lib.columns {
                header.col(|ui| heading(state, ui, *c, out));
            }
        })
        .body(|body| {
            body.rows(ROW_HEIGHT, lib.shown.len(), |mut row| {
                let item = &lib.items[lib.shown[row.index()]];
                let fill = row_fill(item, &ui_palette, dark);
                row.col(|ui| {
                    paint_fill(ui, fill);
                    row_box(state, item, ui, out);
                });
                for c in &lib.columns {
                    row.col(|ui| cell_content(state, item, *c, (fill, weak), ui, out));
                }
            });
        });
}
