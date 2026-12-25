use eframe::egui::{self, RichText};
use studyfrog_rehearsal::exam_answer::format_expected_text;
use studyfrog_rehearsal::mock_exam::all_questions;
use studyfrog_service::exam_gen::Generated;

use crate::msg::Msg;
use crate::setup::mock_exam::{MockExamMsg, MockExamUi};
use crate::view::games::{ui_text, ui_text_args};
use crate::view::kit;

/// Draws the reference answers of the mock exam with the points each one should make.
pub(super) fn reference_answers(ui: &mut egui::Ui, g: &Generated) {
    let questions = all_questions(&g.exam);
    ui.label(RichText::new(ui_text("games-mock-ref-answers")).strong());
    for (i, k) in g.keys.iter().enumerate() {
        let opts = questions.get(i).map_or(&[][..], |q| q.options.as_slice());
        ui.label(format!("{}. {}", i + 1, format_expected_text(k, opts)));
        let rubric = k.rubric.join("; ");
        ui.weak(ui_text_args(
            "games-mock-points-to-make",
            &[("rubric", &rubric)],
        ));
    }
}

/// Draws the buttons that start the exam, save it as a note and show or hide the reference answers.
pub(in crate::view::mock_exam_view) fn buttons(
    ui: &mut egui::Ui,
    m: &MockExamUi,
    out: &mut Vec<Msg>,
) {
    ui.horizontal(|ui| {
        if kit::primary_button(ui, &ui_text("games-mock-start"))
            .on_hover_text(ui_text("games-mock-start-hint"))
            .clicked()
        {
            out.push(Msg::MockExam(MockExamMsg::Start));
        }
        if kit::quiet_button(ui, &ui_text("games-mock-save"))
            .on_hover_text(ui_text("games-mock-save-hint"))
            .clicked()
        {
            out.push(Msg::MockExam(MockExamMsg::Save));
        }
        let toggle = ui_text(if m.show_answers {
            "games-mock-hide-refs"
        } else {
            "games-mock-show-refs"
        });
        if kit::quiet_button(ui, &toggle)
            .on_hover_text(ui_text("games-mock-toggle-refs-hint"))
            .clicked()
        {
            out.push(Msg::MockExam(MockExamMsg::ToggleAnswers));
        }
    });
}
