//! The export side of the transfer dialog: choosing the folder, writing exports and sample files, and their results.

use studyfrog_service::xfer_adapters::ADAPTERS;

use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::state::{NoticeKind, State};
use crate::transfer_types::{Tab, TransferJob, TransferState};

use super::{Format, job, say};

/// Put the path the browser chose into the destination (a folder for the export tab) or the import path, and forget the preview.
pub(super) fn browsed(t: &mut TransferState, folder: bool, p: String) {
    let target = if folder && t.tab == Tab::Export {
        &mut t.destination
    } else {
        &mut t.path
    };
    *target = p;
    (t.preview, t.csv) = (None, Default::default());
}

/// Start the export: the job writes the chosen format into the destination folder.
pub(super) fn start(t: &mut TransferState) -> Vec<Effect> {
    t.choosing_mode = false;
    t.busy = true;
    let (folder, scope, format, scheduling) = (
        t.destination.trim().to_owned(),
        t.scope.clone(),
        t.format,
        t.scheduling && t.format == Format::Json,
    );
    job(TransferJob::Export {
        folder,
        scope,
        format,
        scheduling,
    })
}

/// Start writing the sample file of the importer with this number into the destination folder; nothing for an unknown importer.
pub(super) fn save_example(state: &mut State, i: usize) -> Vec<Effect> {
    let example = ADAPTERS.get(i).and_then(|a| a.example);
    let Some(ex) = example else {
        return Vec::new();
    };
    let folder = state.transfer.destination.clone();
    job(TransferJob::SaveExample {
        folder,
        file: ex.file.to_owned(),
        text: ex.text.to_owned(),
    })
}

/// Show the result of an export: the path written, or why it failed.
pub(super) fn exported(state: &mut State, result: Result<String, String>) {
    state.transfer.busy = false;
    match result {
        Ok(path) => {
            let msg = label_args(
                &state.lang,
                "ui-modals-transfer-exported",
                &[("path", &path)],
            );
            say(state, msg, NoticeKind::Info);
        }
        Err(e) => {
            let msg = label_args(
                &state.lang,
                "ui-modals-transfer-export-failed",
                &[("error", &e)],
            );
            say(state, msg, NoticeKind::Error);
        }
    }
}

/// Show the result of writing a sample file: its path, or why it failed.
pub(super) fn example_saved(state: &mut State, result: Result<String, String>) {
    match result {
        Ok(path) => {
            let msg = label_args(
                &state.lang,
                "ui-modals-transfer-example-saved",
                &[("path", &path)],
            );
            say(state, msg, NoticeKind::Info);
        }
        Err(e) => {
            let msg = label_args(
                &state.lang,
                "ui-modals-transfer-example-failed",
                &[("error", &e)],
            );
            say(state, msg, NoticeKind::Error);
        }
    }
}
