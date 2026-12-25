//! The confirmation modal for turning a stack into a normal folder (ADR 0011, TASK-0217).

use eframe::egui::{self, RichText, Role, WidgetInfo};
use studyfrog_service::stack_mark::UnmarkPlan;

use crate::modal::ModalMsg;
use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::theme::palette_of;
use crate::view::icons::{Glyph, icon_button};
use crate::view::kit;

/// Pushes a modal message onto the output.
fn send(out: &mut Vec<Msg>, m: ModalMsg) {
    out.push(Msg::Modal(m));
}

/// Draw the confirmation dialog.
pub fn draw(plan: &UnmarkPlan, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    egui::Frame::window(ui.style()).show(ui, |ui| {
        ui.set_width(460.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(label_args(
                    lang,
                    "ui-modals-unmark-title",
                    &[("title", &plan.title)],
                ))
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong(),
            );
            ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
                if icon_button(ui, Glyph::Close, &label(lang, "ui-modals-close"), false).clicked() {
                    send(out, ModalMsg::Close);
                }
            });
        });

        ui.add_space(8.0);
        ui.label(RichText::new(label(lang, "ui-modals-unmark-intro")).color(p.text_weak));

        ui.add_space(10.0);
        kit::section(ui, &label(lang, "ui-modals-unmark-changes"));
        kit::card(ui, |ui| {
            ui.set_width(ui.available_width());

            let settings_key = if plan.has_settings {
                "ui-modals-unmark-settings-removed"
            } else {
                "ui-modals-unmark-settings-default"
            };
            ui.label(label(lang, settings_key));

            if let Some(s) = plan.status {
                let status = format!("{s:?}");
                ui.label(label_args(
                    lang,
                    "ui-modals-unmark-status",
                    &[("status", &status)],
                ));
            }
            if plan.goals_count > 0 {
                let count = plan.goals_count.to_string();
                ui.label(label_args(
                    lang,
                    "ui-modals-unmark-goals",
                    &[("count", &count)],
                ));
            }
            if !plan.subjects.is_empty() {
                let subjects = plan.subjects.join(", ");
                ui.label(label_args(
                    lang,
                    "ui-modals-unmark-subjects",
                    &[("subjects", &subjects)],
                ));
            }
            if !plan.sub_stacks.is_empty() {
                let count = plan.sub_stacks.len().to_string();
                ui.label(label_args(
                    lang,
                    "ui-modals-unmark-substacks",
                    &[("count", &count)],
                ));
            }
            if !plan.referencing_items.is_empty() {
                let count = plan.referencing_items.len().to_string();
                ui.label(label_args(
                    lang,
                    "ui-modals-unmark-refs",
                    &[("count", &count)],
                ));
            }
            let items = plan.items_count.to_string();
            ui.label(label_args(
                lang,
                "ui-modals-unmark-items",
                &[("count", &items), ("target", &plan.target_title)],
            ));
        });

        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
                let confirm = ui
                    .button(RichText::new(label(lang, "ui-modals-unmark-confirm")).color(p.warning))
                    .on_hover_text(label(lang, "ui-modals-unmark-confirm-hint"));
                let confirm_a11y = label_args(
                    lang,
                    "ui-modals-unmark-confirm-a11y",
                    &[("title", &plan.title)],
                );
                confirm.widget_info(move || WidgetInfo::labeled(Role::Button, true, &confirm_a11y));
                if confirm.clicked() {
                    send(out, ModalMsg::ConfirmUnmark(plan.folder.clone()));
                }

                let cancel_lbl = label(lang, "common-cancel");
                let cancel = ui
                    .button(cancel_lbl.as_ref())
                    .on_hover_text(label(lang, "ui-modals-close-no-change-hint"));
                cancel.widget_info(move || {
                    WidgetInfo::labeled(Role::Button, true, cancel_lbl.as_ref())
                });
                if cancel.clicked() {
                    send(out, ModalMsg::Close);
                }
            });
        });
    });
}
