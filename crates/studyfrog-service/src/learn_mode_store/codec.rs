//! Converts a learn mode to and from its TOML text, and names the node kinds as the file writes them.

use studyfrog_rehearsal::learn_graph::{Edge, LearnGraph, Node, NodeKind};

use super::schema::{Doc, EdgeDoc, Layout, NodeDoc};

/// The name a node kind is written under in the file.
pub fn kind_name(k: NodeKind) -> &'static str {
    match k {
        NodeKind::Start => "start",
        NodeKind::Present => "present",
        NodeKind::Recall => "recall",
        NodeKind::Rate => "rate",
        NodeKind::Schedule => "schedule",
        NodeKind::Log => "log",
        NodeKind::Branch => "branch",
        NodeKind::Stop => "stop",
    }
}

/// The node kind that a word in the file names, or an error that names the unknown word.
fn kind_of(word: &str) -> Result<NodeKind, String> {
    Ok(match word {
        "start" => NodeKind::Start,
        "present" => NodeKind::Present,
        "recall" => NodeKind::Recall,
        "rate" => NodeKind::Rate,
        "schedule" => NodeKind::Schedule,
        "log" => NodeKind::Log,
        "branch" => NodeKind::Branch,
        "stop" => NodeKind::Stop,
        other => return Err(format!("unknown node kind {other}")),
    })
}

/// The file's text for `g`.
pub fn to_toml(g: &LearnGraph) -> Result<String, String> {
    to_toml_at(g, 1, &Layout::new())
}

/// The TOML text of a learn graph at a given version, with the canvas layout it was drawn with.
pub(super) fn to_toml_at(g: &LearnGraph, version: u32, layout: &Layout) -> Result<String, String> {
    let doc = Doc {
        name: g.name.clone(),
        version,
        layout: layout.clone(),
        node: g
            .nodes
            .iter()
            .map(|n| NodeDoc {
                id: n.id.clone(),
                kind: kind_name(n.kind).to_owned(),
                label: n.label.clone(),
            })
            .collect(),
        edge: g
            .edges
            .iter()
            .map(|e| EdgeDoc {
                from: e.from.clone(),
                to: e.to.clone(),
                when: e.when.clone(),
            })
            .collect(),
    };
    toml::to_string(&doc).map_err(|e| e.to_string())
}

/// The graph a file's text describes; an unknown node kind is an error.
pub fn from_toml(text: &str) -> Result<LearnGraph, String> {
    let doc: Doc = toml::from_str(text).map_err(|e| e.to_string())?;
    let nodes = doc
        .node
        .into_iter()
        .map(|n| {
            Ok(Node {
                kind: kind_of(&n.kind)?,
                id: n.id,
                label: n.label,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let edges = doc
        .edge
        .into_iter()
        .map(|e| Edge {
            from: e.from,
            to: e.to,
            when: e.when,
        })
        .collect();
    Ok(LearnGraph {
        name: doc.name,
        nodes,
        edges,
    })
}
