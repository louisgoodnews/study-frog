//! Update logic of the stack browser: selection, search and the create forms. Pure.
use crate::effect::{Effect, EffectBrowse, EffectImport};
use crate::model::ui_language::{label, label_args};
use crate::msg::{DraftField, Msg, MsgBrowse};
use crate::state::{Browser, CardDraft, ItemRow, Notice, NoticeKind, Selection, State};

/// Sets an error notice from catalogue `key` with optional arguments and returns no effects.
fn fail(state: &mut State, key: &str, pairs: &[(&str, &str)]) -> Vec<Effect> {
    let text = if pairs.is_empty() {
        label(&state.lang, key).into_owned()
    } else {
        label_args(&state.lang, key, pairs)
    };
    state.notice = Some(Notice {
        kind: NoticeKind::Error,
        text,
    });
    Vec::new()
}

/// Effects that refresh the items of `selection` (none when nothing is selected).
pub fn reload(selection: &Selection) -> Vec<Effect> {
    match selection {
        Selection::Nothing => Vec::new(),
        Selection::Stack(_) => vec![
            Effect::Browse(EffectBrowse::LoadItems(selection.clone())),
            Effect::Browse(EffectBrowse::LoadStatusCounts(selection.clone())),
        ],
        other => vec![Effect::Browse(EffectBrowse::LoadItems(other.clone()))],
    }
}

/// Items whose title contains `query`, ignoring case (Unicode simple lowercase) and surrounding spaces.
pub fn filter_items<'a>(items: &'a [ItemRow], query: &str) -> Vec<&'a ItemRow> {
    let needle: String = query.trim().chars().flat_map(char::to_lowercase).collect();
    items
        .iter()
        .filter(|i| {
            needle.is_empty()
                || i.title
                    .chars()
                    .flat_map(char::to_lowercase)
                    .collect::<String>()
                    .contains(&needle)
        })
        .collect()
}

/// Handle the browser's messages, changing the state in place. Adding from a card type calls the import
/// module; every other message is applied by [`apply`].
pub fn update(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Browse(MsgBrowse::AddCardClicked) if state.browser.card_type.is_some() => {
            crate::import_ui::add_from_type(state)
        }
        msg => apply(state, msg),
    }
}

/// Applies a browser message to the state and returns its effects.
pub(crate) fn apply(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Browse(MsgBrowse::Select(sel)) => select(state, sel),
        Msg::Browse(MsgBrowse::SearchEdited(text)) => {
            state.browser.search = text;
            Vec::new()
        }
        Msg::Browse(MsgBrowse::ItemsLoaded(result)) => {
            items_loaded(state, result);
            Vec::new()
        }
        Msg::Browse(MsgBrowse::StatusCountsLoaded(Ok(status_counts))) => {
            state.browser.status_counts = status_counts;
            Vec::new()
        }
        Msg::Browse(MsgBrowse::StatusCountsLoaded(Err(_))) => {
            state.browser.status_counts = Vec::new();
            Vec::new()
        }
        Msg::Browse(MsgBrowse::DraftEdited(field, text)) => {
            edit_draft(&mut state.browser, field, text);
            Vec::new()
        }
        Msg::Browse(MsgBrowse::AddCardClicked) => add_card(state),
        Msg::Browse(MsgBrowse::Created(result)) => created(state, result),
        _ => Vec::new(),
    }
}

/// Writes new text into the title, front or back field of the card draft.
fn edit_draft(b: &mut Browser, field: DraftField, text: String) {
    match field {
        DraftField::Title => b.draft.title = text,
        DraftField::Front => b.draft.front = text,
        DraftField::Back => b.draft.back = text,
    }
}

/// Switches the browser to the given selection, clearing the item list and search, and reloads the items.
fn select(state: &mut State, sel: Selection) -> Vec<Effect> {
    state.browser.selection = sel.clone();
    state.browser.items = Vec::new();
    state.browser.search = String::new();
    reload(&sel)
}

/// Stores the listed items, or sets an error notice when listing failed.
fn items_loaded(state: &mut State, result: Result<Vec<ItemRow>, String>) {
    match result {
        Ok(items) => state.browser.items = items,
        Err(e) => {
            fail(state, "library-browse-list-failed", &[("error", &e)]);
        }
    }
}

/// Validates the card draft against the open stack and returns the effect that creates the card.
fn add_card(state: &mut State) -> Vec<Effect> {
    let Selection::Stack(folder) = &state.browser.selection else {
        return fail(state, "library-import-need-stack", &[]);
    };
    let d = &state.browser.draft;
    if d.front.trim().is_empty() || d.back.trim().is_empty() {
        return fail(state, "library-browse-card-needs-both", &[]);
    }
    state.notice = None;
    vec![Effect::Import(EffectImport::CreateCard {
        folder: folder.clone(),
        title: d.title.clone(),
        front: d.front.clone(),
        back: d.back.clone(),
    })]
}

/// Handles the outcome of creating a card: on success it clears the draft and reloads, on failure it shows the error.
fn created(state: &mut State, result: Result<crate::state::VaultInfo, String>) -> Vec<Effect> {
    match result {
        Ok(info) => {
            state.browser.draft = CardDraft::default();
            state.vault = Some(info);
            state.notice = Some(Notice {
                kind: NoticeKind::Info,
                text: label(&state.lang, "library-browse-created").into_owned(),
            });
            reload(&state.browser.selection)
        }
        Err(e) => fail(state, "library-browse-create-failed", &[("error", &e)]),
    }
}
