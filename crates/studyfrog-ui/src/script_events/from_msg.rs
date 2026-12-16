//! The lifecycle events a message reports by itself, read before the message is applied to the state.

use serde_json::json;
use studyfrog_core::run::run_mode_name;

use crate::control_state::ulid;
use crate::focus_ui::FocusMsg;
use crate::modal::ModalMsg;
use crate::msg::{EditAction, Msg, MsgEditor, MsgImport, MsgRehearsal};
use crate::recall_types::RecallMsg;
use crate::state::State;

use super::{Lifecycle, event};

/// Events a message reports by itself, read before it is applied to `state`.
pub fn from_msg(msg: &Msg, state: &State) -> Vec<Lifecycle> {
    match msg {
        Msg::Modal(ModalMsg::Created(Ok(o))) => vec![event(
            "item_created",
            json!({"uid": o.created.uid.map(ulid), "title": o.created.title, "path": o.created.path}),
        )],
        Msg::Editor(MsgEditor::Saved(Ok(_))) => state.editor.as_ref().map_or_else(Vec::new, |e| {
            vec![event(
                "item_saved",
                json!({"uid": ulid(e.uid), "title": e.form.title, "path": e.path}),
            )]
        }),
        Msg::Editor(MsgEditor::Edit(EditAction::ConfirmDelete)) => {
            state.editor.as_ref().map_or_else(Vec::new, |e| {
                vec![event(
                    "item_deleted",
                    json!({"uid": ulid(e.uid), "title": e.form.title, "path": e.path}),
                )]
            })
        }
        Msg::Rehearsal(MsgRehearsal::RunReady(Ok(started))) => {
            let run = &started.run;
            vec![event(
                "rehearsal_started",
                json!({
                    "run": ulid(run.uid), "mode": run_mode_name(run.mode),
                    "items": run.queue.len(),
                }),
            )]
        }
        Msg::Rehearsal(MsgRehearsal::StepRecorded(Ok(()))) => {
            state.rehearse.run.as_ref().map_or_else(Vec::new, |r| {
                vec![event(
                    "rehearsal_stepped",
                    json!({
                        "run": ulid(r.session.run.uid), "events": r.events.len(),
                    }),
                )]
            })
        }
        Msg::Exam(crate::exam_ui::ExamMsg::Graded(uid, Ok(res))) => vec![event(
            "exam_finished",
            json!({
                "exam": ulid(*uid), "items": res.items,
                "percent": res.percent, "passed": res.passed,
            }),
        )],
        Msg::Diary(crate::diary_msg::DiaryMsg::Saved(Ok(_))) => {
            vec![event("diary_entry_saved", json!({}))]
        }
        Msg::Import(MsgImport::Imported(Ok(outcome))) => vec![event(
            "import_finished",
            json!({
                "created": outcome.report.created,
                "skipped": outcome.report.skipped.len(),
            }),
        )],
        Msg::Backup(crate::backup_ui::BackupMsg::Done(Ok(Some(path)))) => {
            vec![event("backup_created", json!({"path": path}))]
        }
        Msg::Recall(RecallMsg::Focus(FocusMsg::Recorded(Ok(r)))) => vec![event(
            "focus_block_finished",
            json!({
                "minutes": r.minutes, "today": r.today,
            }),
        )],
        _ => Vec::new(),
    }
}
