//! The Backlog tab: "Up next" and "Not yet planned" with the count per status, and items that move between them by dragging
//! or by a button.
use crate::msg::MsgBrowse;

use eframe::egui::{self, CornerRadius, Frame, Id, Margin, Stroke};
use studyfrog_core::status::{STATUSES, status_label};
use studyfrog_core::uid::Uid;
use studyfrog_service::bulk::BulkEdit;

use crate::library_ui::LibraryMsg;
use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::stack_backlog::{backlog, counts, status_for};
use crate::state::State;
use crate::theme::palette_of;

/// Summarises the status counts of a backlog column, such as "3 next, 2 done", or says it is empty.
fn counts_line(lang: &LangState, n: [usize; 5]) -> String {
    let parts: Vec<String> = STATUSES
        .iter()
        .zip(n)
        .filter(|(_, n)| *n > 0)
        .map(|(s, n)| format!("{n} {}", status_label(*s)))
        .collect();
    if parts.is_empty() {
        label(lang, "ui-items-backlog-counts-empty").into_owned()
    } else {
        parts.join(", ")
    }
}

/// Queues a move of one item to the up-next or backlog status.
fn move_to(out: &mut Vec<Msg>, uid: Uid, up_next: bool) {
    out.push(Msg::Library(LibraryMsg::Bulk(
        crate::library_bulk::BulkMsg::MoveOne(uid, BulkEdit::Status(status_for(up_next))),
    )));
}

/// Draws one backlog column with its title, count, the items in it, and a drop zone that moves dropped items.
fn column(
    state: &State,
    (folder, title): (&str, &str),
    items: &[usize],
    up_next: bool,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let lib = &state.library;
    let lang = &state.lang;
    let pal = palette_of(ui);
    ui.label(egui::RichText::new(format!("{title} ({})", items.len())).strong());
    ui.weak(counts_line(lang, counts(lib, items)));
    let zone = Frame::new()
        .stroke(Stroke::new(1.0, pal.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(8));
    let (_, dropped) = ui.dnd_drop_zone::<Uid, ()>(zone, |ui| {
        ui.set_min_height(80.0);
        ui.set_width(ui.available_width());
        if items.is_empty() {
            ui.weak(label(lang, "ui-items-backlog-column-empty"));
        }
        for i in items {
            let item = &lib.items[*i];
            let name = item.row.title.clone();
            ui.horizontal_wrapped(|ui| {
                ui.dnd_drag_source(Id::unique(("backlog", item.uid)), item.uid, |ui| {
                    ui.label(&name);
                });
                if !item.row.stacks.iter().step_by(2).any(|s| s == folder) {
                    let inbox = label(lang, "ui-items-inbox");
                    let from = item
                        .references
                        .iter()
                        .find(|r| r.primary)
                        .map_or(inbox.as_ref(), |r| r.title.as_str());
                    ui.weak(label_args(lang, "ui-items-from-stack", &[("stack", from)]));
                }
                if ui
                    .link(label_args(lang, "ui-items-open-item", &[("title", &name)]))
                    .on_hover_text(label(lang, "ui-items-open-item-hint"))
                    .clicked()
                {
                    out.push(Msg::Browse(MsgBrowse::OpenItem(item.uid)));
                }
                let (key, target) = if up_next {
                    ("ui-items-backlog-move-not-planned", false)
                } else {
                    ("ui-items-backlog-move-up-next", true)
                };
                let btn = label_args(lang, key, &[("title", &name)]);
                if ui
                    .small_button(btn)
                    .on_hover_text(label(lang, "ui-items-backlog-move-hint"))
                    .clicked()
                {
                    move_to(out, item.uid, target);
                }
            });
        }
    });
    if let Some(uid) = dropped {
        move_to(out, *uid, up_next);
    }
}

/// The tab.
pub fn draw(state: &State, folder: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let today = state.wall_ms.div_euclid(86_400_000);
    let b = backlog(&state.library, folder, today);
    let lang = &state.lang;
    ui.weak(label(lang, "ui-items-backlog-intro"));
    let up_next = label(lang, "ui-items-backlog-up-next");
    let not_planned = label(lang, "ui-items-backlog-not-planned");
    ui.columns(2, |cols| {
        column(
            state,
            (folder, &up_next),
            &b.up_next,
            true,
            &mut cols[0],
            out,
        );
        column(
            state,
            (folder, &not_planned),
            &b.not_planned,
            false,
            &mut cols[1],
            out,
        );
    });
}
