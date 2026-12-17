//! The graded exam (STORY-0187, STORY-0207): totals, format/topic breakdowns, explicit multi-select rule,
//! and per-question review across all 6 item formats.
mod rest;
use rest::*;

use eframe::egui::{self, RichText};
use studyfrog_agent::rubric_eval::KEYWORD_CAVEAT;
use studyfrog_rehearsal::exam_answer::MULTI_SELECT_RULE;
use studyfrog_rehearsal::exam_format::{ExamItemFormat, format_label};
use studyfrog_rehearsal::grade::{grade_label, is_passing};

use crate::msg::Msg;
use crate::setup::mock_exam::MockExamMsg;
use crate::setup::mock_exam::grading::{
    Graded, GradingEngine, breakdown, breakdown_by_format, total,
};
use crate::theme::palette_of;
use crate::view::{home_hero, kit};

/// Summary sentence describing which grading engines scored the exam.
pub fn engine_line(graded: &[Graded]) -> String {
    if graded.is_empty() {
        return String::new();
    }
    let objective = graded
        .iter()
        .filter(|g| g.engine == GradingEngine::Objective)
        .count();
    let model = graded
        .iter()
        .filter(|g| g.engine == GradingEngine::Model)
        .count();
    let overlap = graded
        .iter()
        .filter(|g| g.engine == GradingEngine::WordOverlap)
        .count();
    let mut parts = Vec::new();
    if objective > 0 {
        parts.push(format!("{objective} objective"));
    }
    if model > 0 {
        parts.push(format!("{model} by local model"));
    }
    if overlap > 0 {
        parts.push(format!(
            "{overlap} by word overlap (no local model selected, so phrasing differences can be marked missing)"
        ));
    }
    format!("Graded: {}.", parts.join("; "))
}

/// Draws the pass mark field as a percentage and sends the change.
pub(in crate::view::mock_exam_view) fn pass_mark_line(
    ui: &mut egui::Ui,
    pass_mark: f32,
    out: &mut Vec<Msg>,
) {
    let mut pct = pass_mark;
    ui.horizontal(|ui| {
        ui.label("Pass mark");
        let field = ui
            .add(
                egui::DragValue::new(&mut pct)
                    .range(1.0..=100.0)
                    .speed(1.0)
                    .max_decimals(0)
                    .suffix(" %"),
            )
            .on_hover_text("The share of the points needed to pass. Below it the grade is 5.0.");
        if field.changed() {
            out.push(Msg::MockExam(MockExamMsg::SetPassMark(pct)));
        }
    });
}

/// Returns the label of the grading engine that graded an answer: Objective, Local model or Word overlap.
pub(in crate::view::mock_exam_view) fn engine_badge(engine: GradingEngine) -> &'static str {
    match engine {
        GradingEngine::Objective => "Objective",
        GradingEngine::Model => "Local model",
        GradingEngine::WordOverlap => "Word overlap",
    }
}

/// Draw the result of a graded exam at its pass mark.
pub(in crate::view::mock_exam_view) fn draw(
    ui: &mut egui::Ui,
    graded: &[Graded],
    pass_mark: f32,
    out: &mut Vec<Msg>,
) {
    let pal = palette_of(ui);
    let t = total(graded, pass_mark);
    let pct = t.percent.unwrap_or(0.0);
    let (verdict, color) = if is_passing(t.grade) {
        ("Passed", pal.success)
    } else {
        ("Not passed", pal.danger)
    };
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        pass_mark_line(ui, pass_mark, out);
        ui.label(
            RichText::new(format!(
                "{} / {} points · {:.0} % · Grade {} ({})",
                t.earned,
                t.possible,
                pct,
                grade_label(t.grade),
                t.word
            ))
            .strong(),
        );
        ui.colored_label(color, verdict);
        ui.weak(engine_line(graded));
        if graded
            .iter()
            .any(|g| g.format == ExamItemFormat::MultipleSelect)
        {
            ui.weak(MULTI_SELECT_RULE);
        }
        let left_out = graded.iter().filter(|g| !g.counted).count();
        if left_out > 0 {
            ui.weak(format!(
                "{left_out} question(s) not counted: no rubric point of them could be checked by word overlap."
            ));
        }
    });
    draw_breakdowns(ui, graded, pass_mark);
    ui.add_space(8.0);
    ui.label(RichText::new("Review").strong());
    for (i, g) in graded.iter().enumerate() {
        draw_question_review(ui, i, g);
    }
}
