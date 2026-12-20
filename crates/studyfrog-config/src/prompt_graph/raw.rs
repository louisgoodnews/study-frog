//! The TOML shape of a prompt graph file, and its conversion to and from the core model.

use serde::{Deserialize, Serialize};
use studyfrog_core::prompt_graph::{Edge, PromptGraph};

use super::raw_node::{RawNode, node_of, raw_node_of};
use crate::error::ConfigError;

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

/// The core graph for a file as read. Fails on an unknown kind or rule, or a node without exactly one source.
pub fn from_raw(raw: RawGraph) -> Result<PromptGraph, ConfigError> {
    let nodes = raw
        .node
        .into_iter()
        .map(node_of)
        .collect::<Result<Vec<_>, ConfigError>>()?;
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

/// An edge as the core model has it, from its TOML shape.
fn edge_of(raw: RawEdge) -> Edge {
    Edge {
        from: raw.from,
        from_port: raw.from_port,
        to: raw.to,
        to_port: raw.to_port,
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
