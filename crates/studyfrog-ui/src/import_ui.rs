//! Importing cards and making them from a registered card type: update logic. Pure.

use studyfrog_service::import::ImportReport;

use crate::browse::reload;
use crate::effect::{Effect, EffectImport};
use crate::model::ui_language::{label, label_args, label_count_args};
use crate::msg::{Msg, MsgImport, MsgVault};
use crate::state::{Notice, NoticeKind, Selection, State, VaultInfo};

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

/// Sets the error notice from a catalogue key and returns no effects.
fn fail_key(state: &mut State, key: &str) -> Vec<Effect> {
    state.notice = notice(NoticeKind::Error, label(&state.lang, key));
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
        return fail_key(state, "library-import-need-stack");
    };
    let source = state.browser.draft.front.clone();
    if source.trim().is_empty() {
        return fail_key(state, "library-import-need-text");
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
        return fail_key(state, "library-import-need-stack");
    };
    let path = state.browser.import_path.trim().to_owned();
    if path.is_empty() {
        return fail_key(state, "library-import-need-file");
    }
    state.notice = None;
    vec![Effect::Import(EffectImport::ImportFile { folder, path })]
}

/// Handles an import result: it reports the cards created and skipped, clears the import fields, reloads and closes the import dialog once cards were created.
fn imported(state: &mut State, result: Result<ImportOutcome, String>) -> Vec<Effect> {
    let (info, report) = match result {
        Ok(ImportOutcome { info, report }) => (info, report),
        Err(e) => {
            let msg = label_args(
                &state.lang,
                "library-import-create-failed",
                &[("error", &e)],
            );
            state.notice = notice(NoticeKind::Error, msg);
            return Vec::new();
        }
    };
    let base = label_count_args(
        &state.lang,
        "library-import-created",
        "n",
        report.created,
        &[],
    );
    let text = if report.skipped.is_empty() {
        base
    } else {
        let (count, list) = (report.skipped.len().to_string(), report.skipped.join("; "));
        let pairs = [("base", base.as_str()), ("count", &count), ("list", &list)];
        label_args(&state.lang, "library-import-created-skipped", &pairs)
    };
    state.browser.draft = Default::default();
    state.browser.import_path.clear();
    let effects = reload(&state.browser.selection);
    let kind = if report.created == 0 {
        NoticeKind::Error
    } else {
        NoticeKind::Info
    };
    if report.created > 0 && state.modal == Some(crate::modal::Modal::Import) {
        state.modal = None;
    }
    state.vault = Some(info);
    state.notice = notice(kind, text);
    effects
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
