use super::*;

/// The height of the heading's gradient panel, in points.
pub(in super::super) const HEADER_HEIGHT: f32 = 64.0;

/// Heading, the result banner, the review and the diary prompt.
pub fn draw(state: &State, run: &RunView, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    crate::view::summary::shortcuts(run, ui, out);
    egui::ScrollArea::vertical()
        .id_salt("exam-result-scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let stopped = run.session.run.state == RunState::Aborted;
            headline(stopped, ui, out);
            banner(run, stopped, ui);
            ui.weak("An exam never changes your review schedule.");
            ui.add_space(4.0);
            kit::section(ui, "Review");
            for item in exam_items(&run.session.queue) {
                item_card(run, item, ui);
            }
            ui.add_space(4.0);
            crate::view::run_diary_prompt::draw(state, run, ui, out);
        });
}

/// The heading on the gradient panel, with the Back button beside it.
pub(in super::super) fn headline(stopped: bool, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    gradient_panel::panel(ui, HEADER_HEIGHT, |ui, s| {
        ui.horizontal(|ui| {
            let title = if stopped {
                "Exam stopped"
            } else {
                "Exam finished"
            };
            ui.label(
                RichText::new(title)
                    .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                    .strong()
                    .color(s.gradient_text),
            );
            ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
                if kit::primary_button(ui, "Back to setup")
                    .on_hover_text("Goes back to the setup of the run.")
                    .clicked()
                {
                    out.push(Msg::Rehearsal(MsgRehearsal::LeaveRun));
                }
            });
        });
    });
}

/// Draws the result card of a finished exam run, or of one that was stopped early.
pub(in super::super) fn banner(run: &RunView, stopped: bool, ui: &mut egui::Ui) {
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if stopped {
            ui.label("You stopped the exam, so it is not graded. Your answers are kept in the run's history.");
        } else if let Some(r) = &run.exam.result {
            result_banner(r, ui);
        } else if let Some(e) = &run.exam.error {
            ui.label(format!("The exam could not be graded: {e}"));
        } else {
            let given = answers(run).len();
            let scored = run.scores.len() + run.exam.unscored.len();
            ui.label(
                RichText::new("Grading…")
                    .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                    .strong(),
            );
            ui.weak(format!("{scored} of {given} answers compared"));
        }
    });
}

/// Draws the banner that states the exam result, its score and its pass or fail verdict.
pub(in super::super) fn result_banner(r: &ExamResult, ui: &mut egui::Ui) {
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
            ("Passed", p.success)
        } else {
            ("Not passed", p.danger)
        };
        kit::pill(ui, text, color);
    });
    ui.label(grade_words(r.grade));
    ui.weak(format!(
        "{} of {} items answered  ·  60 % needed to pass  ·  compared by {}",
        r.answered,
        r.items,
        short_engine(&r.engine)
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

/// Draws the review card of one exam item with its score pill.
pub(in super::super) fn item_card(run: &RunView, item: Uid, ui: &mut egui::Ui) {
    let p = palette_of(ui);
    let content = run.content.get(&item);
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        let title = content.map_or("(not loaded)", |c| c.title.as_str());
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(title).strong());
            score_pill(run, item, ui);
        });
        match answer_of(run, item) {
            Some(answer) => ui.label(format!("Your answer: {answer}")),
            None => ui.colored_label(p.danger, "Not answered (counts 0)"),
        };
        if let Some(c) = content {
            ui.label(RichText::new(format!("Reference: {}", c.answer)).color(p.accent));
        }
    });
}
