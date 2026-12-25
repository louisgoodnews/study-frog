//! Catalogue resolution helpers for reminder text formatting.

use crate::model::ui_language::{LangState, label, label_args, label_count_args, with_english};
use crate::view::help::{tr, tr_args};
use crate::view::image::with_catalogue;

/// Catalogue source for formatting reminder strings: explicit `LangState` or active frame catalogue.
#[derive(Clone, Copy)]
pub(super) enum Src<'a> {
    /// Use the explicit `state.lang` (used during `update()`).
    Lang(&'a LangState),
    /// Use the active frame catalogue with English fallback (used by direct callers/tests).
    Frame,
}

/// Formats a pluralized catalogue message from the active frame catalogue or English fallback.
fn tr_count_args(key: &str, count_name: &str, count: usize, pairs: &[(&str, &str)]) -> String {
    with_catalogue(|c| studyfrog_i18n::t_count_args(c, key, count_name, count, pairs))
        .or_else(|| {
            with_english(|c| studyfrog_i18n::t_count_args(c, key, count_name, count, pairs))
        })
        .unwrap_or_else(|| key.to_owned())
}

/// Looks up a plain key using `src`.
pub(super) fn text_of(src: Src<'_>, key: &str) -> String {
    match src {
        Src::Lang(lang) => label(lang, key).into_owned(),
        Src::Frame => tr(key),
    }
}

/// Looks up a parameterized key using `src`.
pub(super) fn args_of(src: Src<'_>, key: &str, pairs: &[(&str, &str)]) -> String {
    match src {
        Src::Lang(lang) => label_args(lang, key, pairs),
        Src::Frame => tr_args(key, pairs),
    }
}

/// Looks up a pluralized key using `src`.
pub(super) fn count_of(src: Src<'_>, key: &str, count_name: &str, count: usize) -> String {
    match src {
        Src::Lang(lang) => label_count_args(lang, key, count_name, count, &[]),
        Src::Frame => tr_count_args(key, count_name, count, &[]),
    }
}
