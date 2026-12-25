//! "Assign keys…" in the library (STORY-0096): items made before keys existed get theirs only after
//! the user confirms, because it rewrites their files; Undo puts them back.

use eframe::egui;

use crate::item_look::keyless_count;
use crate::library_bulk::BulkMsg;
use crate::library_ui::LibraryMsg;
use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::state::State;
use crate::view::kit;

/// Pushes a bulk library message onto the output.
fn send(out: &mut Vec<Msg>, m: BulkMsg) {
    out.push(Msg::Library(LibraryMsg::Bulk(m)));
}

/// The button, shown while some stacks or items have no key.
pub fn button(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let n = keyless_count(state);
    if n == 0 || state.library.confirm_keys {
        return;
    }
    let count = n.to_string();
    let hint = label_args(
        &state.lang,
        "library-keys-missing-hint",
        &[("count", &count)],
    );
    if ui
        .button(label(&state.lang, "library-keys-assign-ellipsis").as_ref())
        .on_hover_text(hint)
        .clicked()
    {
        send(out, BulkMsg::AskAssignKeys(true));
    }
}

/// The question before assigning: how many files change and that it can be undone.
pub fn confirm_bar(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if !state.library.confirm_keys {
        return;
    }
    let lang = &state.lang;
    let count = keyless_count(state).to_string();
    ui.horizontal_wrapped(|ui| {
        ui.label(label_args(
            lang,
            "library-keys-confirm-ask",
            &[("count", &count)],
        ));
        if kit::primary_button(ui, label(lang, "library-keys-assign").as_ref())
            .on_hover_text(label(lang, "library-keys-assign-hint").into_owned())
            .clicked()
        {
            send(out, BulkMsg::AssignKeys);
        }
        if ui
            .button(label(lang, "common-cancel").as_ref())
            .on_hover_text(label(lang, "folders-dialog-cancel-hint").into_owned())
            .clicked()
        {
            send(out, BulkMsg::AskAssignKeys(false));
        }
    });
}
