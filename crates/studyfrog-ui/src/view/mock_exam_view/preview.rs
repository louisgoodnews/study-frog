//! The mock exam before it starts: the summary, the questions by section, and the reference answers when shown
//! (STORY-0186, STORY-0241). The same text and the same buttons as before, on redesign cards.

#[path = "preview_actions.rs"]
mod actions;

use eframe::egui::{self, RichText};
use studyfrog_rehearsal::exam_answer::choice_tag;
use studyfrog_rehearsal::exam_format::{ExamItemFormat, format_label, resolved_mix_total};
use studyfrog_rehearsal::mock_exam::ExamQuestion;
use studyfrog_service::exam_gen::Generated;

use crate::msg::Msg;
use crate::setup::mock_exam::MockExamUi;
use crate::theme::palette_of;
use crate::view::games::ui_text_args;
use crate::view::{home_hero, kit};
pub(in crate::view::mock_exam_view) use actions::buttons;
use actions::reference_answers;

/// Draw the exam before it starts: the summary, the buttons that start, save or show the answers, then the
/// questions. The buttons sit above the questions so Start stays in view on a short window.
pub(in crate::view::mock_exam_view) fn draw(
    ui: &mut egui::Ui,
    g: &Generated,
    m: &MockExamUi,
    out: &mut Vec<Msg>,
) {
    summary(ui, g, m);
    ui.add_space(8.0);
    buttons(ui, m, out);
    if let Some(path) = &m.saved {
        ui.weak(ui_text_args("games-mock-saved-as", &[("path", path)]));
    }
    let mut n = 0;
    for section in &g.exam.sections {
        ui.add_space(6.0);
        home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(&section.name).strong());
            for q in &section.questions {
                n += 1;
                question(ui, n, q);
            }
        });
    }
    ui.add_space(8.0);
    if m.show_answers {
        reference_answers(ui, g);
    }
}

/// The counts and the warnings above the questions.
fn summary(ui: &mut egui::Ui, g: &Generated, m: &MockExamUi) {
    let wanted_total = resolved_mix_total(&m.format_mix);
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let qs = g.keys.len().to_string();
        let mins = g.exam.time_limit_min.to_string();
        let pts = studyfrog_rehearsal::mock_exam::total_points(&g.exam).to_string();
        let model = g.from_model.to_string();
        let tmpl = g.from_templates.to_string();
        ui.label(ui_text_args(
            "games-mock-summary",
            &[
                ("questions", &qs),
                ("minutes", &mins),
                ("points", &pts),
                ("model", &model),
                ("templates", &tmpl),
            ],
        ));
        if g.keys.len() < wanted_total {
            let wanted = wanted_total.to_string();
            ui.weak(ui_text_args(
                "games-mock-short-notes",
                &[("supplied", &qs), ("wanted", &wanted)],
            ));
        }
        for s in &g.short {
            ui.label(studyfrog_rehearsal::curriculum_build::short_note(s));
        }
        if !g.rejected.is_empty() {
            let cnt = g.rejected.len().to_string();
            ui.weak(ui_text_args("games-mock-rejected", &[("count", &cnt)]));
        }
    });
}

/// One question: its number, points, topic and prompt, with its options when it has them.
fn question(ui: &mut egui::Ui, n: usize, q: &ExamQuestion) {
    let pal = palette_of(ui);
    let num = n.to_string();
    let pts = q.points.0.to_string();
    let meta = ui_text_args(
        "games-mock-q-meta",
        &[("num", &num), ("points", &pts), ("topic", &q.topic)],
    );
    ui.horizontal_wrapped(|ui| {
        kit::pill(ui, format_label(q.format), pal.accent);
        ui.label(format!("{meta} {}", q.prompt));
    });
    options(ui, q);
}

/// Lists the options of a choice question, marked as single or multiple select; other formats list none.
fn options(ui: &mut egui::Ui, q: &ExamQuestion) {
    let mark = match q.format {
        ExamItemFormat::SingleSelect => "( )",
        ExamItemFormat::MultipleSelect => "[ ]",
        _ => return,
    };
    for (idx, opt) in q.options.iter().enumerate() {
        ui.weak(format!("   {mark} {}. {opt}", choice_tag(idx)));
    }
}
