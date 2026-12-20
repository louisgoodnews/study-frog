//! One `[[node]]` table of a prompt graph file: its TOML shape, and its conversion to and from the core node.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use studyfrog_core::prompt_graph::{Node, NodeSource};

use super::names::{kind_name, kind_of, rule_name, rule_of};
use crate::error::{ConfigError, config_error};

/// One node as TOML has it: exactly one of `library`, `text` and `rule` is set. `picks` is only for a library node.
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
    /// The choices the user changed on a library node, as parameter key to option name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub picks: BTreeMap<String, String>,
    /// The user's own text, for a blank node.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The file type a condition tests, as `rule_name` writes it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    /// The left edge in whole world units, when the user placed the node. Written with `y`, or not at all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<i32>,
    /// The top edge in whole world units, when the user placed the node. Written with `x`, or not at all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<i32>,
}

/// A node as the core model has it, from its TOML shape.
pub(super) fn node_of(raw: RawNode) -> Result<Node, ConfigError> {
    let kind = kind_of(&raw.kind)
        .ok_or_else(|| config_error(None, format!("unknown node kind `{}`", raw.kind)))?;
    let source = source_of(&raw)?;
    let position = position_of(&raw)?;
    Ok(Node {
        id: raw.id,
        kind,
        source,
        position,
    })
}

/// The position a node was placed at: both `x` and `y`, or neither (`None`, which the layout places).
fn position_of(raw: &RawNode) -> Result<Option<(i32, i32)>, ConfigError> {
    match (raw.x, raw.y) {
        (Some(x), Some(y)) => Ok(Some((x, y))),
        (None, None) => Ok(None),
        _ => Err(config_error(
            None,
            format!("node `{}` needs both `x` and `y`, or neither", raw.id),
        )),
    }
}

/// The source a node holds, from its TOML shape. Exactly one of `library`, `text` and `rule`; `picks` only with
/// `library`.
fn source_of(raw: &RawNode) -> Result<NodeSource, ConfigError> {
    match (&raw.library, &raw.text, &raw.rule) {
        (Some(id), None, None) => Ok(NodeSource::Library {
            id: id.clone(),
            picks: raw.picks.clone(),
        }),
        (None, Some(text), None) if raw.picks.is_empty() => Ok(NodeSource::Blank(text.clone())),
        (None, None, Some(rule)) if raw.picks.is_empty() => rule_of(rule)
            .map(NodeSource::Rule)
            .ok_or_else(|| config_error(None, format!("unknown rule `{rule}`"))),
        _ => Err(config_error(
            None,
            format!(
                "node `{}` needs exactly one of `library`, `text` or `rule`, and `picks` only with `library`",
                raw.id
            ),
        )),
    }
}

/// A node as its TOML shape.
pub(super) fn raw_node_of(node: &Node) -> RawNode {
    let mut raw = RawNode {
        id: node.id.clone(),
        kind: kind_name(node.kind).to_owned(),
        library: None,
        picks: BTreeMap::new(),
        text: None,
        rule: None,
        x: node.position.map(|(x, _)| x),
        y: node.position.map(|(_, y)| y),
    };
    match &node.source {
        NodeSource::Library { id, picks } => {
            raw.library = Some(id.clone());
            raw.picks = picks.clone();
        }
        NodeSource::Blank(text) => raw.text = Some(text.clone()),
        NodeSource::Rule(rule) => raw.rule = Some(rule_name(*rule).to_owned()),
    }
    raw
}
