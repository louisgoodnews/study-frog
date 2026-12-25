//! Localised string lookup helpers for the `ui-games` view modules (EPIC-087).

use std::cell::RefCell;

use studyfrog_i18n::{Catalogue, load_embedded, t, t_args};

use crate::model::ui_language::{LangState, label, label_args};
use crate::view::image::placeholder;

thread_local! {
    /// Thread-local English catalogue used when a unit test renders a view outside `view::draw`.
    static EN_FALLBACK: RefCell<Option<Catalogue>> = RefCell::new(load_embedded("en").ok());
}

/// Resolves `key` from `EN_FALLBACK` when no frame catalogue is active.
fn fallback(key: &str, pairs: &[(&str, &str)]) -> String {
    EN_FALLBACK.with(|cell| match cell.borrow().as_ref() {
        Some(cat) if pairs.is_empty() => t(cat, key).into_owned(),
        Some(cat) => t_args(cat, key, pairs),
        None => key.to_owned(),
    })
}

/// Looks up a plain `ui-games` key using the active frame catalogue, falling back to English.
pub(in crate::view) fn ui_text(key: &str) -> String {
    ui_text_args(key, &[])
}

/// Looks up a parameterized `ui-games` key using the active frame catalogue, falling back to English.
pub(in crate::view) fn ui_text_args(key: &str, pairs: &[(&str, &str)]) -> String {
    let resolved = placeholder(key, pairs);
    if resolved != key {
        return resolved;
    }
    fallback(key, pairs)
}

/// Looks up a plain key from `lang`, falling back to English when `lang` has no built catalogue.
pub(in crate::view) fn lang_text(lang: &LangState, key: &str) -> String {
    if lang.catalogue.is_some() {
        return label(lang, key).into_owned();
    }
    fallback(key, &[])
}

/// Looks up a parameterized key from `lang`, falling back to English when `lang` has no built catalogue.
pub(in crate::view) fn lang_text_args(
    lang: &LangState,
    key: &str,
    pairs: &[(&str, &str)],
) -> String {
    if lang.catalogue.is_some() {
        return label_args(lang, key, pairs);
    }
    fallback(key, pairs)
}
