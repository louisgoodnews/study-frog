//! The stack list on the left of the library: one button per stack, the inbox, the all-items and overview switches.

use eframe::egui;

use crate::library_ui::LibraryMsg;
use crate::modal::ModalMsg;
use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::msg::MsgBrowse;
use crate::state::{Selection, State};
use crate::view::kit;

use super::depth;

/// The stack list: one row per stack (a dragged item dropped on one moves there), then the inbox,
/// the all-items and overview switches, and the button for a new stack.
pub(super) fn stack_list(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(vault) = &state.vault else { return };
    let lang = &state.lang;
    kit::caption(ui, label(lang, "library-list-stacks").as_ref());
    let current = &state.browser.selection;
    for s in &vault.overview.stacks {
        let target = Selection::Stack(s.folder.clone());
        let (_, dropped) =
            ui.dnd_drop_zone::<studyfrog_core::uid::Uid, ()>(egui::Frame::new(), |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(14.0 * depth(&vault.overview.stacks, s) as f32);
                    let row = egui::Button::selectable(*current == target, &s.title).truncate();
                    if ui.add(row).on_hover_text(&s.title).clicked() {
                        out.push(Msg::Browse(MsgBrowse::Select(target)));
                    }
                });
            });
        if let Some(uid) = dropped {
            out.push(Msg::Library(LibraryMsg::Bulk(
                crate::library_bulk::BulkMsg::MoveOne(
                    *uid,
                    studyfrog_service::bulk::BulkEdit::AddTo(s.folder.clone()),
                ),
            )));
        }
    }
    let inbox = vault.overview.inbox_items;
    if inbox > 0 {
        let count = inbox.to_string();
        let inbox_label = label_args(lang, "library-list-inbox", &[("count", &count)]);
        if ui
            .selectable_label(*current == Selection::Inbox, inbox_label)
            .clicked()
        {
            out.push(Msg::Browse(MsgBrowse::Select(Selection::Inbox)));
        }
    }
    let all = *current == Selection::Nothing && !state.library.show_overview;
    if ui
        .selectable_label(all, label(lang, "library-list-all-items").as_ref())
        .clicked()
    {
        out.push(Msg::Browse(MsgBrowse::Select(Selection::Nothing)));
        out.push(Msg::Library(LibraryMsg::Overview(false)));
    }
    let overview = *current == Selection::Nothing && state.library.show_overview;
    if ui
        .selectable_label(overview, label(lang, "library-list-overview").as_ref())
        .clicked()
    {
        out.push(Msg::Browse(MsgBrowse::Select(Selection::Nothing)));
        out.push(Msg::Library(LibraryMsg::Overview(true)));
    }
    ui.separator();
    if ui
        .button(label(lang, "library-list-new-stack").as_ref())
        .on_hover_text(label(lang, "library-list-new-stack-hint").into_owned())
        .clicked()
    {
        out.push(Msg::Modal(ModalMsg::OpenCreateStack));
    }
}
