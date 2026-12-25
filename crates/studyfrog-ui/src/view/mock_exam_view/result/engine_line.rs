use super::*;
use crate::view::games::{ui_text, ui_text_args};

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
        let cnt = objective.to_string();
        parts.push(ui_text_args("games-mock-eng-obj", &[("count", &cnt)]));
    }
    if model > 0 {
        let cnt = model.to_string();
        parts.push(ui_text_args("games-mock-eng-model", &[("count", &cnt)]));
    }
    if overlap > 0 {
        let cnt = overlap.to_string();
        parts.push(ui_text_args("games-mock-eng-overlap", &[("count", &cnt)]));
    }
    ui_text_args("games-mock-graded", &[("parts", &parts.join("; "))])
}

/// Draws the pass mark field as a percentage and sends the change.
pub(in super::super) fn pass_mark_line(ui: &mut egui::Ui, pass_mark: f32, out: &mut Vec<Msg>) {
    let mut pct = pass_mark;
    ui.horizontal(|ui| {
        ui.label(ui_text("games-mock-pass-mark"));
        let field = ui
            .add(
                egui::DragValue::new(&mut pct)
                    .range(1.0..=100.0)
                    .speed(1.0)
                    .max_decimals(0)
                    .suffix(" %"),
            )
            .on_hover_text(ui_text("games-mock-pass-mark-hint"));
        if field.changed() {
            out.push(Msg::MockExam(MockExamMsg::SetPassMark(pct)));
        }
    });
}

/// Returns the label of the grading engine that graded an answer: Objective, Local model or Word overlap.
pub(in super::super) fn engine_badge(engine: GradingEngine) -> &'static str {
    use std::collections::HashSet;
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let text = ui_text(match engine {
        GradingEngine::Objective => "games-mock-badge-obj",
        GradingEngine::Model => "wizard-step-local-model",
        GradingEngine::WordOverlap => "games-mock-badge-overlap",
    });
    let lock = CACHE.get_or_init(|| Mutex::new(HashSet::new()));
    let mut set = lock.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&existing) = set.get(text.as_str()) {
        return existing;
    }
    if set.len() < 256 {
        let leaked: &'static str = Box::leak(text.into_boxed_str());
        set.insert(leaked);
        return leaked;
    }
    ""
}

/// Draw the result of a graded exam at its pass mark.
pub fn draw(ui: &mut egui::Ui, graded: &[Graded], pass_mark: f32, out: &mut Vec<Msg>) {
    let pal = palette_of(ui);
    let t = total(graded, pass_mark);
    let pct = format!("{:.0}", t.percent.unwrap_or(0.0));
    let (verdict, color) = if is_passing(t.grade) {
        (ui_text("games-passed"), pal.success)
    } else {
        (ui_text("games-not-passed"), pal.danger)
    };
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        pass_mark_line(ui, pass_mark, out);
        let earned = t.earned.to_string();
        let possible = t.possible.to_string();
        let grade = grade_label(t.grade);
        ui.label(
            RichText::new(ui_text_args(
                "games-mock-total",
                &[
                    ("earned", &earned),
                    ("possible", &possible),
                    ("pct", &pct),
                    ("grade", &grade),
                    ("word", t.word),
                ],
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
            let cnt = left_out.to_string();
            ui.weak(ui_text_args("games-mock-not-counted", &[("count", &cnt)]));
        }
    });
    draw_breakdowns(ui, graded, pass_mark);
    ui.add_space(8.0);
    ui.label(RichText::new(ui_text("games-review")).strong());
    for (i, g) in graded.iter().enumerate() {
        draw_question_review(ui, i, g);
    }
}

/// Draws the score breakdowns of the exam by format and by topic.
pub(in super::super) fn draw_breakdowns(ui: &mut egui::Ui, graded: &[Graded], pass_mark: f32) {
    ui.add_space(8.0);
    let by_format: Vec<(String, u32, u32)> = breakdown_by_format(graded)
        .into_iter()
        .map(|(fmt, earned, possible)| (format_label(fmt).to_owned(), earned, possible))
        .collect();
    breakdown_card(ui, &ui_text("games-mock-by-format"), &by_format, pass_mark);
    let by_topic: Vec<(String, u32, u32)> = breakdown(graded);
    breakdown_card(ui, &ui_text("games-mock-by-topic"), &by_topic, pass_mark);
}
