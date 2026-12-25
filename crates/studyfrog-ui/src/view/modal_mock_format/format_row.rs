use super::*;
use crate::model::ui_language::{LangState, label, label_args};

/// Draws the row of one item format: its include checkbox, its resolved question count and its count or weight controls.
pub(in super::super) fn format_row(
    modal: &MockExamFormatModal,
    fmt: ExamItemFormat,
    plan: Option<&FormatPlan>,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let pal = palette_of(ui);
    let alloc = modal.mix.formats[format_index(fmt)];
    let fmt_name = format_label(fmt);
    let la = label_args;
    ui.horizontal(|ui| {
        let mut enabled = alloc.enabled;
        let chk = ui.checkbox(&mut enabled, fmt_name);
        let chk_a11y = la(lang, "ui-modals-mock-include-a11y", &[("format", fmt_name)]);
        chk.widget_info(move || WidgetInfo::labeled(Role::CheckBox, true, &chk_a11y));
        if chk.changed() {
            send(out, FormatModalMsg::ToggleFormat(fmt, enabled));
        }
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            let resolved = plan.map_or(0, |p| plan_count(p, fmt)).to_string();
            let q_pill = la(lang, "ui-modals-mock-q-pill", &[("count", &resolved)]);
            let pill_col = if alloc.enabled {
                pal.accent
            } else {
                pal.text_weak
            };
            kit::pill(ui, &q_pill, pill_col);
            ui.add_enabled_ui(alloc.enabled, |ui| {
                let inc_hint = la(lang, "ui-modals-mock-inc-val-hint", &[("format", fmt_name)]);
                let inc_a11y = la(lang, "ui-modals-mock-inc-val-a11y", &[("format", fmt_name)]);
                let inc = ui
                    .small_button(label(lang, "ui-modals-mock-inc-sym"))
                    .on_hover_text(inc_hint);
                inc.widget_info(move || WidgetInfo::labeled(Role::Button, true, &inc_a11y));
                if inc.clicked() {
                    send(out, FormatModalMsg::StepValue(fmt, 1));
                }
                let mut val = alloc.value;
                let unit_key = if modal.mix.mode == MixMode::Weights {
                    "ui-modals-mock-unit-weight"
                } else {
                    "ui-modals-mock-unit-count"
                };
                let unit = label(lang, unit_key);
                let val_args = [("format", fmt_name), ("unit", unit.as_ref())];
                let val_hint = la(lang, "ui-modals-mock-val-hint", &val_args);
                let val_a11y = la(lang, "ui-modals-mock-val-a11y", &val_args);
                let drag = ui
                    .add(egui::DragValue::new(&mut val).range(0..=MAX_EXAM_QUESTIONS))
                    .on_hover_text(val_hint);
                drag.widget_info(move || WidgetInfo::labeled(Role::TextInput, true, &val_a11y));
                if drag.changed() {
                    send(out, FormatModalMsg::SetValue(fmt, val));
                }
                let dec_hint = la(lang, "ui-modals-mock-dec-val-hint", &[("format", fmt_name)]);
                let dec_a11y = la(lang, "ui-modals-mock-dec-val-a11y", &[("format", fmt_name)]);
                let dec = ui
                    .small_button(label(lang, "ui-modals-mock-dec-sym"))
                    .on_hover_text(dec_hint);
                dec.widget_info(move || WidgetInfo::labeled(Role::Button, true, &dec_a11y));
                if dec.clicked() {
                    send(out, FormatModalMsg::StepValue(fmt, -1));
                }
            });
        });
    });
}

/// Draws the summary of the planned mix and any error in the format choice.
pub(in super::super) fn summary_and_error(
    modal: &MockExamFormatModal,
    plan: Option<&FormatPlan>,
    lang: &LangState,
    ui: &mut egui::Ui,
) {
    let pal = palette_of(ui);
    if let Some(p) = plan {
        let parts: Vec<String> = ALL_EXAM_FORMATS
            .iter()
            .filter_map(|&fmt| {
                let n = plan_count(p, fmt);
                (n > 0).then(|| {
                    let count = n.to_string();
                    label_args(
                        lang,
                        "ui-modals-mock-summary-part",
                        &[("format", format_label(fmt)), ("count", &count)],
                    )
                })
            })
            .collect();
        let total = resolved_mix_total(&modal.mix).to_string();
        let joined = parts.join(", ");
        ui.weak(label_args(
            lang,
            "ui-modals-mock-summary",
            &[("parts", &joined), ("total", &total)],
        ));
    }
    if let Some(err) = &modal.error {
        ui.colored_label(pal.danger, err);
    }
}

/// Draws the footer: Reset defaults, Cancel, and Generate exam, which is enabled only while there is no error.
pub(in super::super) fn footer_buttons(
    modal: &MockExamFormatModal,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal(|ui| {
        if kit::quiet_button(ui, &label(lang, "ui-modals-mock-reset"))
            .on_hover_text(label(lang, "ui-modals-mock-reset-hint"))
            .clicked()
        {
            send(out, FormatModalMsg::ResetDefaults);
        }
        if ui
            .button(label(lang, "common-cancel"))
            .on_hover_text(label(lang, "ui-modals-mock-cancel-hint"))
            .clicked()
        {
            out.push(Msg::Modal(ModalMsg::Close));
        }
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            let valid = modal.error.is_none();
            ui.add_enabled_ui(valid, |ui| {
                if kit::primary_button(ui, &label(lang, "ui-modals-mock-confirm"))
                    .on_hover_text(label(lang, "ui-modals-mock-confirm-hint"))
                    .clicked()
                {
                    send(out, FormatModalMsg::Confirm);
                }
            });
        });
    });
}
