use super::*;
use crate::model::ui_language::{LangState, label};

/// 'Discard what you wrote?' pop-up window shown over the Create dialog when closing a dirty form.
pub(in super::super) fn discard_question(
    ctx: &egui::Context,
    lang: &LangState,
    out: &mut Vec<Msg>,
) {
    egui::Window::new(label(lang, "ui-modals-discard-title"))
        .order(egui::Order::Tooltip)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            let warning = crate::theme::palette_of(ui).warning;
            ui.colored_label(warning, label(lang, "ui-modals-discard-lost"));
            ui.horizontal(|ui| {
                if ui
                    .button(label(lang, "ui-modals-discard-keep"))
                    .on_hover_text(label(lang, "ui-modals-discard-keep-hint"))
                    .clicked()
                {
                    out.push(Msg::Modal(ModalMsg::KeepEditing));
                }
                if ui
                    .button(label(lang, "ui-modals-discard-confirm"))
                    .on_hover_text(label(lang, "ui-modals-discard-confirm-hint"))
                    .clicked()
                {
                    out.push(Msg::Modal(ModalMsg::Discard));
                }
            });
        });
}

/// Non-blocking complexity hint shown when a WIP draft exceeds the user's retained average (EPIC-077).
pub(in super::super) fn complexity_banner(
    warning: &str,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let color = crate::theme::palette_of(ui).warning;
    ui.add_space(4.0);
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(color, warning);
            if ui
                .small_button(label(lang, "ui-modals-complexity-dismiss"))
                .on_hover_text(label(lang, "ui-modals-complexity-dismiss-hint"))
                .clicked()
            {
                out.push(Msg::Modal(ModalMsg::DismissComplexityWarning));
            }
        });
    });
}
