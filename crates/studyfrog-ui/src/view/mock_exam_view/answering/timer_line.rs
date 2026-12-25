use super::*;
use crate::view::games::{ui_text, ui_text_args};

/// Draws the time left for the exam, with a warning line when two or ten minutes are left.
pub(in super::super) fn timer_line(ui: &mut egui::Ui, limit_sec: u32, elapsed_sec: u32) {
    let pal = palette_of(ui);
    let left = limit_sec.saturating_sub(elapsed_sec);
    ui.label(
        RichText::new(ui_text_args(
            "games-mock-time-left",
            &[("time", &mmss(left * 1000))],
        ))
        .strong(),
    );
    match timer_status(limit_sec, elapsed_sec) {
        TimerStatus::TwoMinutesLeft => {
            ui.colored_label(pal.danger, ui_text("games-mock-two-min"));
        }
        TimerStatus::TenMinutesLeft => {
            ui.colored_label(pal.danger, ui_text("games-mock-ten-min"));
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
            ui.weak(ui_text("games-mock-locked"));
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
pub(in super::super) fn finish_button(ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if kit::primary_button(ui, &ui_text("games-mock-finish"))
        .on_hover_text(ui_text("games-mock-finish-hint"))
        .clicked()
    {
        out.push(Msg::MockExam(MockExamMsg::Finish));
    }
}

/// One question's heading and its answer control, chosen by the item's format.
pub(in super::super) fn question(
    ui: &mut egui::Ui,
    i: usize,
    q: &ExamQuestion,
    ans: Option<&ExamAnswer>,
    out: &mut Vec<Msg>,
) {
    let pal = palette_of(ui);
    let num = (i + 1).to_string();
    let pts = q.points.0.to_string();
    ui.horizontal_wrapped(|ui| {
        kit::pill(ui, format_label(q.format), pal.accent);
        ui.label(ui_text_args(
            "games-mock-q-meta",
            &[("num", &num), ("points", &pts), ("topic", &q.topic)],
        ));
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
pub(in super::super) fn draw_text(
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
    let q_s = (q_idx + 1).to_string();
    let label = ui_text_args(
        "games-mock-answer-aria",
        &[("q", &q_s), ("format", format_label(q.format))],
    );
    field.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, &label));
    if field.changed() {
        out.push(Msg::MockExam(MockExamMsg::AnswerText(q_idx, text)));
    }
}
