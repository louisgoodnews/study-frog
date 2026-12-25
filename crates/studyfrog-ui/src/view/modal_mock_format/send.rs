use super::*;
use crate::model::ui_language::{LangState, label, label_args};

/// Pushes a format modal message, wrapped as a mock exam message, onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: FormatModalMsg) {
    out.push(Msg::MockExam(MockExamMsg::FormatModal(m)));
}

/// Render the mock exam item format selection modal.
pub fn draw(modal: &MockExamFormatModal, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let pal = palette_of(ui);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new(label(lang, "ui-modals-mock-title"))
                    .strong()
                    .size(crate::typo::size(ui, crate::typo::Tier::Heading)),
            );
            ui.label(RichText::new(&modal.title).color(pal.text_weak));
        });
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if icon_button(ui, Glyph::Close, &label(lang, "ui-modals-close"), false).clicked() {
                out.push(Msg::Modal(ModalMsg::Close));
            }
        });
    });
    ui.add_space(8.0);
    mode_and_total_row(modal, lang, ui, out);
    ui.add_space(8.0);
    let plan = resolve_format_plan(&modal.mix).ok();
    kit::card(ui, |ui| {
        for fmt in ALL_EXAM_FORMATS {
            format_row(modal, fmt, plan.as_ref(), lang, ui, out);
        }
    });
    ui.add_space(8.0);
    summary_and_error(modal, plan.as_ref(), lang, ui);
    ui.add_space(10.0);
    footer_buttons(modal, lang, ui, out);
}

/// Draws the row that chooses between proportions and exact counts and, for proportions, the total number of questions.
pub(in super::super) fn mode_and_total_row(
    modal: &MockExamFormatModal,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(label(lang, "ui-modals-mock-mix-by"));
        let weights_btn = ui
            .add(egui::Button::selectable(
                modal.mix.mode == MixMode::Weights,
                label(lang, "ui-modals-mock-proportions"),
            ))
            .on_hover_text(label(lang, "ui-modals-mock-proportions-hint"));
        let w_a11y = label(lang, "ui-modals-mock-proportions-a11y");
        weights_btn.widget_info(move || WidgetInfo::labeled(Role::Button, true, w_a11y.as_ref()));
        if weights_btn.clicked() {
            send(out, FormatModalMsg::SetMode(MixMode::Weights));
        }
        let counts_btn = ui
            .add(egui::Button::selectable(
                modal.mix.mode == MixMode::Counts,
                label(lang, "ui-modals-mock-exact"),
            ))
            .on_hover_text(label(lang, "ui-modals-mock-exact-hint"));
        let c_a11y = label(lang, "ui-modals-mock-exact-a11y");
        counts_btn.widget_info(move || WidgetInfo::labeled(Role::Button, true, c_a11y.as_ref()));
        if counts_btn.clicked() {
            send(out, FormatModalMsg::SetMode(MixMode::Counts));
        }
        ui.add_space(12.0);
        if modal.mix.mode == MixMode::Weights {
            ui.label(label(lang, "ui-modals-mock-total-label"));
            let dec = ui
                .small_button(label(lang, "ui-modals-mock-dec-sym"))
                .on_hover_text(label(lang, "ui-modals-mock-dec-total-hint"));
            let d_a11y = label(lang, "ui-modals-mock-dec-total-a11y");
            dec.widget_info(move || WidgetInfo::labeled(Role::Button, true, d_a11y.as_ref()));
            if dec.clicked() {
                send(out, FormatModalMsg::StepTotal(-1));
            }
            let mut total = modal.mix.total_questions;
            let drag = ui
                .add(egui::DragValue::new(&mut total).range(1..=MAX_EXAM_QUESTIONS))
                .on_hover_text(label(lang, "ui-modals-mock-total-range-hint"));
            let t_a11y = label(lang, "ui-modals-mock-total-a11y");
            drag.widget_info(move || WidgetInfo::labeled(Role::TextInput, true, t_a11y.as_ref()));
            if drag.changed() {
                send(out, FormatModalMsg::SetTotal(total));
            }
            let inc = ui
                .small_button(label(lang, "ui-modals-mock-inc-sym"))
                .on_hover_text(label(lang, "ui-modals-mock-inc-total-hint"));
            let i_a11y = label(lang, "ui-modals-mock-inc-total-a11y");
            inc.widget_info(move || WidgetInfo::labeled(Role::Button, true, i_a11y.as_ref()));
            if inc.clicked() {
                send(out, FormatModalMsg::StepTotal(1));
            }
        } else {
            let total = resolved_mix_total(&modal.mix).to_string();
            let text = label_args(lang, "ui-modals-mock-total-exact", &[("total", &total)]);
            ui.label(RichText::new(text).strong());
        }
    });
}
