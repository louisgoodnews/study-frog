//! Interactive modal for configuring mock exam item formats and mix (STORY-0207).
mod rest;
use rest::*;

use eframe::egui::{self, Align, Layout, RichText, Role, WidgetInfo};
use studyfrog_rehearsal::exam_format::{
    ALL_EXAM_FORMATS, ExamItemFormat, FormatPlan, MAX_EXAM_QUESTIONS, MixMode, format_index,
    format_label, plan_count, resolve_format_plan, resolved_mix_total,
};

use crate::modal::ModalMsg;
use crate::msg::Msg;
use crate::setup::mock_exam::MockExamMsg;
use crate::setup::mock_exam::format_modal::{FormatModalMsg, MockExamFormatModal};
use crate::theme::palette_of;
use crate::view::icons::{Glyph, icon_button};
use crate::view::kit;

/// Pushes a format modal message, wrapped as a mock exam message, onto the output.
fn send(out: &mut Vec<Msg>, m: FormatModalMsg) {
    out.push(Msg::MockExam(MockExamMsg::FormatModal(m)));
}

/// Render the mock exam item format selection modal.
pub fn draw(modal: &MockExamFormatModal, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let pal = palette_of(ui);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Configure mock exam")
                    .strong()
                    .size(crate::typo::size(ui, crate::typo::Tier::Heading)),
            );
            ui.label(RichText::new(&modal.title).color(pal.text_weak));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button(ui, Glyph::Close, "Close", false).clicked() {
                out.push(Msg::Modal(ModalMsg::Close));
            }
        });
    });
    ui.add_space(8.0);
    mode_and_total_row(modal, ui, out);
    ui.add_space(8.0);
    let plan = resolve_format_plan(&modal.mix).ok();
    kit::card(ui, |ui| {
        for fmt in ALL_EXAM_FORMATS {
            format_row(modal, fmt, plan.as_ref(), ui, out);
        }
    });
    ui.add_space(8.0);
    summary_and_error(modal, plan.as_ref(), ui);
    ui.add_space(10.0);
    footer_buttons(modal, ui, out);
}

/// Draws the row that chooses between proportions and exact counts and, for proportions, the total number of questions.
fn mode_and_total_row(modal: &MockExamFormatModal, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        ui.label("Mix by:");
        let weights_btn = ui
            .add(egui::Button::selectable(
                modal.mix.mode == MixMode::Weights,
                "Proportions",
            ))
            .on_hover_text(
                "Set relative weights and let StudyFrog scale them to the total question count.",
            );
        weights_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Mix by proportions"));
        if weights_btn.clicked() {
            send(out, FormatModalMsg::SetMode(MixMode::Weights));
        }
        let counts_btn = ui
            .add(egui::Button::selectable(
                modal.mix.mode == MixMode::Counts,
                "Exact counts",
            ))
            .on_hover_text("Set the exact number of questions for each enabled format.");
        counts_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Mix by exact counts"));
        if counts_btn.clicked() {
            send(out, FormatModalMsg::SetMode(MixMode::Counts));
        }
        ui.add_space(12.0);
        if modal.mix.mode == MixMode::Weights {
            ui.label("Total questions:");
            let dec = ui
                .small_button("-")
                .on_hover_text("Decrease total questions by 1.");
            dec.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Decrease total questions"));
            if dec.clicked() {
                send(out, FormatModalMsg::StepTotal(-1));
            }
            let mut total = modal.mix.total_questions;
            let drag = ui
                .add(egui::DragValue::new(&mut total).range(1..=MAX_EXAM_QUESTIONS))
                .on_hover_text("Total questions across all selected formats (1 to 50).");
            drag.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, "Total questions"));
            if drag.changed() {
                send(out, FormatModalMsg::SetTotal(total));
            }
            let inc = ui
                .small_button("+")
                .on_hover_text("Increase total questions by 1.");
            inc.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Increase total questions"));
            if inc.clicked() {
                send(out, FormatModalMsg::StepTotal(1));
            }
        } else {
            let total = resolved_mix_total(&modal.mix);
            ui.label(RichText::new(format!("Total: {total} questions")).strong());
        }
    });
}
