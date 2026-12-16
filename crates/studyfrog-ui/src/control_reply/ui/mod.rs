//! The answers of `ui tree`, `ui find` and `ui click`: the named widgets of a frame's AccessKit tree,
//! the widgets a label finds, and the request that clicks one. Pure.
//!
//! The tree walk lives in `walk`, and the JSON answers in `answers`.

mod answers;
mod walk;

use eframe::egui::accesskit::{Action, ActionRequest, NodeId, TreeId, TreeUpdate};

pub use answers::{find_json, tree_json};

/// Widgets a `ui tree` answer lists at most.
pub const MAX_WIDGETS: usize = 300;

/// One named widget of the frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Widget {
    /// The node, for a click.
    pub id: NodeId,
    /// The role (`Button`, `TextInput`, ...).
    pub role: String,
    /// The label (may be empty when the widget shows a value).
    pub label: String,
    /// The value, if the widget has one.
    pub value: Option<String>,
    /// Whether the widget takes input.
    pub enabled: bool,
    /// Where the widget is in window points: left, top, right, bottom (none when it has no place).
    pub bounds: Option<[f64; 4]>,
}

/// The named widgets of the frame: those with a label or a value.
pub fn widgets(update: &TreeUpdate) -> Vec<Widget> {
    walk::in_order(update)
        .into_iter()
        .map(|(id, node)| walk::widget_of(id, node))
        .filter(|w| !w.label.is_empty() || w.value.is_some())
        .collect()
}

/// The widgets labelled `label`: exactly (ignoring case), or else containing it.
pub fn find(update: &TreeUpdate, label: &str) -> Vec<Widget> {
    let want = label.trim().to_lowercase();
    let named = widgets(update);
    let exact: Vec<Widget> = named
        .iter()
        .filter(|w| w.label.to_lowercase() == want)
        .cloned()
        .collect();
    if !exact.is_empty() {
        return exact;
    }
    named
        .into_iter()
        .filter(|w| w.label.to_lowercase().contains(&want))
        .collect()
}

/// The one widget a click goes to. Several matches are an error (the caller names the exact label).
pub fn pick(update: &TreeUpdate, label: &str) -> Result<Widget, String> {
    let mut found = find(update, label);
    match found.len() {
        0 => Err(format!(
            "no widget labelled {} (ui tree lists the names)",
            label.trim()
        )),
        1 => Ok(found.remove(0)),
        n => Err(format!(
            "{n} widgets are labelled {}: give the exact label (ui tree lists them)",
            label.trim()
        )),
    }
}

/// The request that clicks `id` in the root tree.
pub fn click_request(id: NodeId) -> ActionRequest {
    ActionRequest {
        action: Action::Click,
        target_tree: TreeId::ROOT,
        target_node: id,
        data: None,
    }
}
