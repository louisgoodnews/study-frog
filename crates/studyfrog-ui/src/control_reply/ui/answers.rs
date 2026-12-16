//! The JSON answers of `ui tree` and `ui find`. Pure.

use eframe::egui::accesskit::TreeUpdate;
use serde_json::{Value, json};

use super::{MAX_WIDGETS, Widget, find};

/// Widgets a `ui find` answer lists at most.
const MAX_MATCHES: usize = 20;

/// One widget as JSON: its role, label, value, enabled flag and bounds.
fn widget_json(w: &Widget) -> Value {
    json!({
        "role": w.role, "label": w.label, "value": w.value, "enabled": w.enabled,
        "bounds": w.bounds,
    })
}

/// The answer of `ui tree`: every named widget, at most [`MAX_WIDGETS`].
pub fn tree_json(update: &TreeUpdate) -> Value {
    let all = super::widgets(update);
    let shown: Vec<Value> = all.iter().take(MAX_WIDGETS).map(widget_json).collect();
    json!({
        "count": all.len(), "truncated": all.len() > MAX_WIDGETS, "widgets": shown,
    })
}

/// The answer of `ui find`; no widget is an error that names the label.
pub fn find_json(update: &TreeUpdate, label: &str) -> Result<Value, String> {
    let found = find(update, label);
    if found.is_empty() {
        return Err(format!(
            "no widget labelled {} (ui tree lists the names)",
            label.trim()
        ));
    }
    let shown: Vec<Value> = found.iter().take(MAX_MATCHES).map(widget_json).collect();
    Ok(json!({"label": label.trim(), "count": found.len(), "matches": shown}))
}
