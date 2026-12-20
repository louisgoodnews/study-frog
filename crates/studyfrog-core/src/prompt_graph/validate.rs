//! Checks of a prompt graph before it is saved or run: unique ids, edges between existing and compatible ports, no
//! input fed twice, no cycle, every node reached from a trigger, and library nodes that name a known prompt.

use crate::prompt_graph::cycle::has_cycle;
use crate::prompt_graph::reach::check_reachable;
use crate::prompt_graph::{Edge, Node, NodeKind, NodeSource, PromptGraph, ports_of};

/// A fault in a prompt graph. Each variant names the node or edge at fault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphError {
    /// A node has an empty id.
    EmptyId,
    /// Two nodes share an id.
    DuplicateId(String),
    /// An edge names a node id that the graph does not have.
    UnknownNode(String),
    /// An edge names a port index that the node's kind does not offer.
    UnknownPort {
        /// The node that has the port.
        node: String,
        /// The port index that does not exist.
        port: usize,
    },
    /// An edge joins two ports of different types.
    IncompatiblePorts {
        /// The node the edge leaves.
        from: String,
        /// The node the edge enters.
        to: String,
    },
    /// Two edges feed the same input port.
    InputTaken {
        /// The node whose input is taken.
        node: String,
        /// The input port that is fed twice.
        port: usize,
    },
    /// The edges form a loop.
    Cycle,
    /// A library node names a prompt that the library does not have.
    UnknownLibraryPrompt(String),
    /// A condition holds no rule: it holds a library prompt or text, or nothing.
    ConditionNeedsRule(String),
    /// A node that is not a condition holds a rule.
    RuleOnNonCondition(String),
    /// The graph has no trigger, so nothing starts the prompt.
    NoTrigger,
    /// A node that no trigger reaches through the edges, so it would be left out of the prompt.
    Unreachable(String),
    /// A library node names a choice, or an option of a choice, that the library does not have.
    UnknownOption {
        /// The id of the library node.
        node: String,
        /// The parameter key the user picked.
        key: String,
        /// The option name the user picked.
        option: String,
    },
    /// A condition has no file to match its rule against, and no branch was picked for it.
    BranchNeeded(String),
}

/// Checks the structure of a graph and returns the first fault found: ids, the sources of each kind, edges, the cycle
/// check, then reachability from a trigger.
pub fn validate_structure(graph: &PromptGraph) -> Result<(), GraphError> {
    check_ids(graph)?;
    check_sources(graph)?;
    check_edges(graph)?;
    if has_cycle(graph) {
        return Err(GraphError::Cycle);
    }
    check_reachable(graph)
}

/// Checks that every library node names a prompt that `known` accepts. The caller passes the library's own lookup, so
/// this crate does not depend on the service that holds the library.
pub fn check_library_refs(
    graph: &PromptGraph,
    known: impl Fn(&str) -> bool,
) -> Result<(), GraphError> {
    let missing = graph.nodes.iter().find_map(|node| match &node.source {
        NodeSource::Library { id, .. } if !known(id) => Some(id.clone()),
        _ => None,
    });
    match missing {
        Some(id) => Err(GraphError::UnknownLibraryPrompt(id)),
        None => Ok(()),
    }
}

/// Every node has a non-empty id, and no id appears on two nodes.
fn check_ids(graph: &PromptGraph) -> Result<(), GraphError> {
    for (i, node) in graph.nodes.iter().enumerate() {
        if node.id.is_empty() {
            return Err(GraphError::EmptyId);
        }
        if graph.nodes[..i].iter().any(|other| other.id == node.id) {
            return Err(GraphError::DuplicateId(node.id.clone()));
        }
    }
    Ok(())
}

/// A condition holds a rule and no library prompt or text; no other kind holds a rule (DEC-0106 Q1).
fn check_sources(graph: &PromptGraph) -> Result<(), GraphError> {
    for node in &graph.nodes {
        let is_rule = matches!(node.source, NodeSource::Rule(_));
        match (node.kind == NodeKind::Condition, is_rule) {
            (true, false) => return Err(GraphError::ConditionNeedsRule(node.id.clone())),
            (false, true) => return Err(GraphError::RuleOnNonCondition(node.id.clone())),
            _ => {}
        }
    }
    Ok(())
}

/// Every edge names existing nodes and ports of one type, and no input port is fed by two edges.
fn check_edges(graph: &PromptGraph) -> Result<(), GraphError> {
    let mut fed: Vec<(&str, usize)> = Vec::new();
    for edge in &graph.edges {
        check_edge(graph, edge)?;
        if fed.contains(&(edge.to.as_str(), edge.to_port)) {
            return Err(GraphError::InputTaken {
                node: edge.to.clone(),
                port: edge.to_port,
            });
        }
        fed.push((edge.to.as_str(), edge.to_port));
    }
    Ok(())
}

/// One edge: both ends exist, both port indices are offered by their kinds, and the port types are equal. The editor
/// calls this before it adds an edge (EPIC-095 slice 4).
pub fn check_edge(graph: &PromptGraph, edge: &Edge) -> Result<(), GraphError> {
    let from = find(graph, &edge.from)?;
    let to = find(graph, &edge.to)?;
    let out_spec = ports_of(from.kind);
    let in_spec = ports_of(to.kind);
    let out = out_spec
        .outputs
        .get(edge.from_port)
        .ok_or_else(|| GraphError::UnknownPort {
            node: edge.from.clone(),
            port: edge.from_port,
        })?;
    let input = in_spec
        .inputs
        .get(edge.to_port)
        .ok_or_else(|| GraphError::UnknownPort {
            node: edge.to.clone(),
            port: edge.to_port,
        })?;
    if out != input {
        return Err(GraphError::IncompatiblePorts {
            from: edge.from.clone(),
            to: edge.to.clone(),
        });
    }
    Ok(())
}

/// The node with this id.
fn find<'a>(graph: &'a PromptGraph, id: &str) -> Result<&'a Node, GraphError> {
    graph
        .nodes
        .iter()
        .find(|n| n.id == id)
        .ok_or_else(|| GraphError::UnknownNode(id.to_owned()))
}
