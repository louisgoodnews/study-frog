use super::*;
use crate::view::games::{ui_text, ui_text_args};

/// Draws the submit button before the answer is revealed, and the feedback and next actions after it.
pub(in super::super) fn render_actions(
    ui: &mut egui::Ui,
    state: &mut McqState,
    q: &MultipleChoiceQuestion,
    p: &Palette,
) {
    if !state.is_revealed {
        let ready = state.selected_choice.is_some();
        ui.horizontal(|ui| {
            let col = if ready { p.on_accent } else { p.text_weak };
            let fill = if ready { p.accent } else { tint(p.accent, 50) };
            let btn = egui::Button::new(
                RichText::new(ui_text("speech-answer-submit"))
                    .color(col)
                    .strong(),
            )
            .fill(fill)
            .min_size(Vec2::new(140.0, 36.0));
            if ui
                .add_enabled(ready, btn)
                .on_hover_text(ui_text("games-mcq-submit-hint"))
                .clicked()
            {
                mcq_submit_or_next(state);
            }
            if !ready {
                ui.weak(ui_text("games-mcq-select-prompt"));
            }
        });
    } else {
        ui.horizontal(|ui| {
            let correct = state.selected_choice == Some(q.correct_index);
            let (fb, col) = if correct {
                (ui_text("games-mcq-correct"), p.success)
            } else {
                (ui_text("games-mcq-incorrect"), p.danger)
            };
            kit::pill(ui, &fb, col);
            let btn = egui::Button::new(
                RichText::new(ui_text("games-mcq-next"))
                    .color(p.on_accent)
                    .strong(),
            )
            .fill(p.accent)
            .min_size(Vec2::new(140.0, 36.0));
            if ui
                .add(btn)
                .on_hover_text(ui_text("games-mcq-next-hint"))
                .clicked()
            {
                mcq_submit_or_next(state);
            }
        });
    }
}

/// Draws the exam report with the score, whether it passed, and a button to restart the exam.
pub(in super::super) fn render_report(ui: &mut egui::Ui, state: &mut McqState, p: &Palette) {
    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let heading_size = crate::typo::size(ui, crate::typo::Tier::Heading);
        ui.label(
            RichText::new(ui_text("games-mcq-report-title"))
                .size(heading_size)
                .strong()
                .color(p.text),
        );
        ui.add_space(8.0);
        if state.total_answered > 0 {
            let pct = (state.score as f32 / state.total_answered as f32) * 100.0;
            let passed = pct >= 60.0;
            ui.horizontal(|ui| {
                let score_val = format!("{} / {} ({pct:.1} %)", state.score, state.total_answered);
                let txt = ui_text_args("games-score-colon", &[("value", &score_val)]);
                ui.label(RichText::new(txt).strong().color(p.text));
                let (badge, color) = if passed {
                    (ui_text("games-passed"), p.success)
                } else {
                    (ui_text("games-not-passed"), p.danger)
                };
                kit::pill(ui, &badge, color);
            });
            ui.add_space(12.0);
            let btn = egui::Button::new(
                RichText::new(ui_text("games-mcq-restart"))
                    .color(p.on_accent)
                    .strong(),
            )
            .fill(p.accent)
            .min_size(Vec2::new(140.0, 36.0));
            if ui
                .add(btn)
                .on_hover_text(ui_text("games-mcq-restart-hint"))
                .clicked()
            {
                *state = new_mcq_state();
            }
        } else {
            ui.weak(ui_text("games-mcq-no-questions"));
        }
    });
}
