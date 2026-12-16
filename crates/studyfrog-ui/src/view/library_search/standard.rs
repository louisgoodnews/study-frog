//! The Standard search fields: the title box, then the Type, Status and Priority drop-downs.

use eframe::egui;
use studyfrog_core::plan::ItemKind;
use studyfrog_core::priority::{PRIORITIES, Priority, priority_name};
use studyfrog_core::status::{STATUSES, Status, status_label};

use crate::library_search::SearchMsg;
use crate::msg::Msg;
use crate::msg::MsgBrowse;
use crate::state::State;

use super::send;
use super::widgets::{choice, field};

/// Room kept for the three drop-downs after the search field.
const COMBOS_WIDTH: f32 = 3.0 * 140.0;

/// The label of an item kind in the Type drop-down.
fn kind_label(k: ItemKind) -> &'static str {
    match k {
        ItemKind::Note => "Note",
        ItemKind::Card => "Card",
        ItemKind::Question => "Question",
    }
}

/// The Standard fields in one row: the title box, then the Type, Status and Priority choices.
pub(super) fn standard(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let s = &state.library.search;
    let width = (ui.available_width() - COMBOS_WIDTH).max(160.0);
    if let Some(text) = field(
        ui,
        out,
        state.chrome.search_focus,
        ("Search titles", "Search titles"),
        &state.browser.search,
        width,
    ) {
        out.push(Msg::Browse(MsgBrowse::SearchEdited(text)));
    }
    let kinds = [ItemKind::Note, ItemKind::Card, ItemKind::Question].map(|k| (k, kind_label(k)));
    if let Some(k) = choice(ui, "Type", s.kind, &kinds) {
        send(out, SearchMsg::Kind(k));
    }
    let statuses: Vec<(Status, &str)> = STATUSES.iter().map(|v| (*v, status_label(*v))).collect();
    if let Some(v) = choice(ui, "Status", s.status, &statuses) {
        send(out, SearchMsg::Status(v));
    }
    let priorities: Vec<(Priority, &str)> =
        PRIORITIES.iter().map(|p| (*p, priority_name(*p))).collect();
    if let Some(p) = choice(ui, "Priority", s.priority, &priorities) {
        send(out, SearchMsg::Priority(p));
    }
}
