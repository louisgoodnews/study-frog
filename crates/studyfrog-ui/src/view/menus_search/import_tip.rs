use super::*;
use crate::model::ui_language::LangState;
use crate::view::help::tr_lang;

/// The localised tooltip of the Import button.
pub fn import_tip(lang: &LangState) -> String {
    tr_lang(lang, "ui-misc-search-import-hint").into_owned()
}

/// The stack the browser has selected, if any: the import then starts with that stack as its target.
pub fn import_scope(state: &State) -> Option<String> {
    match &state.browser.selection {
        Selection::Stack(folder) => Some(folder.clone()),
        Selection::Nothing | Selection::Inbox => None,
    }
}
