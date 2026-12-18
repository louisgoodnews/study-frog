use super::*;

/// The tooltip of the Import buttons, in the header and in the Profile menu.
pub const IMPORT_TIP: &str =
    "Opens the import dialog: pick a file or folder and see what it holds before importing.";

/// The stack the browser has selected, if any: the import then starts with that stack as its target.
pub fn import_scope(state: &State) -> Option<String> {
    match &state.browser.selection {
        Selection::Stack(folder) => Some(folder.clone()),
        Selection::Nothing | Selection::Inbox => None,
    }
}
