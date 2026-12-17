use super::*;

/// Draws the banner that states the exam result, its score and its pass or fail verdict.
pub(in crate::view::exam_result) fn result_banner(r: &ExamResult, ui: &mut egui::Ui) {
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
pub(in crate::view::exam_result) fn short_engine(engine: &str) -> &str {
    let second = engine.match_indices(" (").nth(1).map(|(i, _)| i);
    match (engine.is_empty(), second) {
        (true, _) => "-",
        (false, Some(i)) => &engine[..i],
        (false, None) => engine,
    }
}

/// Draws the review card of one exam item with its score pill.
pub(in crate::view::exam_result) fn item_card(run: &RunView, item: Uid, ui: &mut egui::Ui) {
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

/// Draws the score pill of one exam item, coloured by how many points it earned.
pub(in crate::view::exam_result) fn score_pill(run: &RunView, item: Uid, ui: &mut egui::Ui) {
    let p = palette_of(ui);
    if let Some(s) = run.scores.get(&item) {
        let pct = (s.score.value * 100.0).round();
        let colour = crate::view::summary::verdict_color(&p, s.score.verdict);
        kit::pill(
            ui,
            &format!("{pct:.0} % ({})", verdict_label(s.score.verdict)),
            colour,
        );
    } else if run.exam.unscored.contains(&item) {
        kit::pill(ui, "could not be compared (0 %)", p.danger);
    } else if answer_of(run, item).is_some() {
        kit::pill(ui, "comparing…", p.text_weak);
    }
}
