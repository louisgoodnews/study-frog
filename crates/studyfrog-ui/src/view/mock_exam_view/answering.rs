//! Format-specific mock exam answering controls (STORY-0207).
mod rest;
use rest::*;

use eframe::egui::{self, RichText, Role, TextEdit, WidgetInfo};
use studyfrog_rehearsal::exam_answer::{ExamAnswer, choice_tag};
use studyfrog_rehearsal::exam_format::{ExamItemFormat, format_label};
use studyfrog_rehearsal::mock_exam::{ExamQuestion, all_questions};
use studyfrog_rehearsal::mock_timer::{TimerStatus, timer_status};

use crate::msg::Msg;
use crate::run_clock::mmss;
use crate::setup::mock_exam::{MockExamMsg, MockExamUi};
use crate::theme::palette_of;
use crate::view::{home_hero, kit};

/// Draws the time left for the exam, with a warning line when two or ten minutes are left.
pub(in crate::view::mock_exam_view) fn timer_line(
    ui: &mut egui::Ui,
    limit_sec: u32,
    elapsed_sec: u32,
) {
    let pal = palette_of(ui);
    let left = limit_sec.saturating_sub(elapsed_sec);
    ui.label(RichText::new(format!("Time left {}", mmss(left * 1000))).strong());
    match timer_status(limit_sec, elapsed_sec) {
        TimerStatus::TwoMinutesLeft => {
            ui.colored_label(pal.danger, "Two minutes left");
        }
        TimerStatus::TenMinutesLeft => {
            ui.colored_label(pal.danger, "Ten minutes left");
        }
        TimerStatus::Running { .. } | TimerStatus::Expired => {}
    }
}

/// Draw the active mock exam answering form across all 6 item formats.
pub fn draw(
    ui: &mut egui::Ui,
    g: &studyfrog_service::exam_gen::Generated,
    m: &MockExamUi,
    out: &mut Vec<Msg>,
) {
    // The timer and the finish button sit together above the questions, so the exam can be submitted without
    // scrolling past every question (the redesign cards made the form taller than a 1000 by 720 window).
    ui.horizontal_wrapped(|ui| {
        if m.locked {
            ui.weak("Submitted. Your answers are locked until the result is shown.");
        } else {
            timer_line(ui, g.exam.time_limit_min * 60, m.elapsed_sec);
            finish_button(ui, out);
        }
    });
    ui.add_enabled_ui(!m.locked, |ui| {
        for (i, q) in all_questions(&g.exam).into_iter().enumerate() {
            ui.add_space(6.0);
            home_hero::card(ui, |ui| {
                ui.set_width(ui.available_width());
                question(ui, i, q, m.answers.get(i), out);
            });
        }
    });
}

/// Draws the Finish and grade button, which sends the finish message.
pub(in crate::view::mock_exam_view) fn finish_button(ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if kit::primary_button(ui, "Finish and grade")
        .on_hover_text(
            "Grades every answer and shows the grade with the review. The exam also ends when the time runs out.",
        )
        .clicked()
    {
        out.push(Msg::MockExam(MockExamMsg::Finish));
    }
}

/// One question's heading and its answer control, chosen by the item's format.
fn question(
    ui: &mut egui::Ui,
    i: usize,
    q: &ExamQuestion,
    ans: Option<&ExamAnswer>,
    out: &mut Vec<Msg>,
) {
    let pal = palette_of(ui);
    ui.horizontal_wrapped(|ui| {
        kit::pill(ui, format_label(q.format), pal.accent);
        ui.label(format!("{}. ({} points, {})", i + 1, q.points.0, q.topic));
    });
    match q.format {
        ExamItemFormat::OpenQuestion
        | ExamItemFormat::Calculation
        | ExamItemFormat::CaseScenario => draw_text(ui, i, q, ans, out),
        ExamItemFormat::FillInGaps => draw_gaps(ui, i, q, ans, out),
        ExamItemFormat::SingleSelect => draw_single(ui, i, q, ans, out),
        ExamItemFormat::MultipleSelect => draw_multiple(ui, i, q, ans, out),
    }
}

/// Draws the free-text answer field of a question, sending each change.
pub(in crate::view::mock_exam_view) fn draw_text(
    ui: &mut egui::Ui,
    q_idx: usize,
    q: &ExamQuestion,
    ans: Option<&ExamAnswer>,
    out: &mut Vec<Msg>,
) {
    ui.label(&q.prompt);
    let mut text = match ans {
        Some(ExamAnswer::Text(s)) => s.clone(),
        _ => String::new(),
    };
    let field = ui.add(
        TextEdit::multiline(&mut text)
            .desired_rows(3)
            .desired_width(f32::INFINITY),
    );
    let label = format!("Answer {}: {}", q_idx + 1, format_label(q.format));
    field.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, &label));
    if field.changed() {
        out.push(Msg::MockExam(MockExamMsg::AnswerText(q_idx, text)));
    }
}
