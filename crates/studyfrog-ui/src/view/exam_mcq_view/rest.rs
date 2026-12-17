use super::*;

/// Draws the submit button before the answer is revealed, and the feedback and next actions after it.
pub(in crate::view::exam_mcq_view) fn render_actions(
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
            let btn = egui::Button::new(RichText::new("Submit answer").color(col).strong())
                .fill(fill)
                .min_size(Vec2::new(140.0, 36.0));
            if ui
                .add_enabled(ready, btn)
                .on_hover_text("Submits your answer to this question.")
                .clicked()
            {
                mcq_submit_or_next(state);
            }
            if !ready {
                ui.weak("Select a choice to submit");
            }
        });
    } else {
        ui.horizontal(|ui| {
            let correct = state.selected_choice == Some(q.correct_index);
            let (fb, col) = if correct {
                ("Correct!", p.success)
            } else {
                ("Incorrect", p.danger)
            };
            kit::pill(ui, fb, col);
            let btn = egui::Button::new(RichText::new("Next question").color(p.on_accent).strong())
                .fill(p.accent)
                .min_size(Vec2::new(140.0, 36.0));
            if ui
                .add(btn)
                .on_hover_text("Goes to the next question.")
                .clicked()
            {
                mcq_submit_or_next(state);
            }
        });
    }
}

/// Draws the exam report with the score, whether it passed, and a button to restart the exam.
pub(in crate::view::exam_mcq_view) fn render_report(
    ui: &mut egui::Ui,
    state: &mut McqState,
    p: &Palette,
) {
    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let heading_size = crate::typo::size(ui, crate::typo::Tier::Heading);
        ui.label(
            RichText::new("Exam Report")
                .size(heading_size)
                .strong()
                .color(p.text),
        );
        ui.add_space(8.0);
        if state.total_answered > 0 {
            let pct = (state.score as f32 / state.total_answered as f32) * 100.0;
            let passed = pct >= 60.0;
            ui.horizontal(|ui| {
                let txt = format!(
                    "Score: {} / {} ({:.1} %)",
                    state.score, state.total_answered, pct
                );
                ui.label(RichText::new(txt).strong().color(p.text));
                let (badge, color) = if passed {
                    ("Passed", p.success)
                } else {
                    ("Not passed", p.danger)
                };
                kit::pill(ui, badge, color);
            });
            ui.add_space(12.0);
            let btn = egui::Button::new(RichText::new("Restart Exam").color(p.on_accent).strong())
                .fill(p.accent)
                .min_size(Vec2::new(140.0, 36.0));
            if ui
                .add(btn)
                .on_hover_text("Starts the exam again from the beginning.")
                .clicked()
            {
                *state = new_mcq_state();
            }
        } else {
            ui.weak("No questions active.");
        }
    });
}
