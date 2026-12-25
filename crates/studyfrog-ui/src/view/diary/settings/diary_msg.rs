use super::*;
use crate::model::ui_language::{label, label_args};

/// Pushes a diary message onto the output.
pub(in super::super) fn diary_msg(out: &mut Vec<Msg>, m: DiaryMsg) {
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
pub(in super::super) fn home_hint_section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    crate::view::kit::section(ui, label(lang, "diary-settings-home-heading").as_ref());
    crate::view::kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let mut enabled = state.diary.settings.show_home_hint;
        let cb = ui.checkbox(&mut enabled, label(lang, "diary-settings-home-toggle"));
        let cb_a11y = label(lang, "diary-settings-home-toggle-a11y");
        cb.widget_info(|| WidgetInfo::labeled(Role::CheckBox, true, cb_a11y.as_ref()));
        if enabled != state.diary.settings.show_home_hint {
            diary_msg(out, DiaryMsg::SetShowHomeHint(enabled));
        }
    });
}

/// Draws the section that lists the standard rating scales.
pub(in super::super) fn standard_scales_section(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let lang = &state.lang;
    crate::view::kit::section(ui, label(lang, "diary-settings-standard-heading").as_ref());
    ui.weak(label(lang, "diary-settings-standard-help"));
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
            let scale_name = label(lang, info.name_key);
            let scale_question = label(lang, info.question_key);
            let scale_text = format!("{scale_name} — {scale_question}");
            let cb = ui.checkbox(&mut is_on, scale_text);
            let cb_a11y = label_args(
                lang,
                "diary-settings-standard-toggle-a11y",
                &[("name", scale_name.as_ref())],
            );
            cb.widget_info(|| WidgetInfo::labeled(Role::CheckBox, true, &cb_a11y));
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

/// Draws the section that lists the user-defined custom scales.
pub(in super::super) fn custom_scales_section(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let lang = &state.lang;
    crate::view::kit::section(ui, label(lang, "diary-settings-custom-heading").as_ref());
    ui.weak(label(lang, "diary-settings-custom-help"));
    ui.add_space(4.0);

    crate::view::kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if state.diary.settings.custom_scales.is_empty() {
            ui.weak(label(lang, "diary-settings-custom-empty"));
        } else {
            for scale in &state.diary.settings.custom_scales {
                ui.horizontal(|ui| {
                    ui.strong(&scale.name);
                    ui.label(format!("({}..={}): {}", scale.min, scale.max, scale.prompt));
                    ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
                        let del = ui
                            .button(label(lang, "diary-settings-custom-remove"))
                            .on_hover_text(label(lang, "diary-settings-custom-remove-hint"));
                        let del_a11y = label_args(
                            lang,
                            "diary-settings-custom-remove-a11y",
                            &[("name", &scale.name)],
                        );
                        del.widget_info(|| WidgetInfo::labeled(Role::Button, true, &del_a11y));
                        if del.clicked() {
                            diary_msg(out, DiaryMsg::RemoveCustomScale(scale.id.clone()));
                        }
                    });
                });
                ui.separator();
            }
        }

        ui.add_space(8.0);
        add_custom_scale_form(state, ui, out);
    });
}
