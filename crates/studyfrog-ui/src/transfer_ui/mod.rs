//! The import and export dialog: state, messages and update. Pure; the worker reads and writes the files.

mod export;
mod import;
mod msg;

use crate::effect::Effect;
use crate::library_bulk::LibraryEffect;
use crate::modal::Modal;
use crate::state::{Notice, NoticeKind, State};

pub use crate::transfer_types::{
    CsvInfo, Format, Imported, Preview, Tab, TransferJob, TransferState,
};
pub use msg::TransferMsg;

/// The effect of a transfer job: the library runs it.
fn job(effect: TransferJob) -> Vec<Effect> {
    vec![Effect::Library(LibraryEffect::Transfer(effect))]
}

/// Set the status line and show `text` as a notice of the given kind.
fn say(state: &mut State, text: String, kind: NoticeKind) {
    state.transfer.status = Some(text.clone());
    state.notice = Some(Notice { kind, text });
}

/// Handle a message of the dialog. The CSV steps call the CSV module; every other message is applied in place
/// by [`apply`].
pub fn update(state: &mut State, msg: TransferMsg) -> Vec<Effect> {
    match msg {
        TransferMsg::Csv(change) => crate::transfer_csv::update(state, change),
        other => apply(state, other),
    }
}

/// Applies a message of the dialog to the state and returns its effects.
fn apply(state: &mut State, msg: TransferMsg) -> Vec<Effect> {
    let t = &mut state.transfer;
    match msg {
        TransferMsg::Open(tab, scope) => {
            *t = TransferState {
                tab,
                scope,
                destination: t.destination.clone(),
                ..TransferState::default()
            };
            state.modal = Some(Modal::Transfer);
        }
        TransferMsg::Tab(tab) => (t.tab, t.status) = (tab, None),
        TransferMsg::Scope(s) => (t.scope, t.preview, t.new_stack) = (s, None, None),
        TransferMsg::ChooseNewStack => (t.new_stack, t.preview) = (Some(String::new()), None),
        TransferMsg::NewStackName(name) => (t.new_stack, t.preview) = (Some(name), None),
        TransferMsg::Format(f) => t.format = f,
        TransferMsg::AskMode => t.choosing_mode = true,
        TransferMsg::BackToExport => t.choosing_mode = false,
        TransferMsg::Mode(advanced) => t.scheduling = advanced,
        TransferMsg::Destination(text) => t.destination = text,
        TransferMsg::Path(text) => (t.path, t.preview, t.csv) = (text, None, Default::default()),
        TransferMsg::Browse(_, folder) => return job(TransferJob::Browse(folder)),
        TransferMsg::Browsed(folder, Some(p)) => export::browsed(t, folder, p),
        TransferMsg::Browsed(_, None) => {}
        TransferMsg::Export => return export::start(t),
        TransferMsg::ExportReport(choose) => return job(TransferJob::ReportCsv(choose)),
        TransferMsg::Exported(result) => export::exported(state, result),
        TransferMsg::SaveExample(i) => return export::save_example(state, i),
        TransferMsg::ExampleSaved(result) => export::example_saved(state, result),
        TransferMsg::Found(list) => crate::transfer_found::found(state, list),
        TransferMsg::Pick(path) => return crate::transfer_found::pick(state, path),
        TransferMsg::Csv(_) => return Vec::new(), // handled by update
        TransferMsg::Policy(p) => t.policy = p,
        TransferMsg::WithSchedule(on) => t.with_schedule = on,
        TransferMsg::Preview => return import::preview(state),
        TransferMsg::Previewed(result) => import::previewed(t, result),
        TransferMsg::Import => return import::start(state),
        TransferMsg::Imported(result) => import::imported(state, result),
    }
    crate::transfer_found::want(state)
}
