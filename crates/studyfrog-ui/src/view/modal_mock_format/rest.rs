use super::*;

/// Draws the row of one item format: its include checkbox, its resolved question count and its count or weight controls.
pub(in crate::view::modal_mock_format) fn format_row(
    modal: &MockExamFormatModal,
    fmt: ExamItemFormat,
    plan: Option<&FormatPlan>,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let pal = palette_of(ui);
    let alloc = modal.mix.formats[format_index(fmt)];
    let label = format_label(fmt);
    ui.horizontal(|ui| {
        let mut enabled = alloc.enabled;
        let chk = ui.checkbox(&mut enabled, label);
        chk.widget_info(|| WidgetInfo::labeled(Role::CheckBox, true, format!("Include {label}")));
        if chk.changed() {
            send(out, FormatModalMsg::ToggleFormat(fmt, enabled));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let resolved = plan.map_or(0, |p| plan_count(p, fmt));
            kit::pill(
                ui,
                &format!("{resolved} q"),
                if alloc.enabled {
                    pal.accent
                } else {
                    pal.text_weak
                },
            );
            ui.add_enabled_ui(alloc.enabled, |ui| {
                let inc = ui
                    .small_button("+")
                    .on_hover_text(format!("Increase {label} value."));
                inc.widget_info(|| {
                    WidgetInfo::labeled(Role::Button, true, format!("Increase {label}"))
                });
                if inc.clicked() {
                    send(out, FormatModalMsg::StepValue(fmt, 1));
                }
                let mut val = alloc.value;
                let unit = if modal.mix.mode == MixMode::Weights {
                    "weight"
                } else {
                    "count"
                };
                let drag = ui
                    .add(egui::DragValue::new(&mut val).range(0..=MAX_EXAM_QUESTIONS))
                    .on_hover_text(format!("{label} {unit}."));
                drag.widget_info(|| {
                    WidgetInfo::labeled(Role::TextInput, true, format!("{label} {unit}"))
                });
                if drag.changed() {
                    send(out, FormatModalMsg::SetValue(fmt, val));
                }
                let dec = ui
                    .small_button("-")
                    .on_hover_text(format!("Decrease {label} value."));
                dec.widget_info(|| {
                    WidgetInfo::labeled(Role::Button, true, format!("Decrease {label}"))
                });
                if dec.clicked() {
                    send(out, FormatModalMsg::StepValue(fmt, -1));
                }
            });
        });
    });
}

/// Draws the summary of the planned mix and any error in the format choice.
pub(in crate::view::modal_mock_format) fn summary_and_error(
    modal: &MockExamFormatModal,
    plan: Option<&FormatPlan>,
    ui: &mut egui::Ui,
) {
    let pal = palette_of(ui);
    if let Some(p) = plan {
        let parts: Vec<String> = ALL_EXAM_FORMATS
            .iter()
            .filter_map(|&fmt| {
                let n = plan_count(p, fmt);
                (n > 0).then(|| format!("{} ({n})", format_label(fmt)))
            })
            .collect();
        let total = resolved_mix_total(&modal.mix);
        ui.weak(format!("Summary: {} · {total} questions", parts.join(", ")));
    }
    if let Some(err) = &modal.error {
        ui.colored_label(pal.danger, err);
    }
}

/// Draws the footer: Reset defaults, Cancel, and Generate exam, which is enabled only while there is no error.
pub(in crate::view::modal_mock_format) fn footer_buttons(
    modal: &MockExamFormatModal,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal(|ui| {
        if kit::quiet_button(ui, "Reset defaults")
            .on_hover_text("Restore the default mix across all six item formats.")
            .clicked()
        {
            send(out, FormatModalMsg::ResetDefaults);
        }
        if ui
            .button("Cancel")
            .on_hover_text("Close without generating an exam.")
            .clicked()
        {
            out.push(Msg::Modal(ModalMsg::Close));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let valid = modal.error.is_none();
            ui.add_enabled_ui(valid, |ui| {
                if kit::primary_button(ui, "Generate exam")
                    .on_hover_text("Generate the mock exam with the selected item formats.")
                    .clicked()
                {
                    send(out, FormatModalMsg::Confirm);
                }
            });
        });
    });
}
