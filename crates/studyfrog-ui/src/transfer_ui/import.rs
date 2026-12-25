//! The import side of the transfer dialog: previewing and writing an import, and its result.

use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::state::{NoticeKind, State};
use crate::transfer_types::{
    Imported, Preview, TransferJob, TransferState, finish_import, import_target,
};

use super::{job, say};

/// Read the file and ask for its preview; the job reports back with the preview or why it failed.
pub(super) fn preview(state: &mut State) -> Vec<Effect> {
    let t = &mut state.transfer;
    t.busy = true;
    t.status = None;
    let path = t.path.trim().to_owned();
    let csv = t.csv.clone();
    let target = match import_target(t) {
        Ok(target) => target,
        Err(e) => {
            t.status = Some(e);
            return Vec::new();
        }
    };
    job(TransferJob::Preview(path, target, csv))
}

/// Keep the preview that arrived, and the review-history choice when the file has one.
pub(super) fn previewed(t: &mut TransferState, result: Result<Box<Preview>, String>) {
    t.busy = false;
    match result {
        Ok(p) => (t.with_schedule, t.preview) = (t.with_schedule && p.scheduling, Some(p)),
        Err(e) => (t.preview, t.status) = (None, Some(e)),
    }
}

/// Start the import into the chosen target, with the chosen policy for duplicates.
pub(super) fn start(state: &mut State) -> Vec<Effect> {
    let t = &mut state.transfer;
    t.busy = true;
    t.imported = None;
    let (path, policy) = (t.path.trim().to_owned(), t.policy);
    let target = match import_target(t) {
        Ok(target) => target,
        Err(e) => {
            t.busy = false;
            t.status = Some(e);
            return Vec::new();
        }
    };
    let (with_schedule, csv) = (t.with_schedule, t.csv.clone());
    job(TransferJob::Import {
        path,
        target,
        policy,
        with_schedule,
        csv,
    })
}

/// Show the result of an import: finish it when it worked, or say why it failed.
pub(super) fn imported(state: &mut State, result: Result<Box<Imported>, String>) {
    state.transfer.busy = false;
    match result {
        Ok(done) => finish_import(state, *done),
        Err(e) => {
            let msg = label_args(
                &state.lang,
                "ui-modals-transfer-import-failed",
                &[("error", &e)],
            );
            say(state, msg, NoticeKind::Error);
        }
    }
}
