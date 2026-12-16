//! The shape of a stored learn mode: the folder, the layout type and the serde records the TOML file is read into.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The folder of learn modes, inside the vault.
pub const FOLDER: &str = "learn_modes";

/// The file layout of a learn mode, as the TOML file is read and written.
#[derive(Serialize, Deserialize)]
pub(super) struct Doc {
    pub(super) name: String,
    #[serde(default = "first_version")]
    pub(super) version: u32,
    #[serde(default)]
    pub(super) node: Vec<NodeDoc>,
    #[serde(default)]
    pub(super) edge: Vec<EdgeDoc>,
    /// Where each node is drawn on the editor's canvas (presentation only; the graph does not depend on it).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) layout: Layout,
}

/// Where each node is drawn: a node id and its (x, y) on the canvas.
pub type Layout = BTreeMap<String, [f32; 2]>;

/// One node of a stored learn mode: its id, its kind and its label.
#[derive(Serialize, Deserialize)]
pub(super) struct NodeDoc {
    pub(super) id: String,
    pub(super) kind: String,
    #[serde(default)]
    pub(super) label: String,
}

/// One edge of a stored learn mode: where it leaves, where it arrives, and the condition, if any.
#[derive(Serialize, Deserialize)]
pub(super) struct EdgeDoc {
    pub(super) from: String,
    pub(super) to: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) when: Option<String>,
}

/// The version a stored mode has when its file does not say: the first one.
fn first_version() -> u32 {
    1
}
