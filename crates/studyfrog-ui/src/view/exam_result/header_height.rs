#[path = "item_card.rs"]
mod item_card;

use super::*;
use crate::model::ui_language::LangState;
use crate::view::games::{lang_text as lt, lang_text_args as lta};
use item_card::item_card as item_card_view;

/// The height of the heading's gradient panel, in points.
pub(in super::super) const HEADER_HEIGHT: f32 = 64.0;

/// Heading, the result banner, the review and the diary prompt.
pub fn draw(state: &State, run: &RunView, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    crate::view::summary::shortcuts(run, ui, out);
    egui::ScrollArea::vertical()
        .id_salt("exam-result-scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let stopped = run.session.run.state == RunState::Aborted;
            headline(lang, stopped, ui, out);
            banner(lang, run, stopped, ui);
            ui.weak(lt(lang, "setup-exam-schedule"));
            ui.add_space(4.0);
            kit::section(ui, &lt(lang, "games-review"));
            for item in exam_items(&run.session.queue) {
                item_card_view(lang, run, item, ui);
            }
            ui.add_space(4.0);
            crate::view::run_diary_prompt::draw(state, run, ui, out);
        });
}

/// The heading on the gradient panel, with the Back button beside it.
pub(in super::super) fn headline(
    lang: &LangState,
    stopped: bool,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    gradient_panel::panel(ui, HEADER_HEIGHT, |ui, s| {
        ui.horizontal(|ui| {
            let title = if stopped {
                lt(lang, "games-exam-stopped")
            } else {
                lt(lang, "games-exam-finished")
            };
            ui.label(
                RichText::new(title)
                    .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                    .strong()
                    .color(s.gradient_text),
            );
            ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
                if kit::primary_button(ui, &lt(lang, "games-back-to-setup"))
                    .on_hover_text(lt(lang, "games-exam-back-hint"))
                    .clicked()
                {
                    out.push(Msg::Rehearsal(MsgRehearsal::LeaveRun));
                }
            });
        });
    });
}

/// Draws the result card of a finished exam run, or of one that was stopped early.
pub(in super::super) fn banner(lang: &LangState, run: &RunView, stopped: bool, ui: &mut egui::Ui) {
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if stopped {
            ui.label(lt(lang, "games-exam-stopped-note"));
        } else if let Some(r) = &run.exam.result {
            result_banner(lang, r, ui);
        } else if let Some(e) = &run.exam.error {
            ui.label(lta(lang, "games-exam-grade-error", &[("error", e)]));
        } else {
            let given = answers(run).len().to_string();
            let scored = (run.scores.len() + run.exam.unscored.len()).to_string();
            ui.label(
                RichText::new(lt(lang, "games-exam-grading"))
                    .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                    .strong(),
            );
            ui.weak(lta(
                lang,
                "games-exam-compared",
                &[("scored", &scored), ("given", &given)],
            ));
        }
    });
}

/// Draws the banner that states the exam result, its score and its pass or fail verdict.
pub(in super::super) fn result_banner(lang: &LangState, r: &ExamResult, ui: &mut egui::Ui) {
    let p = palette_of(ui);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("{:.1} %", r.percent))
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong(),
        );
        ui.add_space(16.0);
        ui.label(
            RichText::new(grade_badge(r.grade))
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong()
                .color(if r.passed { p.success } else { p.danger }),
        );
        ui.add_space(16.0);
        let (text, color) = if r.passed {
            (lt(lang, "games-passed"), p.success)
        } else {
            (lt(lang, "games-not-passed"), p.danger)
        };
        kit::pill(ui, &text, color);
    });
    ui.label(grade_words(r.grade));
    let answered = r.answered.to_string();
    let items = r.items.to_string();
    let engine = short_engine(&r.engine);
    ui.weak(lta(
        lang,
        "games-exam-summary-line",
        &[
            ("answered", &answered),
            ("items", &items),
            ("engine", engine),
        ],
    ));
}

/// The runtime's name without the reason a fallback was taken (that reason is in the log and the notice).
pub(in super::super) fn short_engine(engine: &str) -> &str {
    let second = engine.match_indices(" (").nth(1).map(|(i, _)| i);
    match (engine.is_empty(), second) {
        (true, _) => "-",
        (false, Some(i)) => &engine[..i],
        (false, None) => engine,
    }
}
