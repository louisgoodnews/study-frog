//! Localised string lookup helpers for the `ui-reports` view modules (EPIC-087).

use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

use studyfrog_i18n::{Catalogue, load_embedded, t, t_args, t_count_args};

use crate::model::ui_language::{LangState, label, label_args, label_count_args};
use crate::view::image::placeholder;

thread_local! {
    /// Active frame catalogue mirrored for report helpers called without `&LangState`.
    static ACTIVE: RefCell<Option<Rc<Catalogue>>> = const { RefCell::new(None) };
    /// Lazily built English catalogue used only when a test renders without `view::draw`.
    static EN_FALLBACK: RefCell<Option<Option<Catalogue>>> = const { RefCell::new(None) };
}

/// Formats `args` into a caller-supplied stack buffer without heap allocation.
pub(in crate::view) fn fmt_buf<'a>(
    buf: &'a mut [u8; 24],
    args: std::fmt::Arguments<'_>,
) -> &'a str {
    let mut cur = std::io::Cursor::new(&mut buf[..]);
    let _ = std::io::Write::write_fmt(&mut cur, args);
    let n = cur.position() as usize;
    std::str::from_utf8(&buf[..n]).unwrap_or("")
}

/// Identity of the catalogue in `lang` (`0` when unbuilt).
pub(in crate::view) fn lang_id(lang: &LangState) -> usize {
    lang.catalogue
        .as_ref()
        .map_or(0, |b| Rc::as_ptr(&b.0) as usize)
}

/// Remembers the active catalogue for report helpers that do not take `&LangState`.
pub(in crate::view) fn set_lang(lang: &LangState) {
    let built = lang.catalogue.as_ref().map(|b| b.0.clone());
    ACTIVE.with(|cell| *cell.borrow_mut() = built);
}

/// Resolves `key` from `EN_FALLBACK`, building the English catalogue only on first fallback use.
fn fallback(key: &str, count: Option<(&str, usize)>, pairs: &[(&str, &str)]) -> String {
    EN_FALLBACK.with(|cell| {
        let mut slot = cell.borrow_mut();
        let cat = slot.get_or_insert_with(|| load_embedded("en").ok());
        match (cat.as_ref(), count) {
            (Some(c), Some((name, n))) => t_count_args(c, key, name, n, pairs),
            (Some(c), None) if pairs.is_empty() => t(c, key).into_owned(),
            (Some(c), None) => t_args(c, key, pairs),
            (None, _) => key.to_owned(),
        }
    })
}

/// Looks up a plain key using `lang`, falling back to English when no catalogue is built.
pub(in crate::view) fn text<'a>(lang: &'a LangState, key: &'a str) -> Cow<'a, str> {
    if lang.catalogue.is_some() {
        return label(lang, key);
    }
    Cow::Owned(fallback(key, None, &[]))
}

/// Looks up a parameterized key using `lang`, falling back to English when no catalogue is built.
pub(in crate::view) fn text_args(lang: &LangState, key: &str, pairs: &[(&str, &str)]) -> String {
    if lang.catalogue.is_some() {
        return label_args(lang, key, pairs);
    }
    fallback(key, None, pairs)
}

/// Looks up a pluralized key using `lang`, falling back to English when no catalogue is built.
pub(in crate::view) fn text_count(
    lang: &LangState,
    key: &str,
    count_name: &str,
    count: usize,
    pairs: &[(&str, &str)],
) -> String {
    if lang.catalogue.is_some() {
        return label_count_args(lang, key, count_name, count, pairs);
    }
    fallback(key, Some((count_name, count)), pairs)
}

/// Looks up a plain key using the active catalogue or English fallback.
pub(in crate::view) fn ui_text(key: &str) -> String {
    ui_text_args(key, &[])
}

/// Looks up a parameterized key using the active catalogue or English fallback.
pub(in crate::view) fn ui_text_args(key: &str, pairs: &[(&str, &str)]) -> String {
    if let Some(out) = ACTIVE.with(|cell| {
        cell.borrow().as_ref().map(|c| {
            if pairs.is_empty() {
                t(c, key).into_owned()
            } else {
                t_args(c, key, pairs)
            }
        })
    }) {
        return out;
    }
    let resolved = placeholder(key, pairs);
    if resolved != key {
        return resolved;
    }
    fallback(key, None, pairs)
}

/// Looks up a pluralized key using the active catalogue or English fallback.
pub(in crate::view) fn ui_text_count(
    key: &str,
    count_name: &str,
    count: usize,
    pairs: &[(&str, &str)],
) -> String {
    if let Some(out) = ACTIVE.with(|cell| {
        cell.borrow()
            .as_ref()
            .map(|c| t_count_args(c, key, count_name, count, pairs))
    }) {
        return out;
    }
    fallback(key, Some((count_name, count)), pairs)
}
