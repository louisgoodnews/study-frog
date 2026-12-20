//! The answer of `trash list`: the trashed deletions as the section last read them, with the days
//! left, or null while the trash has not been read yet.

use serde_json::{Value, json};

use crate::state::State;

/// The trash as JSON: `trash` holds each entry's id, paths, deletion date and days left.
pub fn list_json(state: &State) -> Value {
    let rows = state.trash.rows.as_ref().map(|rows| {
        rows.iter()
            .map(|r| {
                json!({
                    "id": r.id,
                    "paths": r.paths,
                    "deleted": r.deleted,
                    "days_left": r.days_left,
                })
            })
            .collect::<Vec<Value>>()
    });
    json!({"trash": rows, "asking_empty": state.trash.asking_empty})
}
