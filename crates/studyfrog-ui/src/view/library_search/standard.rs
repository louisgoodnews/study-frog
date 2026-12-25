//! The Standard search fields: the title box, then the Type, Status and Priority drop-downs.

use eframe::egui;
use studyfrog_core::plan::ItemKind;
use studyfrog_core::priority::{PRIORITIES, Priority, priority_name};
use studyfrog_core::status::{STATUSES, Status, status_label};

use crate::library_search::SearchMsg;
use crate::model::ui_language::{LangState, label};
use crate::msg::Msg;
use crate::msg::MsgBrowse;
use crate::state::State;

use super::send;
use super::widgets::{choice, field};

/// Room kept for the three drop-downs after the search field.
const COMBOS_WIDTH: f32 = 3.0 * 140.0;

/// The label of an item kind in the Type drop-down.
fn kind_label(lang: &LangState, k: ItemKind) -> std::borrow::Cow<'_, str> {
    let key = match k {
        ItemKind::Note => "ui-modals-kind-note",
        ItemKind::Card => "ui-modals-kind-card",
        ItemKind::Question => "ui-modals-kind-question",
    };
    label(lang, key)
}

/// The Standard fields in one row: the title box, then the Type, Status and Priority choices.
pub(super) fn standard(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let s = &state.library.search;
    let lang = &state.lang;
    let width = (ui.available_width() - COMBOS_WIDTH).max(160.0);
    let titles = label(lang, "library-search-titles");
    if let Some(text) = field(
        ui,
        out,
        state.chrome.search_focus,
        (titles.as_ref(), titles.as_ref()),
        &state.browser.search,
        width,
    ) {
        out.push(Msg::Browse(MsgBrowse::SearchEdited(text)));
    }
    let kind_labels =
        [ItemKind::Note, ItemKind::Card, ItemKind::Question].map(|k| (k, kind_label(lang, k)));
    let kinds: Vec<(ItemKind, &str)> = kind_labels.iter().map(|(k, v)| (*k, v.as_ref())).collect();
    if let Some(k) = choice(ui, &label(lang, "folders-col-type"), s.kind, &kinds) {
        send(out, SearchMsg::Kind(k));
    }
    let statuses: Vec<(Status, &str)> = STATUSES.iter().map(|v| (*v, status_label(*v))).collect();
    if let Some(v) = choice(
        ui,
        &label(lang, "ui-items-props-status-label"),
        s.status,
        &statuses,
    ) {
        send(out, SearchMsg::Status(v));
    }
    let priorities: Vec<(Priority, &str)> =
        PRIORITIES.iter().map(|p| (*p, priority_name(*p))).collect();
    if let Some(p) = choice(
        ui,
        &label(lang, "ui-items-props-priority-label"),
        s.priority,
        &priorities,
    ) {
        send(out, SearchMsg::Priority(p));
    }
}
