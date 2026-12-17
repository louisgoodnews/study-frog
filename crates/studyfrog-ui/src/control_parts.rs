//! The parts of the control snapshot that describe one screen: the item page, the open dialog,
//! the rehearsal and the library list. Pure.
mod rest;
pub use rest::*;

use serde_json::{Value, json};
use studyfrog_core::plan::item_kind_name;
use studyfrog_core::run::{run_mode_name, run_state_name};
use studyfrog_core::status::status_name;
use studyfrog_rehearsal::session::{ItemPhase, current_item};

use crate::control_state::ulid;
use crate::editor::{Editor, is_dirty};
use crate::modal_types::Modal;
use crate::run_state::RunView;
use crate::setup::{Preview, preset_name, preset_of};
use crate::state::{Screen, State};

/// Rows of the library list a snapshot carries at most.
pub const MAX_ROWS: usize = 100;

/// The item page.
pub fn editor_json(e: &Editor) -> Value {
    let fields: Vec<Value> = e
        .form
        .fields
        .iter()
        .enumerate()
        .map(|(i, f)| json!({"index": i, "label": f.label, "text": f.text}))
        .collect();
    json!({
        "uid": ulid(e.uid), "path": e.path, "title": e.form.title, "tags": e.form.tags,
        "color": e.form.color, "fields": fields, "dirty": is_dirty(e), "saving": e.saving.is_some(),
        "conflict": e.conflict, "error": e.fail, "confirm_delete": e.confirm_delete,
    })
}

/// The open dialog.
pub fn modal_json(m: &Modal) -> Value {
    match m {
        Modal::Create(f) => json!({
            "kind": "create", "item_kind": format!("{:?}", f.kind).to_lowercase(),
            "title": f.title, "parent": f.parent, "error": f.error, "busy": f.busy,
        }),
        Modal::Vault => json!({"kind": "vault"}),
        Modal::Import => json!({"kind": "import"}),
        Modal::Transfer => json!({"kind": "transfer"}),
        Modal::ConfirmUnmark(_) => json!({"kind": "confirm_unmark"}),
        Modal::MemorySummary(..) => json!({"kind": "memory_summary"}),
        Modal::PdfExport(_) => json!({"kind": "pdf_export"}),
        Modal::EditItem(f) => json!({
            "kind": "edit_item", "item_uid": ulid(f.uid), "title": f.title, "error": f.error, "busy": f.busy,
        }),
        Modal::LearnEditor(_) => json!({"kind": "learn_editor"}),
        Modal::ScriptJobs(_) => json!({"kind": "script_jobs"}),
        Modal::DeleteItem(uid, title) => json!({
            "kind": "delete_item", "item_uid": ulid(*uid), "title": title,
        }),
        Modal::MockExamFormat(f) => json!({
            "kind": "mock_exam_format",
            "title": f.title,
            "total": studyfrog_rehearsal::exam_format::resolved_mix_total(&f.mix),
            "error": f.error,
        }),
    }
}

/// Returns the wire name of an item phase.
fn phase_name(p: ItemPhase) -> &'static str {
    match p {
        ItemPhase::NoItem => "no_item",
        ItemPhase::Shown => "shown",
        ItemPhase::Revealed => "revealed",
    }
}

/// Converts a run view to its JSON form for the control interface.
fn run_json(r: &RunView) -> Value {
    let s = &r.session;
    let current = current_item(s);
    let content = current.and_then(|u| r.content.get(&u));
    let revealed = s.phase == ItemPhase::Revealed;
    let scored = r
        .scored
        .as_ref()
        .map(|x| json!({"rating": format!("{:?}", x.rating).to_lowercase(), "engine": x.engine}));
    json!({
        "uid": ulid(s.run.uid), "state": run_state_name(s.run.state), "mode": run_mode_name(s.run.mode),
        "position": s.cursor.min(s.queue.len()), "queue": s.queue.len(), "phase": phase_name(s.phase),
        "paused": s.paused_at_ms.is_some(), "item": current.map(ulid),
        "title": content.map(|c| c.title.clone()), "prompt": content.map(|c| c.prompt.clone()),
        "answer": content.filter(|_| revealed).map(|c| c.answer.clone()),
        "typed": r.answer, "scored": scored, "events": r.events.len(),
        "exam": crate::control_exam::exam_json(r),
    })
}
