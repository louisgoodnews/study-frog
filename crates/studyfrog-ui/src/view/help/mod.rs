//! The help screen: search and the page tree on the left, the page on the right.
//!
//! The top bar is in `bar`, the search hits in `hits`, and the page body in `page`.

use eframe::egui::{self, ScrollArea, TextEdit};

use crate::help_types::HelpMsg;
use crate::help_ui::current;
use crate::msg::Msg;
use crate::state::{Screen, State};
use crate::view::{help_tree, screen_title};

mod bar;
mod hits;
mod page;

use self::hits::hits;
use self::page::page;

pub(crate) use self::page::{tr, tr_args, tr_lang, tr_lang_args, tr_lang_count};

/// Looks up a pluralized key using the active frame catalogue, falling back to English.
pub(crate) fn tr_count_args(
    key: &str,
    count_name: &str,
    count: usize,
    pairs: &[(&str, &str)],
) -> String {
    crate::view::image::with_catalogue(|c| {
        studyfrog_i18n::t_count_args(c, key, count_name, count, pairs)
    })
    .or_else(|| {
        crate::model::ui_language::with_english(|c| {
            studyfrog_i18n::t_count_args(c, key, count_name, count, pairs)
        })
    })
    .unwrap_or_else(|| key.to_owned())
}

/// The width of the page tree on the left, in points.
const TREE_WIDTH: f32 = 230.0;

/// Queues one help message for the app.
fn send(out: &mut Vec<Msg>, m: HelpMsg) {
    out.push(Msg::Help(m));
}

/// The name of a screen for "Back to ...": the sidebar's, with an article for the two without one.
pub fn screen_name(screen: Screen) -> String {
    match screen {
        Screen::Welcome => tr("ui-misc-help-screen-welcome"),
        Screen::Editor => tr("ui-misc-help-screen-editor"),
        Screen::Pdf => tr("ui-misc-help-screen-pdf"),
        other => tr(crate::history::screen_title_key(other)),
    }
}

/// The page last logged as shown, so the debug line is written when the page changes only.
static LAST_PAGE: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// Writes the debug line for a page only when the page differs from the last one logged.
fn log_page_change(page: &str) {
    let mut last = LAST_PAGE.lock().unwrap_or_else(|e| e.into_inner());
    if *last != page {
        studyfrog_logging::debug!(page = %page.to_owned(), "help page shown");
        *last = page.to_owned();
    }
}

/// The screen.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let _timer = studyfrog_debugging::timed("ui", "help draw");
    let help = &state.help;
    log_page_change(&format!("{:?}", current(help)));
    let rtl = crate::view::mirror::on(state);
    crate::view::mirror::start_panel("help-tree", rtl)
        .resizable(false)
        .exact_size(TREE_WIDTH)
        .show(ui, |ui| {
            let mut mirrored = crate::view::mirror::child(ui, rtl);
            let ui = mirrored.as_mut().unwrap_or(ui);
            ScrollArea::vertical()
                .id_salt("help-tree")
                .show(ui, |ui| help_tree::inset(ui, |ui| side(state, ui, out)));
        });
    egui::CentralPanel::default().show(ui, |ui| {
        let mut mirrored = crate::view::mirror::child(ui, rtl);
        let ui = mirrored.as_mut().unwrap_or(ui);
        ScrollArea::vertical()
            .id_salt("help-page")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                help_tree::inset(ui, |ui| page(state, help, ui, out));
            });
    });
}

/// The left side: the search field, then the page tree, or the hits while a search is typed.
fn side(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let help = &state.help;
    let search_hint = tr_lang(&state.lang, "ui-misc-help-search-hint");
    screen_title::headline(ui, &tr_lang(&state.lang, "ui-misc-help-title"));
    ui.add_space(6.0);
    let mut text = help.search.clone();
    let field = ui.add(
        TextEdit::singleline(&mut text)
            .hint_text(search_hint.as_ref().to_owned())
            .desired_width(f32::INFINITY),
    );
    field.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::TextInput, true, search_hint.as_ref())
    });
    if text != help.search {
        send(out, HelpMsg::Search(text));
    }
    ui.add_space(6.0);
    if help.search.trim().is_empty() {
        help_tree::tree(state, ui, out);
    } else {
        hits(&state.lang, &help.hits, &help.search, ui, out);
    }
}
