use super::*;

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
pub(in super::super) fn standard_scales_section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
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

/// Draws the section that lists the user-defined custom scales.
pub(in super::super) fn custom_scales_section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    crate::view::kit::section(ui, "User-defined custom scales");
    ui.weak("Track personal factors like caffeine, environment, or physical posture.");
    ui.add_space(4.0);

    crate::view::kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if state.diary.settings.custom_scales.is_empty() {
            ui.weak("No custom scales defined.");
        } else {
            for scale in &state.diary.settings.custom_scales {
                ui.horizontal(|ui| {
                    ui.strong(&scale.name);
                    ui.label(format!("({}..={}): {}", scale.min, scale.max, scale.prompt));
                    ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
                        let del = ui.button("Remove").on_hover_text(
                            "Removes this rating scale; past entries keep their ratings.",
                        );
                        del.widget_info(|| {
                            WidgetInfo::labeled(
                                Role::Button,
                                true,
                                format!("Remove custom scale {}", scale.name),
                            )
                        });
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
