use super::*;
use crate::model::ui_language::LangState;
use crate::view::games::{lang_text as lt, lang_text_args as lta};

/// Draws the review card of one exam item with its score pill.
pub(in crate::view::exam_result) fn item_card(
    lang: &LangState,
    run: &RunView,
    item: Uid,
    ui: &mut egui::Ui,
) {
    let p = palette_of(ui);
    let content = run.content.get(&item);
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        let fallback = lt(lang, "games-exam-not-loaded");
        let title = content.map_or(fallback.as_str(), |c| c.title.as_str());
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(title).strong());
            score_pill(run, item, ui);
        });
        match answer_of(run, item) {
            Some(answer) => ui.label(lta(lang, "games-exam-your-answer", &[("answer", answer)])),
            None => ui.colored_label(p.danger, lt(lang, "games-exam-not-answered")),
        };
        if let Some(c) = content {
            ui.label(
                RichText::new(lta(lang, "games-exam-reference", &[("answer", &c.answer)]))
                    .color(p.accent),
            );
        }
    });
}
