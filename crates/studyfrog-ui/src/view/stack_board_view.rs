//! The Board tab: the stack's items in a column for each status. An item moves by dragging it to another column or with its
//! menu, which writes the status into its file.
use crate::msg::MsgBrowse;

use eframe::egui::{self, CornerRadius, Frame, Id, Margin, Stroke};
use studyfrog_core::status::{STATUSES, Status, status_label};
use studyfrog_core::uid::Uid;
use studyfrog_service::bulk::BulkEdit;

use crate::library_bulk::BulkMsg;
use crate::library_ui::LibraryMsg;
use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;

/// Queues a move of one item to the given status.
fn move_to(out: &mut Vec<Msg>, uid: Uid, status: Status) {
    out.push(Msg::Library(LibraryMsg::Bulk(BulkMsg::MoveOne(
        uid,
        BulkEdit::Status(status),
    ))));
}

/// Fields required to draw one board card.
struct CardRow<'a> {
    uid: Uid,
    title: &'a str,
    status: Status,
    from: Option<&'a str>,
}

/// Draws a board card for an item with its drag handle, its primary stack when it comes from elsewhere, an open link and a move menu.
fn card(lang: &LangState, row: CardRow<'_>, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let CardRow {
        uid,
        title,
        status,
        from,
    } = row;
    ui.dnd_drag_source(Id::unique(("board-card", uid)), uid, |ui| {
        ui.label(title);
    });
    if let Some(primary) = from {
        ui.weak(label_args(
            lang,
            "ui-items-from-stack",
            &[("stack", primary)],
        ));
    }
    ui.horizontal(|ui| {
        if ui
            .link(label_args(lang, "ui-items-open-item", &[("title", title)]))
            .on_hover_text(label(lang, "ui-items-open-item-hint"))
            .clicked()
        {
            out.push(Msg::Browse(MsgBrowse::OpenItem(uid)));
        }
        ui.menu_button(
            label_args(lang, "ui-items-board-move", &[("title", title)]),
            |ui| {
                for s in STATUSES.iter().filter(|s| **s != status) {
                    if ui
                        .button(status_label(*s))
                        .on_hover_text(label(lang, "ui-items-board-move-status-hint"))
                        .clicked()
                    {
                        move_to(out, uid, *s);
                        ui.close();
                    }
                }
            },
        )
        .response
        .on_hover_text(label(lang, "ui-items-board-move-hint"));
    });
    ui.separator();
}

/// Draws one board column for a status with its member items and a drop zone that moves dropped items to that status.
fn column(state: &State, folder: &str, status: Status, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let pal = palette_of(ui);
    let members: Vec<_> = state
        .library
        .items
        .iter()
        .filter(|i| {
            i.row.status == status
                && (i.row.stacks.iter().step_by(2).any(|c| c == folder)
                    || i.references
                        .iter()
                        .any(|r| r.folder.as_deref() == Some(folder)))
        })
        .collect();
    ui.label(egui::RichText::new(format!("{} ({})", status_label(status), members.len())).strong());
    let zone = Frame::new()
        .stroke(Stroke::new(1.0, pal.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(6));
    let (_, dropped) = ui.dnd_drop_zone::<Uid, ()>(zone, |ui| {
        ui.set_min_height(100.0);
        ui.set_width(ui.available_width());
        for i in &members {
            let from = if !i.row.stacks.iter().step_by(2).any(|c| c == folder) {
                i.references
                    .iter()
                    .find(|r| r.primary)
                    .map(|r| r.title.as_str())
            } else {
                None
            };
            let row = CardRow {
                uid: i.uid,
                title: &i.row.title,
                status,
                from,
            };
            card(&state.lang, row, ui, out);
        }
    });
    if let Some(uid) = dropped {
        move_to(out, *uid, status);
    }
}

/// The tab.
pub fn draw(state: &State, folder: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.weak(label(&state.lang, "ui-items-board-intro"));
    ui.columns(STATUSES.len(), |cols| {
        for (col, status) in cols.iter_mut().zip(STATUSES) {
            column(state, folder, status, col, out);
        }
    });
}
