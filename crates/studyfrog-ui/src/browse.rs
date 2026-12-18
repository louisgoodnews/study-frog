//! Update logic of the stack browser: selection, search and the create forms. Pure.
use crate::effect::EffectBrowse;
use crate::effect::EffectImport;
use crate::msg::MsgBrowse;

use crate::effect::Effect;
use crate::msg::{DraftField, Msg};
use crate::state::{Browser, CardDraft, ItemRow, Notice, NoticeKind, Selection, State};

/// Builds an error notice carrying the given text.
fn error(text: impl Into<String>) -> Option<Notice> {
    Some(Notice {
        kind: NoticeKind::Error,
        text: text.into(),
    })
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
        Err(e) => state.notice = error(format!("Could not list the items: {e}")),
    }
}

/// Validates the card draft against the open stack and returns the effect that creates the card.
fn add_card(state: &mut State) -> Vec<Effect> {
    let Selection::Stack(folder) = &state.browser.selection else {
        state.notice = error("Open a stack first.");
        return Vec::new();
    };
    let d = &state.browser.draft;
    if d.front.trim().is_empty() || d.back.trim().is_empty() {
        state.notice = error("A card needs a front and a back.");
        return Vec::new();
    }
    let effect = Effect::Import(EffectImport::CreateCard {
        folder: folder.clone(),
        title: d.title.clone(),
        front: d.front.clone(),
        back: d.back.clone(),
    });
    state.notice = None;
    vec![effect]
}

/// Handles the outcome of creating a card: on success it clears the draft and reloads, on failure it shows the error.
fn created(state: &mut State, result: Result<crate::state::VaultInfo, String>) -> Vec<Effect> {
    match result {
        Ok(info) => {
            state.browser.draft = CardDraft::default();
            state.vault = Some(info);
            state.notice = Some(Notice {
                kind: NoticeKind::Info,
                text: "Created.".to_owned(),
            });
            reload(&state.browser.selection)
        }
        Err(e) => {
            state.notice = error(format!("Could not create it: {e}"));
            Vec::new()
        }
    }
}
