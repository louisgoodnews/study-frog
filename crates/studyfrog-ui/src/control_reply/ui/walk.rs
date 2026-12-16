//! Walks an AccessKit tree in reading order and reads one node as a `Widget`. Pure.

use std::collections::{HashMap, HashSet};

use eframe::egui::accesskit::{Node, NodeId, TreeUpdate};

use super::Widget;

/// The widget a tree node stands for, with its role, label, value, state and bounds.
pub(super) fn widget_of(id: NodeId, node: &Node) -> Widget {
    Widget {
        id,
        role: format!("{:?}", node.role()),
        label: node.label().unwrap_or_default().to_owned(),
        value: node.value().map(str::to_owned),
        enabled: !node.is_disabled(),
        bounds: node.bounds().map(|r| [r.x0, r.y0, r.x1, r.y1]),
    }
}

/// Push the children of `id` (in reverse, so the first child is visited first).
fn push_children(by_id: &HashMap<NodeId, &Node>, id: NodeId, todo: &mut Vec<NodeId>) {
    if let Some(node) = by_id.get(&id) {
        todo.extend(node.children().iter().rev().copied());
    }
}

/// The nodes of the tree from its root, in reading order (depth first); nodes not under the root
/// are not in the tree.
pub(super) fn in_order(update: &TreeUpdate) -> Vec<(NodeId, &Node)> {
    let by_id: HashMap<NodeId, &Node> = update.nodes.iter().map(|(id, n)| (*id, n)).collect();
    let root = update.tree.as_ref().map(|t| t.root);
    let mut todo: Vec<NodeId> = root.into_iter().collect();
    let mut seen: HashSet<NodeId> = HashSet::new();
    let mut order = Vec::new();
    while let Some(id) = todo.pop() {
        if !seen.insert(id) {
            continue;
        }
        if let Some(node) = by_id.get(&id) {
            order.push((id, *node));
        }
        push_children(&by_id, id, &mut todo);
    }
    order
}
