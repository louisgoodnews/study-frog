//! The Due now column of the home screen: the items due for review, then the stacks waiting for a rehearsal.

use eframe::egui::{self, RichText};
use studyfrog_core::plan::item_kind_name;
use studyfrog_service::home::HomeSummary;

use crate::home_ui::HomeMsg;
use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::msg::MsgBrowse;
use crate::theme::palette_of;
use crate::view::kit;

use super::{column_card, overdue};

/// The Due now column: the items due for review, then the stacks waiting for a rehearsal.
pub(super) fn due_column(
    h: &HomeSummary,
    lang: &LangState,
    fill: f32,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    kit::section(ui, &label(lang, "ui-settings-home-due-now"));
    column_card(ui, fill, |ui| {
        let p = palette_of(ui);
        let due_s = h.due_now.to_string();
        let new_s = h.new_items.to_string();
        ui.label(
            RichText::new(label_args(
                lang,
                "ui-settings-home-due-summary",
                &[("due", &due_s), ("new", &new_s)],
            ))
            .color(p.text_weak),
        );
        if h.due_items.is_empty() {
            ui.add_space(4.0);
            let text = match h.new_items {
                0 => label(lang, "ui-settings-home-caught-up").into_owned(),
                n => label_args(
                    lang,
                    "ui-settings-home-new-waiting",
                    &[("count", &n.to_string())],
                ),
            };
            ui.label(text);
        }
        for i in &h.due_items {
            ui.horizontal_wrapped(|ui| {
                kit::pill(ui, item_kind_name(i.kind), p.text_weak);
                if ui
                    .link(&i.title)
                    .on_hover_text(label(lang, "ui-settings-home-open-item-hint"))
                    .clicked()
                {
                    out.push(Msg::Browse(MsgBrowse::OpenItem(i.uid)));
                }
                if let Some(due) = i.due {
                    ui.label(
                        RichText::new(overdue(lang, h.now_ms, due.0))
                            .small()
                            .color(p.warning),
                    );
                }
            });
        }
        ui.add_space(8.0);
        ui.separator();
        stacks_waiting(h, lang, ui, out);
    });
}

/// The stacks with items due or new, busiest first, each with a Rehearse button.
fn stacks_waiting(h: &HomeSummary, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    let mut waiting: Vec<_> = h.stacks.iter().filter(|s| s.due + s.new > 0).collect();
    waiting.sort_by_key(|s| std::cmp::Reverse(s.due * 1000 + s.new));
    if waiting.is_empty() {
        ui.weak(label(lang, "ui-settings-home-nothing-waiting"));
    }
    for s in waiting.into_iter().take(6) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(&s.title).strong());
            if s.due > 0 {
                let due_s = label_args(
                    lang,
                    "ui-settings-home-pill-due",
                    &[("count", &s.due.to_string())],
                );
                kit::pill(ui, &due_s, p.warning);
            }
            if s.new > 0 {
                let new_s = label_args(
                    lang,
                    "ui-settings-home-pill-new",
                    &[("count", &s.new.to_string())],
                );
                kit::pill(ui, &new_s, p.accent);
            }
            let name = label_args(
                lang,
                "ui-settings-home-rehearse-a11y",
                &[("title", &s.title)],
            );
            let button = ui
                .button(label(lang, "ui-settings-home-rehearse"))
                .on_hover_text(label(lang, "ui-settings-home-rehearse-hint"));
            button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
            if button.clicked() {
                out.push(Msg::Home(HomeMsg::RehearseStack(s.folder.clone())));
            }
        });
        ui.add_space(4.0);
    }
}
