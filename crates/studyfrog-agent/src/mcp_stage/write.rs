//! Writes a change back out as the action object it was proposed as, for the staged files.

use serde_json::{Value, json};

use super::StagedProposal;
use crate::wiki_change::{Change, DiaryChange, SessionChange};

/// A diary change as its `log_diary` action object.
fn diary_json(d: &DiaryChange) -> Value {
    let ratings: serde_json::Map<String, Value> = d
        .ratings
        .iter()
        .map(|(k, n)| (k.clone(), json!(n)))
        .collect();
    json!({"action": "log_diary", "date": d.date, "title": d.title, "body": d.body,
        "study_minutes": d.minutes, "ratings": ratings, "stacks": d.stacks})
}

/// A calendar change as its `plan_session` action object, with the start written as `HH:MM`.
fn session_json(s: &SessionChange) -> Value {
    json!({"action": "plan_session", "title": s.title, "date": s.date,
        "start": format!("{:02}:{:02}", s.start_minute / 60, s.start_minute % 60),
        "duration_minutes": s.duration_min, "stack": s.stack, "kind": s.kind, "notes": s.notes})
}

/// A change as the action object it is staged as.
pub fn change_json(c: &Change) -> Value {
    match c {
        Change::CreateNote { stack, title, body } => {
            json!({"action": "create_note", "stack": stack, "title": title, "body": body})
        }
        Change::CreateCard {
            stack,
            front,
            back,
            source,
        } => {
            json!({"action": "create_card", "stack": stack, "front": front, "back": back, "source": source})
        }
        Change::CreateQuestion {
            stack,
            prompt,
            reference,
            source,
        } => {
            json!({"action": "create_question", "stack": stack, "prompt": prompt, "reference": reference, "source": source})
        }
        Change::CreatePage { name, text } => {
            json!({"action": "create_page", "name": name, "text": text})
        }
        Change::UpdatePage { name, text } => {
            json!({"action": "update_page", "name": name, "text": text})
        }
        Change::UpdateItem { uid, fields } => {
            let f: serde_json::Map<String, Value> =
                fields.iter().map(|(k, t)| (k.clone(), json!(t))).collect();
            json!({"action": "update_item", "uid": uid, "fields": f})
        }
        Change::LogDiary(d) => diary_json(d),
        Change::PlanSession(s) => session_json(s),
    }
}

/// The text of a staged proposal's file.
pub fn staged_json(p: &StagedProposal) -> String {
    let v = json!({
        "id": p.id, "created_ms": p.created_ms, "tool": p.tool, "summary": p.summary,
        "changes": p.changes.iter().map(change_json).collect::<Vec<_>>(),
    });
    serde_json::to_string_pretty(&v).unwrap_or_default()
}
