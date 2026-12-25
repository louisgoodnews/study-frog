use super::*;
use crate::view::help::{tr, tr_args};

/// One card with a row per format or topic: its points, and its share in the colour of pass or fail.
pub(in super::super) fn breakdown_card(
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
                ui.label(tr_args(
                    "ui-modals-mock-breakdown-row",
                    &[
                        ("name", name),
                        ("earned", &earned.to_string()),
                        ("possible", &possible.to_string()),
                    ],
                ));
                let pct = format!("{:.0}", share * 100.0);
                ui.colored_label(c, tr_args("ui-modals-mock-breakdown-pct", &[("pct", &pct)]));
            });
        }
    });
}

/// Draws the review card of one graded question.
pub(in super::super) fn draw_question_review(ui: &mut egui::Ui, i: usize, g: &Graded) {
    ui.add_space(6.0);
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        question_review(ui, i, g);
    });
}

/// Draws the review of one graded question: its score, the answer given, the expected answer and the points made.
pub(in super::super) fn question_review(ui: &mut egui::Ui, i: usize, g: &Graded) {
    let pal = palette_of(ui);
    let score = if g.counted {
        tr_args(
            "ui-modals-mock-score-points",
            &[
                ("earned", &g.earned.to_string()),
                ("possible", &g.possible.to_string()),
            ],
        )
    } else {
        tr("ui-modals-mock-not-counted")
    };
    ui.horizontal_wrapped(|ui| {
        kit::pill(ui, format_label(g.format), pal.accent);
        kit::pill(ui, engine_badge(g.engine), pal.text_weak);
        let head = tr_args(
            "ui-modals-mock-question-head",
            &[
                ("num", &(i + 1).to_string()),
                ("score", &score),
                ("topic", &g.topic),
                ("prompt", &g.prompt),
            ],
        );
        ui.label(RichText::new(head).strong());
    });
    let none = tr("ui-modals-mock-answer-none");
    let answer = if g.answer.trim().is_empty() {
        none.as_str()
    } else {
        g.answer.trim()
    };
    ui.label(tr_args("ui-modals-mock-your-answer", &[("answer", answer)]));
    ui.label(tr_args(
        "ui-modals-mock-expected-answer",
        &[("answer", &g.sample_answer)],
    ));
    if let Some(caveat) = g.caveat.as_deref().filter(|c| *c != KEYWORD_CAVEAT) {
        ui.weak(caveat);
    }
    for (point, met) in &g.points_made {
        ui.horizontal_wrapped(|ui| {
            let (word, c) = match met {
                Some(true) => (tr("ui-modals-mock-point-made"), pal.success),
                Some(false) => (tr("ui-modals-mock-point-missing"), pal.danger),
                None => (tr("ui-misc-case-not-checked"), pal.text_weak),
            };
            kit::pill(ui, &word, c);
            ui.label(point);
        });
    }
}
