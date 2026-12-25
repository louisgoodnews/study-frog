use super::*;
use crate::view::games::ui_text;

/// Draws the score pill of one exam item, coloured by how many points it earned.
pub(in super::super) fn score_pill(run: &RunView, item: Uid, ui: &mut egui::Ui) {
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
        kit::pill(ui, &ui_text("games-exam-unscored"), p.danger);
    } else if answer_of(run, item).is_some() {
        kit::pill(ui, &ui_text("games-exam-comparing"), p.text_weak);
    }
}
