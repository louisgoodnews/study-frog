//! The TOML shape of a prompt graph file, and its conversion to and from the core model.

use serde::{Deserialize, Serialize};
use studyfrog_core::prompt_graph::{Edge, Node, NodeSource, PromptGraph};

use super::names::{kind_name, kind_of};
use crate::error::{ConfigError, config_error};

/// A prompt graph file as TOML is read and written. Unknown keys are errors.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawGraph {
    /// The name the prompt is saved under.
    pub name: String,
    /// The nodes, written as `[[node]]` tables.
    #[serde(default)]
    pub node: Vec<RawNode>,
    /// The edges, written as `[[edge]]` tables.
    #[serde(default)]
    pub edge: Vec<RawEdge>,
}

/// One node as TOML has it: exactly one of `library` and `text` must be set.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawNode {
    /// The id, unique in the graph.
    pub id: String,
    /// The kind, as `kind_name` writes it.
    pub kind: String,
    /// The id of a library prompt, for a library node.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub library: Option<String>,
    /// The user's own text, for a blank node.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// One edge as TOML has it.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawEdge {
    /// The id of the node the edge leaves.
    pub from: String,
    /// The output port index on `from`.
    pub from_port: usize,
    /// The id of the node the edge enters.
    pub to: String,
    /// The input port index on `to`.
    pub to_port: usize,
}

/// The core graph for a file as read. Fails on an unknown kind, or a node without exactly one source.
pub fn from_raw(raw: RawGraph) -> Result<PromptGraph, ConfigError> {
    let nodes = raw
        .node
        .into_iter()
        .map(node_of)
        .collect::<Result<Vec<Node>, ConfigError>>()?;
    let edges = raw.edge.into_iter().map(edge_of).collect();
    Ok(PromptGraph {
        name: raw.name,
        nodes,
        edges,
    })
}

/// The TOML shape of a core graph, ready to be written.
pub fn to_raw(graph: &PromptGraph) -> RawGraph {
    RawGraph {
        name: graph.name.clone(),
        node: graph.nodes.iter().map(raw_node_of).collect(),
        edge: graph.edges.iter().map(raw_edge_of).collect(),
    }
}

/// A node as the core model has it, from its TOML shape.
fn node_of(raw: RawNode) -> Result<Node, ConfigError> {
    let kind = kind_of(&raw.kind)
        .ok_or_else(|| config_error(None, format!("unknown node kind `{}`", raw.kind)))?;
    let source = match (raw.library, raw.text) {
        (Some(id), None) => NodeSource::Library(id),
        (None, Some(text)) => NodeSource::Blank(text),
        _ => {
            return Err(config_error(
                None,
                format!("node `{}` needs exactly one of `library` or `text`", raw.id),
            ));
        }
    };
    Ok(Node {
        id: raw.id,
        kind,
        source,
    })
}

/// An edge as the core model has it, from its TOML shape.
fn edge_of(raw: RawEdge) -> Edge {
    Edge {
        from: raw.from,
        from_port: raw.from_port,
        to: raw.to,
        to_port: raw.to_port,
    }
}

/// A node as its TOML shape.
fn raw_node_of(node: &Node) -> RawNode {
    let (library, text) = match &node.source {
        NodeSource::Library(id) => (Some(id.clone()), None),
        NodeSource::Blank(text) => (None, Some(text.clone())),
    };
    RawNode {
        id: node.id.clone(),
        kind: kind_name(node.kind).to_owned(),
        library,
        text,
    }
}

/// An edge as its TOML shape.
fn raw_edge_of(edge: &Edge) -> RawEdge {
    RawEdge {
        from: edge.from.clone(),
        from_port: edge.from_port,
        to: edge.to.clone(),
        to_port: edge.to_port,
    }
}
