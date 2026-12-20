//! The hint of the item on screen during a run (STORY-0326): a collapsible that starts closed. Opening it sends the
//! hint action, which the engine records once per item step; the rating buttons then say what will be saved.

use std::sync::Arc;

use eframe::egui;
use studyfrog_core::event::EventKind;
use studyfrog_core::review::{Rating, after_hint};
use studyfrog_core::uid::Uid;
use studyfrog_md::blocks::{Block, parse_blocks};
use studyfrog_rehearsal::hint_step::rated_step_hinted;
use studyfrog_rehearsal::input::Action;
use studyfrog_rehearsal::session::current_item;

use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::run_state::RunView;
use crate::view::preview::draw_blocks;

use super::controls::act;

/// The hint text with its parsed Markdown, kept in the egui memory so it is parsed once per item.
type Cached = Arc<(String, Vec<Block>)>;

/// True when the item on screen has a hint, is still awaiting its answer, and the run is not an exam.
pub(super) fn offered(run: &RunView) -> bool {
    if crate::exam_ui::is_exam(run) || !crate::run_update::awaiting_reveal(run) {
        return false;
    }
    current_item(&run.session)
        .and_then(|uid| run.content.get(&uid))
        .is_some_and(|c| !c.hint.trim().is_empty())
}

/// The collapsible hint under the prompt, closed at the start of each item.
pub(super) fn collapsible(run: &RunView, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(uid) = current_item(&run.session) else {
        return;
    };
    let Some(content) = run.content.get(&uid) else {
        return;
    };
    let response = egui::CollapsingHeader::new(label(lang, "hint-toggle").into_owned())
        .id_salt(("rehearsal-hint", uid))
        .default_open(false)
        .show(ui, |ui| {
            let cached = cached_blocks(ui, uid, &content.hint);
            draw_blocks(ui, &cached.1, out);
        });
    // The first opening in this step is the hint event; the engine ignores any later one.
    if response.header_response.clicked() && !run.session.hint_open {
        act(out, Action::OpenHint);
    }
}

/// The parsed hint of `uid`, from the egui memory when the text has not changed.
fn cached_blocks(ui: &egui::Ui, uid: Uid, text: &str) -> Cached {
    let key = egui::Id::unique(("rehearsal-hint-blocks", uid));
    if let Some(hit) = ui
        .data(|d| d.get_temp::<Cached>(key))
        .filter(|c| c.0 == text)
    {
        return hit;
    }
    let fresh: Cached = Arc::new((text.to_owned(), parse_blocks(text)));
    ui.data_mut(|d| d.insert_temp(key, fresh.clone()));
    fresh
}

/// The line above a rating button while the hint is open: the rating that will be saved, when it is not the
/// one pressed. Again saves as Again, so it has no line (DEC-0056).
pub(super) fn saved_line(run: &RunView, lang: &LangState, rating: Rating) -> Option<String> {
    if !run.session.hint_open {
        return None;
    }
    let saved = after_hint(rating);
    if saved == rating {
        return None;
    }
    let word = rating_word(lang, saved);
    Some(label_args(lang, "hint-saved-as", &[("rating", word.as_str())]))
}

/// Whether the hint of `item` was opened at some point in the run. Used only for an item never rated, where no
/// rating was lowered; a rated item asks `rated_step_hinted`, since an earlier step's hint lowers nothing.
pub(crate) fn hint_opened(run: &RunView, item: Uid) -> bool {
    run.events
        .iter()
        .any(|e| e.item == Some(item) && e.kind == EventKind::HintOpened)
}

/// The rating the review's "Change the rating" action expects to find saved: the one pressed, one step lower when
/// the hint was opened in the step of that rating (DEC-0056), since that is what the engine wrote (DEC-0098).
pub(crate) fn saved_rating(run: &RunView, item: Uid, pressed: Rating) -> Rating {
    if rated_step_hinted(&run.events, item) {
        after_hint(pressed)
    } else {
        pressed
    }
}

/// The note under a suggested change for an item whose hint was opened: the rating is saved as chosen, and the
/// lowering applies only to the rating pressed during rehearsal (DEC-0098).
pub(crate) fn changed_note(run: &RunView, lang: &LangState, item: Uid) -> Option<String> {
    rated_step_hinted(&run.events, item).then(|| label(lang, "hint-changed-note").into_owned())
}

/// The line for an item whose hint was opened in the run: the rating pressed and the one saved, or only that the
/// hint was opened when the item was never rated (STORY-0326 criterion 9).
pub(crate) fn review_line(
    run: &RunView,
    lang: &LangState,
    item: Uid,
    rated: Option<Rating>,
) -> Option<String> {
    let Some(pressed) = rated else {
        return hint_opened(run, item).then(|| label(lang, "hint-opened").into_owned());
    };
    if !rated_step_hinted(&run.events, item) {
        return None;
    }
    let (pressed_word, saved_word) = (
        rating_word(lang, pressed),
        rating_word(lang, after_hint(pressed)),
    );
    Some(label_args(
        lang,
        "hint-review",
        &[
            ("pressed", pressed_word.as_str()),
            ("saved", saved_word.as_str()),
        ],
    ))
}

/// The name of a rating in the current language.
pub(crate) fn rating_word(lang: &LangState, rating: Rating) -> String {
    let key = match rating {
        Rating::Again => "rating-again",
        Rating::Hard => "rating-hard",
        Rating::Good => "rating-good",
        Rating::Easy => "rating-easy",
    };
    label(lang, key).into_owned()
}
