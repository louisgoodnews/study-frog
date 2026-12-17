//! Diary settings view: scale visibility, custom scales, and Home hint toggle.
mod rest;
use rest::*;

use eframe::egui::{self, Role, TextEdit, WidgetInfo};
use studyfrog_core::diary::STANDARD_SCALES;

use crate::diary_msg::DiaryMsg;
use crate::diary_scales::standard_scale_info;
use crate::diary_types::CustomScaleDef;
use crate::msg::Msg;
use crate::state::State;

/// Pushes a diary message onto the output.
fn diary_msg(out: &mut Vec<Msg>, m: DiaryMsg) {
    out.push(Msg::Diary(m));
}

/// Draw the diary configuration sections in the Settings screen.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    home_hint_section(state, ui, out);
    ui.add_space(16.0);
    standard_scales_section(state, ui, out);
    ui.add_space(16.0);
    custom_scales_section(state, ui, out);
}

/// Draws the Home screen reminder section of the diary settings.
fn home_hint_section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    crate::view::kit::section(ui, "Home screen reminder");
    crate::view::kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let mut enabled = state.diary.settings.show_home_hint;
        let cb = ui.checkbox(
            &mut enabled,
            "Show quiet 'No diary entry yet today' hint on Home screen",
        );
        cb.widget_info(|| {
            WidgetInfo::labeled(Role::CheckBox, true, "Show quiet diary hint on Home screen")
        });
        if enabled != state.diary.settings.show_home_hint {
            diary_msg(out, DiaryMsg::SetShowHomeHint(enabled));
        }
    });
}

/// Draws the section that lists the standard rating scales.
fn standard_scales_section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    crate::view::kit::section(ui, "Standard rating scales");
    ui.weak("Select which of the 13 standard self-assessment scales appear in the entry form.");
    ui.add_space(4.0);
    crate::view::kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        for &scale_id in &STANDARD_SCALES {
            let Some(info) = standard_scale_info(scale_id) else {
                continue;
            };
            let mut is_on = state
                .diary
                .settings
                .visible_scales
                .iter()
                .any(|s| s == scale_id);
            let label = format!("{} — {}", info.name, info.question);
            let cb = ui.checkbox(&mut is_on, label);
            cb.widget_info(|| {
                WidgetInfo::labeled(
                    Role::CheckBox,
                    true,
                    format!("Toggle visibility for {}", info.name),
                )
            });
            if is_on
                != state
                    .diary
                    .settings
                    .visible_scales
                    .iter()
                    .any(|s| s == scale_id)
            {
                diary_msg(
                    out,
                    DiaryMsg::ToggleScaleVisibility(scale_id.to_owned(), is_on),
                );
            }
        }
    });
}
