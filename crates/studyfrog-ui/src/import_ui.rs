//! Importing cards and making them from a registered card type: update logic. Pure.
use crate::effect::EffectImport;
use crate::msg::MsgImport;
use crate::msg::MsgVault;

use studyfrog_service::import::ImportReport;

use crate::browse::reload;
use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::{Browser, CardDraft, Notice, NoticeKind, Selection, State, VaultInfo};

/// What an import or a card type produced.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportOutcome {
    /// The vault after the cards were added.
    pub info: VaultInfo,
    /// How many cards were written, and which were skipped.
    pub report: ImportReport,
}

/// Builds a notice of the given kind carrying the text.
fn notice(kind: NoticeKind, text: impl Into<String>) -> Option<Notice> {
    Some(Notice {
        kind,
        text: text.into(),
    })
}

/// Sets the error notice and returns no effects.
fn failed(state: &mut State, text: &str) -> Vec<Effect> {
    state.notice = notice(NoticeKind::Error, text);
    Vec::new()
}

/// Returns the folder of the selected stack, or nothing when the selection is not a stack.
fn stack_of(state: &State) -> Option<String> {
    match &state.browser.selection {
        Selection::Stack(folder) => Some(folder.clone()),
        _ => None,
    }
}

/// "Add cards" with a registered card type: the text of the front field is the source.
/// Asks for cards to be made from the draft text with the chosen card type in the open stack. Fails with
/// a notice when no stack or type is open, or the text is blank.
pub fn add_from_type(state: &mut State) -> Vec<Effect> {
    let (Some(folder), Some(type_id)) = (stack_of(state), state.browser.card_type.clone()) else {
        return failed(state, "Open a stack first.");
    };
    let source = state.browser.draft.front.clone();
    if source.trim().is_empty() {
        return failed(state, "Write the text to make cards from first.");
    }
    state.notice = None;
    vec![Effect::Import(EffectImport::CreateFromType {
        folder,
        type_id,
        source,
    })]
}

/// Checks that a stack is open and a file is chosen, then returns the effect that imports the file into the stack.
fn import_clicked(state: &mut State) -> Vec<Effect> {
    let Some(folder) = stack_of(state) else {
        return failed(state, "Open a stack first.");
    };
    let path = state.browser.import_path.trim().to_owned();
    if path.is_empty() {
        return failed(state, "Choose the file to import first.");
    }
    state.notice = None;
    vec![Effect::Import(EffectImport::ImportFile { folder, path })]
}

/// Handles an import result: it reports the cards created and skipped, clears the import fields, reloads and closes the import dialog once cards were created.
fn imported(state: &mut State, result: Result<ImportOutcome, String>) -> Vec<Effect> {
    match result {
        Ok(ImportOutcome { info, report }) => {
            let mut text = format!("Created {} card(s).", report.created);
            if !report.skipped.is_empty() {
                text.push_str(&format!(
                    " Skipped {}: {}",
                    report.skipped.len(),
                    report.skipped.join("; ")
                ));
            }
            let browser = Browser {
                draft: CardDraft::default(),
                import_path: String::new(),
                ..state.browser.clone()
            };
            let effects = reload(&browser.selection);
            let kind = if report.created == 0 {
                NoticeKind::Error
            } else {
                NoticeKind::Info
            };
            let modal = if report.created > 0 && state.modal == Some(crate::modal::Modal::Import) {
                None
            } else {
                state.modal.clone()
            };
            state.vault = Some(info);
            state.browser = browser;
            state.modal = modal;
            state.notice = notice(kind, text);
            effects
        }
        Err(e) => failed(state, &format!("Could not create the cards: {e}")),
    }
}

/// Handle the import and card-type messages; anything else is returned unchanged.
pub fn update(state: &mut State, msg: Msg) -> Vec<Effect> {
    apply(state, msg)
}

/// Applies an import or card-type message to the state and returns its effects.
fn apply(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Vault(MsgVault::CardTypeChosen(id)) => {
            state.browser.card_type = id;
            Vec::new()
        }
        Msg::Import(MsgImport::ImportPathEdited(path)) => {
            state.browser.import_path = path;
            Vec::new()
        }
        Msg::Import(MsgImport::BrowseImportClicked) => {
            vec![Effect::Import(EffectImport::PickImportFile)]
        }
        Msg::Import(MsgImport::ImportFilePicked(Some(path))) => {
            state.browser.import_path = path;
            Vec::new()
        }
        Msg::Import(MsgImport::ImportClicked) => import_clicked(state),
        Msg::Import(MsgImport::Imported(result)) => imported(state, result),
        _ => Vec::new(),
    }
}
