use super::*;

/// Converts a preview to its JSON form for the control interface.
pub(in crate::control_parts) fn preview_json(p: &Preview) -> Value {
    match p {
        Preview::Unknown => json!({"status": "unknown"}),
        Preview::Counting => json!({"status": "counting"}),
        Preview::Count(n) => json!({"status": "count", "items": n}),
        Preview::Invalid(why) => json!({"status": "invalid", "reason": why}),
        Preview::Failed(why) => json!({"status": "failed", "reason": why}),
    }
}

/// The rehearse screen: the setup and the run on screen.
pub fn rehearse_json(state: &State) -> Value {
    let r = &state.rehearse;
    if state.screen != Screen::Rehearse && r.run.is_none() {
        return Value::Null;
    }
    json!({
        "step": format!("{:?}", r.step).to_lowercase(),
        "mode": run_mode_name(r.form.mode),
        "preview": preview_json(&r.preview),
        "preset": preset_of(&r.form).map(preset_name),
        "starting": r.starting,
        "run": r.run.as_ref().map(run_json),
    })
}

/// The rows a library query lets through, at most `limit`.
pub fn shown_rows(state: &State, limit: usize) -> Vec<Value> {
    let lib = &state.library;
    lib.shown
        .iter()
        .filter_map(|&i| lib.items.get(i))
        .take(limit)
        .map(|it| {
            let r = &it.row;
            json!({"uid": ulid(it.uid), "key": r.key, "title": r.title, "kind": item_kind_name(r.kind),
                   "status": status_name(r.status), "path": r.path, "tags": r.tags, "color": it.color})
        })
        .collect()
}

/// The library list, when it is on screen.
pub fn library_json(state: &State) -> Value {
    if state.screen != Screen::Library {
        return Value::Null;
    }
    let lib = &state.library;
    let error = lib
        .query_error
        .as_ref()
        .map(|e| json!({"column": e.column, "message": e.message}));
    json!({
        "query": lib.search.query, "query_error": error, "total": lib.items.len(),
        "in_scope": lib.scope_total, "shown": lib.shown.len(), "rows": shown_rows(state, MAX_ROWS),
    })
}

/// The active session (or null), the saved sessions and what the last action reported.
pub fn classroom_json(state: &State) -> Value {
    let c = &state.classroom;
    let active = c.session.as_ref().map(|s| {
        json!({
            "id": ulid(s.id), "title": s.title, "turns": s.turns.len(),
            "tasks": s.assignments.len(), "submissions": s.submissions.len(),
            "participants": s.participants.len(),
        })
    });
    let saved: Vec<Value> = c
        .saved
        .iter()
        .map(|s| {
            json!({
                "id": ulid(s.id), "title": s.title, "created_at_ms": s.created_at.0,
                "turns": s.turns, "tasks": s.tasks,
            })
        })
        .collect();
    json!({
        "busy": c.busy,
        "error": c.error,
        "active": active,
        "saved": saved,
        "confirm_delete": c.confirm_delete.map(ulid),
        "notice": c.saved_notice,
    })
}
