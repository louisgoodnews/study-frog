//! Hover tooltips (STORY-0169): one line on what a control does, and its keyboard shortcut on its own
//! line. Pure text; the widgets attach it with `on_hover_text`.

use std::borrow::Cow;

use studyfrog_core::event::Difficulty;

use crate::view::help::{tr, tr_args};

#[path = "tips_explain.rs"]
mod tips_explain;
use self::tips_explain::{EXPLAIN_KEYS, cached, intern_static};

/// How long the pointer rests on a control before its tooltip shows, in seconds. egui hides a tooltip as soon as
/// the pointer moves on, or the control is clicked, so a tooltip never stays over the control being worked with.
pub const DELAY_SECS: f32 = 0.5;

/// The explanation of the control called `name` (`None` when no tooltip has that name).
pub fn explain_of(name: &str) -> Option<&'static str> {
    EXPLAIN_KEYS
        .iter()
        .find(|(n, _, _)| *n == name)
        .map(|(_, key, _)| intern_static(tr(key)))
}

/// The names of the controls that have a tooltip.
pub fn names() -> Vec<&'static str> {
    EXPLAIN_KEYS.iter().map(|(n, _, _)| *n).collect()
}

/// The tooltip of an icon button: its localized name, and under it what the button does when it is known.
pub fn for_name(name: &str) -> Cow<'static, str> {
    match EXPLAIN_KEYS.iter().position(|(n, _, _)| *n == name) {
        Some(idx) => {
            let (_, explain_key, title_key) = EXPLAIN_KEYS[idx];
            cached(idx, || format!("{}\n{}", tr(title_key), tr(explain_key)))
        }
        None => Cow::Owned(name.to_owned()),
    }
}

/// An explanation with its keyboard shortcut on its own line.
pub fn with_key(explain: &str, key: &str) -> String {
    format!(
        "{explain}\n{}",
        tr_args("ui-tips-shortcut", &[("key", key)])
    )
}

/// Catalogue keys of the four rating tooltips, in button order.
const RATING_KEYS: [&str; 4] = [
    "ui-tips-rating-0",
    "ui-tips-rating-1",
    "ui-tips-rating-2",
    "ui-tips-rating-3",
];
/// The key labels of the four ratings, from 1 for the lowest to 4 for the highest.
const RATING_KEY: [&str; 4] = ["1", "2", "3", "4"];

/// The tooltip of rating button `index` (0 to 3).
pub fn rating(index: usize) -> Cow<'static, str> {
    let base = EXPLAIN_KEYS.len();
    cached(base + index, || {
        with_key(&tr(RATING_KEYS[index]), RATING_KEY[index])
    })
}

/// The tooltip of a difficulty mark.
pub fn mark(difficulty: Difficulty) -> Cow<'static, str> {
    let (offset, key_id, shortcut) = match difficulty {
        Difficulty::Easy => (0, "ui-tips-mark-easy", "E"),
        Difficulty::Medium => (1, "ui-tips-mark-medium", "M"),
        Difficulty::Difficult => (2, "ui-tips-mark-difficult", "D"),
    };
    let base = EXPLAIN_KEYS.len() + 4;
    cached(base + offset, || with_key(&tr(key_id), shortcut))
}

/// The tooltip of the button that shows the answer.
pub fn show_answer() -> Cow<'static, str> {
    cached(EXPLAIN_KEYS.len() + 7, || {
        with_key(&tr("ui-tips-show-answer"), "Space")
    })
}

/// The tooltip of the Comments button in the rehearsal's action tray.
pub fn comments() -> Cow<'static, str> {
    cached(EXPLAIN_KEYS.len() + 8, || {
        with_key(&tr("ui-tips-comments"), "C")
    })
}

/// The tooltip of the button that skips the item.
pub fn skip() -> Cow<'static, str> {
    cached(EXPLAIN_KEYS.len() + 9, || {
        with_key(&tr("ui-tips-skip"), "S")
    })
}
