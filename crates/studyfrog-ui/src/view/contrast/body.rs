use super::*;
use crate::model::ui_language::{LangState, label};

/// Draws the body of the contrast drill: the error, if any, and then the drill itself.
pub(in super::super) fn body(
    c: &Contrast,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    if let Some(e) = &c.error {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
    if c.items.is_empty() {
        ui.weak(label(lang, "ui-settings-contrast-loading"));
        return;
    }
    let n = c.items.len();
    ui.weak(label(lang, "ui-settings-contrast-match-prompt"));
    ui.columns(n, |cols| {
        for (i, col) in cols.iter_mut().enumerate() {
            kit::card(col, |ui| {
                ui.set_width(ui.available_width());
                match_column(c, lang, i, ui, out);
            });
        }
    });
    if !c.checked {
        answers(c, ui);
        let all = c.picks.iter().all(Option::is_some);
        if ui
            .add_enabled_ui(all, |ui| {
                kit::primary_button(ui, &label(lang, "ui-settings-contrast-check"))
                    .on_hover_text(label(lang, "ui-settings-contrast-check-hint"))
            })
            .inner
            .clicked()
        {
            out.push(msg(ContrastMsg::Check));
        }
        return;
    }
    ui.separator();
    ui.columns(n, |cols| {
        for (i, col) in cols.iter_mut().enumerate() {
            reveal_column(c, lang, i, col);
        }
    });
    ui.separator();
    keep(c, lang, ui, out);
}

/// The drill window while one is open.
pub fn window(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(c) = &state.recall.contrast else {
        return;
    };
    let lang = &state.lang;
    let mut open = true;
    egui::Window::new(label(lang, "ui-settings-contrast-title"))
        .collapsible(false)
        .resizable(true)
        .default_width(820.0)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .open(&mut open)
        .show(ui.ctx(), |ui| {
            egui::ScrollArea::vertical()
                .max_height(560.0)
                .show(ui, |ui| body(c, lang, ui, out));
            if ui
                .button(label(lang, "ui-settings-contrast-close"))
                .on_hover_text(label(lang, "ui-settings-contrast-close-hint"))
                .clicked()
            {
                out.push(msg(ContrastMsg::Close));
            }
        });
    if !open {
        out.push(msg(ContrastMsg::Close));
    }
}
