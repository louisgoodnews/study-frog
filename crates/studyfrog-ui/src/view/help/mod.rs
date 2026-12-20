//! The help screen: search and the page tree on the left, the page on the right.
//!
//! The top bar is in `bar`, the search hits in `hits`, and the page body in `page`.

use eframe::egui::{self, ScrollArea, TextEdit};

use crate::help_types::HelpMsg;
use crate::help_ui::current;
use crate::msg::Msg;
use crate::state::{Screen, State};
use crate::view::{help_tree, kit, screen_title};

mod bar;
mod hits;
mod page;

use self::hits::hits;
use self::page::page;

/// The width of the page tree on the left, in points.
const TREE_WIDTH: f32 = 230.0;

/// Queues one help message for the app.
fn send(out: &mut Vec<Msg>, m: HelpMsg) {
    out.push(Msg::Help(m));
}

/// The name of a screen for "Back to ...": the sidebar's, with an article for the two without one.
pub fn screen_name(screen: Screen) -> &'static str {
    match screen {
        Screen::Welcome => "the vault chooser",
        Screen::Editor => "the item",
        Screen::Pdf => "the PDF",
        other => crate::history::screen_title(other),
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
                help_tree::inset(ui, |ui| kit::reading(ui, |ui| page(state, help, ui, out)));
            });
    });
}

/// The left side: the search field, then the page tree, or the hits while a search is typed.
fn side(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let help = &state.help;
    screen_title::headline(ui, "Help");
    ui.add_space(6.0);
    let mut text = help.search.clone();
    let field = ui.add(
        TextEdit::singleline(&mut text)
            .hint_text("Search help")
            .desired_width(f32::INFINITY),
    );
    field.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Search help"));
    if text != help.search {
        send(out, HelpMsg::Search(text));
    }
    ui.add_space(6.0);
    if help.search.trim().is_empty() {
        help_tree::tree(state, ui, out);
    } else {
        hits(&help.hits, &help.search, ui, out);
    }
}
