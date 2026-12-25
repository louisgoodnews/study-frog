//! Quiet, dismissible Home screen hint when no diary entry exists yet today.
use crate::msg::MsgVault;

use eframe::egui::{self, RichText, Role, WidgetInfo};
use studyfrog_core::civil::date_from_days;

use crate::diary_filter::has_entry_for_date;
use crate::diary_msg::DiaryMsg;
use crate::model::ui_language::label;
use crate::msg::Msg;
use crate::state::{Screen, State};
use crate::theme::palette_of;
use crate::view::home_hero;

/// Draw the quiet "No diary entry yet today" hint on Home if enabled and needed.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if !state.diary.settings.show_home_hint || state.diary.hint_dismissed {
        return;
    }

    let today = date_from_days(state.wall_ms.div_euclid(86_400_000));
    if has_entry_for_date(&state.diary.entries, today) {
        return;
    }

    let p = palette_of(ui);
    let lang = &state.lang;
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new(label(lang, "diary-home-hint-text")).color(p.text_weak));
            ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
                let dismiss_btn = ui
                    .button(label(lang, "diary-dismiss"))
                    .on_hover_text(label(lang, "diary-dismiss-hint"));
                let dismiss_a11y = label(lang, "diary-home-hint-dismiss-a11y");
                dismiss_btn
                    .widget_info(|| WidgetInfo::labeled(Role::Button, true, dismiss_a11y.as_ref()));
                if dismiss_btn.clicked() {
                    out.push(Msg::Diary(DiaryMsg::DismissHomeHint));
                }

                let write_btn = crate::view::kit::quiet_button(
                    ui,
                    label(lang, "diary-home-hint-write").as_ref(),
                )
                .on_hover_text(label(lang, "diary-day-write-hint"));
                let write_a11y = label(lang, "diary-home-hint-write-a11y");
                write_btn
                    .widget_info(|| WidgetInfo::labeled(Role::Button, true, write_a11y.as_ref()));
                if write_btn.clicked() {
                    out.push(Msg::Diary(DiaryMsg::NewEntry(today)));
                    out.push(Msg::Vault(MsgVault::Navigate(Screen::Diary)));
                }
            });
        });
    });
}
