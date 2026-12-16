//! The Due now column of the home screen: the items due for review, then the stacks waiting for a rehearsal.

use eframe::egui::{self, RichText};
use studyfrog_core::plan::item_kind_name;
use studyfrog_service::home::HomeSummary;

use crate::home_ui::HomeMsg;
use crate::msg::Msg;
use crate::msg::MsgBrowse;
use crate::theme::palette_of;
use crate::view::kit;

use super::{column_card, overdue};

/// The Due now column: the items due for review, then the stacks waiting for a rehearsal.
pub(super) fn due_column(h: &HomeSummary, fill: f32, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    kit::section(ui, "Due now");
    column_card(ui, fill, |ui| {
        let p = palette_of(ui);
        ui.label(
            RichText::new(format!("{} due for review, {} new", h.due_now, h.new_items))
                .color(p.text_weak),
        );
        if h.due_items.is_empty() {
            ui.add_space(4.0);
            let text = match h.new_items {
                0 => "You are all caught up.".to_owned(),
                n => format!("Nothing is overdue. {n} new items are waiting to be learned."),
            };
            ui.label(text);
        }
        for i in &h.due_items {
            ui.horizontal_wrapped(|ui| {
                kit::pill(ui, item_kind_name(i.kind), p.text_weak);
                if ui
                    .link(&i.title)
                    .on_hover_text("Opens this item.")
                    .clicked()
                {
                    out.push(Msg::Browse(MsgBrowse::OpenItem(i.uid)));
                }
                if let Some(due) = i.due {
                    ui.label(
                        RichText::new(overdue(h.now_ms, due.0))
                            .small()
                            .color(p.warning),
                    );
                }
            });
        }
        ui.add_space(8.0);
        ui.separator();
        stacks_waiting(h, ui, out);
    });
}

/// The stacks with items due or new, busiest first, each with a Rehearse button.
fn stacks_waiting(h: &HomeSummary, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    let mut waiting: Vec<_> = h.stacks.iter().filter(|s| s.due + s.new > 0).collect();
    waiting.sort_by_key(|s| std::cmp::Reverse(s.due * 1000 + s.new));
    if waiting.is_empty() {
        ui.weak("Nothing is waiting in any stack.");
    }
    for s in waiting.into_iter().take(6) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(&s.title).strong());
            if s.due > 0 {
                kit::pill(ui, &format!("{} due", s.due), p.warning);
            }
            if s.new > 0 {
                kit::pill(ui, &format!("{} new", s.new), p.accent);
            }
            let name = format!("Rehearse {}", s.title);
            let button = ui.button("Rehearse").on_hover_text("Starts a rehearsal.");
            button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
            if button.clicked() {
                out.push(Msg::Home(HomeMsg::RehearseStack(s.folder.clone())));
            }
        });
        ui.add_space(4.0);
    }
}
