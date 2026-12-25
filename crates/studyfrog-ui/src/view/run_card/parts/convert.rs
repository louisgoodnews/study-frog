//! The button that presents the item on screen in the other format during a run (STORY-0329). Shown while the
//! answer is not yet revealed, for a card or a question, and not on a case study or a choice item.

use eframe::egui;
use studyfrog_core::format_fit::FitFormat;
use studyfrog_rehearsal::input::Action;
use studyfrog_rehearsal::session::current_item;

use crate::model::ui_language::{LangState, label};
use crate::msg::Msg;
use crate::run_state::RunView;
use crate::run_update::convert::presented;

use super::super::controls::act;
use super::is_case_item;

/// The button that converts the item on screen: "Make a question" for a card, "Make a card" for a question.
pub(super) fn button(run: &RunView, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(item) = current_item(&run.session) else {
        return;
    };
    if is_case_item(run) || run.choices.contains_key(&item) {
        return;
    }
    let Some(now) = presented(run, item) else {
        return;
    };
    let (key, hint, to) = match now {
        FitFormat::Card => (
            "convert-to-question",
            "convert-to-question-hint",
            FitFormat::Question,
        ),
        FitFormat::Question => ("convert-to-card", "convert-to-card-hint", FitFormat::Card),
    };
    let text = label(lang, key).into_owned();
    if ui
        .button(text)
        .on_hover_text(label(lang, hint).into_owned())
        .clicked()
    {
        act(out, Action::Convert(to));
    }
}
