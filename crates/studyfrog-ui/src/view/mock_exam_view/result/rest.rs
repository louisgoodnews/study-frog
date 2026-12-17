use super::*;

/// Draws the score breakdowns of the exam by format and by topic.
pub(in crate::view::mock_exam_view::result) fn draw_breakdowns(
    ui: &mut egui::Ui,
    graded: &[Graded],
    pass_mark: f32,
) {
    ui.add_space(8.0);
    let by_format: Vec<(String, u32, u32)> = breakdown_by_format(graded)
        .into_iter()
        .map(|(fmt, earned, possible)| (format_label(fmt).to_owned(), earned, possible))
        .collect();
    breakdown_card(ui, "By format", &by_format, pass_mark);
    let by_topic: Vec<(String, u32, u32)> = breakdown(graded);
    breakdown_card(ui, "By topic", &by_topic, pass_mark);
}

/// One card with a row per format or topic: its points, and its share in the colour of pass or fail.
pub(in crate::view::mock_exam_view::result) fn breakdown_card(
    ui: &mut egui::Ui,
    title: &str,
    rows: &[(String, u32, u32)],
    pass_mark: f32,
) {
    let pal = palette_of(ui);
    kit::group(ui, title, |ui| {
        for (name, earned, possible) in rows {
            let share = if *possible == 0 {
                0.0
            } else {
                *earned as f32 / *possible as f32
            };
            let c = if share * 100.0 >= pass_mark {
                pal.success
            } else {
                pal.danger
            };
            ui.horizontal(|ui| {
                ui.label(format!("{name}: {earned} / {possible}"));
                ui.colored_label(c, format!("{:.0} %", share * 100.0));
            });
        }
    });
}

/// Draws the review card of one graded question.
pub(in crate::view::mock_exam_view::result) fn draw_question_review(
    ui: &mut egui::Ui,
    i: usize,
    g: &Graded,
) {
    ui.add_space(6.0);
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        question_review(ui, i, g);
    });
}

/// Draws the review of one graded question: its score, the answer given, the expected answer and the points made.
pub(in crate::view::mock_exam_view::result) fn question_review(
    ui: &mut egui::Ui,
    i: usize,
    g: &Graded,
) {
    let pal = palette_of(ui);
    let score = if g.counted {
        format!("{} / {} points", g.earned, g.possible)
    } else {
        "not counted".to_owned()
    };
    ui.horizontal_wrapped(|ui| {
        kit::pill(ui, format_label(g.format), pal.accent);
        kit::pill(ui, engine_badge(g.engine), pal.text_weak);
        ui.label(RichText::new(format!("{}. ({score}, {}) {}", i + 1, g.topic, g.prompt)).strong());
    });
    ui.label(format!(
        "Your answer: {}",
        if g.answer.trim().is_empty() {
            "(none)"
        } else {
            g.answer.trim()
        }
    ));
    ui.label(format!("Expected answer: {}", g.sample_answer));
    if let Some(caveat) = g.caveat.as_deref().filter(|c| *c != KEYWORD_CAVEAT) {
        ui.weak(caveat);
    }
    for (point, met) in &g.points_made {
        ui.horizontal_wrapped(|ui| {
            let (word, c) = match met {
                Some(true) => ("Made", pal.success),
                Some(false) => ("Missing", pal.danger),
                None => ("Not checked by word overlap", pal.text_weak),
            };
            kit::pill(ui, word, c);
            ui.label(point);
        });
    }
}
