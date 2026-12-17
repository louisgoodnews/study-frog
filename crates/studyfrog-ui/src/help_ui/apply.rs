use super::*;

/// Applies a message of the help screen to the state and returns its effects.
pub(in super::super) fn apply(state: &mut State, msg: HelpMsg) -> Vec<Effect> {
    match msg {
        HelpMsg::ForScreen => {
            let id = page_for(&*state).to_owned();
            open_at_in_place(state, PageRef::Supplied(id))
        }
        HelpMsg::Open(page) => open_at_in_place(state, page),
        HelpMsg::Link(target) => link(state, target),
        HelpMsg::Back => back(state),
        HelpMsg::Search(text) => {
            searched(state, text);
            Vec::new()
        }
        HelpMsg::Loaded(result) => {
            loaded(state, result);
            Vec::new()
        }
        HelpMsg::Leave | HelpMsg::Tutorial(_) => Vec::new(), // handled by update
        edit => crate::help_edit::apply(state, edit),
    }
}

/// Every supplied page id, in tree order (for tests and the link check).
pub fn page_ids() -> Vec<&'static str> {
    PAGES.iter().map(|p| p.id).collect()
}
