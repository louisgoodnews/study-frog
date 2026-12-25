//! The page body of the help screen: the page's blocks, or the editor, or a note that it is gone.
//!
//! The top row and the editor span the row (TASK-0332, DEC-0069); the page's prose stays at the reading measure.

use std::borrow::Cow;
use std::cell::RefCell;

use eframe::egui::{self, RichText};
use studyfrog_i18n::{Catalogue, load_embedded, t, t_args, t_count_args};

use super::bar::top_row;
use crate::help_types::{HelpMsg, HelpState};
use crate::model::ui_language::{LangState, label, label_args, label_count_args};
use crate::msg::{Msg, MsgEditor};
use crate::state::State;
use crate::theme::palette_of;
use crate::view::{
    image::{placeholder, with_catalogue},
    kit,
};

thread_local! {
    /// Thread-local English catalogue used when a unit test renders a view outside `view::draw`.
    static EN_FALLBACK: RefCell<Option<Catalogue>> = RefCell::new(load_embedded("en").ok());
}

/// Resolves `key` from `EN_FALLBACK` when no frame or state catalogue is active.
fn fallback(key: &str, pairs: &[(&str, &str)]) -> String {
    EN_FALLBACK.with(|cell| match cell.borrow().as_ref() {
        Some(cat) if pairs.is_empty() => t(cat, key).into_owned(),
        Some(cat) => t_args(cat, key, pairs),
        None => key.to_owned(),
    })
}

/// Looks up a plain `ui-misc` key using the active frame catalogue, falling back to English.
pub(crate) fn tr(key: &str) -> String {
    with_catalogue(|c| t(c, key).into_owned()).unwrap_or_else(|| fallback(key, &[]))
}

/// Looks up a parameterized `ui-misc` key using the active frame catalogue, falling back to English.
pub(crate) fn tr_args(key: &str, pairs: &[(&str, &str)]) -> String {
    if !pairs.is_empty()
        && let Some(s) = with_catalogue(|c| t_args(c, key, pairs))
    {
        return s;
    }
    let resolved = placeholder(key, pairs);
    if resolved != key {
        resolved
    } else {
        fallback(key, pairs)
    }
}

/// Looks up a plain `ui-misc` key from `lang`, falling back to English when `lang` has no catalogue.
pub(crate) fn tr_lang<'a>(lang: &'a LangState, key: &'a str) -> Cow<'a, str> {
    if lang.catalogue.is_some() {
        label(lang, key)
    } else {
        Cow::Owned(fallback(key, &[]))
    }
}

/// Looks up a parameterized `ui-misc` key from `lang`, falling back to English when `lang` has no catalogue.
pub(crate) fn tr_lang_args(lang: &LangState, key: &str, pairs: &[(&str, &str)]) -> String {
    if lang.catalogue.is_some() {
        label_args(lang, key, pairs)
    } else {
        fallback(key, pairs)
    }
}

/// Looks up a pluralized `ui-misc` key from `lang`, falling back to English when `lang` has no catalogue.
pub(crate) fn tr_lang_count(lang: &LangState, key: &str, count_name: &str, count: usize) -> String {
    if lang.catalogue.is_some() {
        return label_count_args(lang, key, count_name, count, &[]);
    }
    EN_FALLBACK.with(|cell| match cell.borrow().as_ref() {
        Some(cat) => t_count_args(cat, key, count_name, count, &[]),
        None => key.to_owned(),
    })
}

/// The page on the right: its top row, then its editor, or its blocks, or a note that it no longer exists.
pub(super) fn page(state: &State, help: &HelpState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    top_row(state, help, ui, out);
    ui.add_space(4.0);
    if let Some(edit) = &help.edit {
        crate::view::help_edit::editor(edit, ui, out);
        return;
    }
    kit::reading(ui, |ui| body(&state.lang, help, ui, out));
}

/// The page's blocks at the reading measure, or the note that the page no longer exists.
fn body(lang: &LangState, help: &HelpState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if help.blocks.is_empty() {
        let weak = palette_of(ui).text_weak;
        ui.label(RichText::new(tr_lang(lang, "ui-misc-help-missing")).color(weak));
        return;
    }
    let mut links = Vec::new();
    crate::view::preview::draw_blocks(ui, &help.blocks, &mut links);
    out.extend(links.into_iter().map(|m| match m {
        Msg::Editor(MsgEditor::OpenLink(target)) => Msg::Help(HelpMsg::Link(target)),
        other => other,
    }));
}
