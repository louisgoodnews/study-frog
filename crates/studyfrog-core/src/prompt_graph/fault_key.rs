//! The catalogue key of each prompt graph fault and the named arguments its message takes (EPIC-095 R4). Like the
//! speech faults in `studyfrog-speech`, it is plain data, so the UI shows the message in the user's language.

use crate::prompt_graph::validate::GraphError;

/// The catalogue key of a graph fault, for example `prompt-graph-cycle`, and the arguments its message takes, as
/// `(name, value)` pairs.
pub fn key_and_args(e: &GraphError) -> (&'static str, Vec<(&'static str, String)>) {
    match e {
        GraphError::EmptyId => ("prompt-graph-empty-id", Vec::new()),
        GraphError::DuplicateId(node) => {
            ("prompt-graph-duplicate-id", vec![("node", node.clone())])
        }
        GraphError::UnknownNode(node) => {
            ("prompt-graph-unknown-node", vec![("node", node.clone())])
        }
        GraphError::UnknownPort { node, port } => (
            "prompt-graph-unknown-port",
            vec![("node", node.clone()), ("port", port.to_string())],
        ),
        GraphError::IncompatiblePorts { from, to } => (
            "prompt-graph-incompatible-ports",
            vec![("from", from.clone()), ("to", to.clone())],
        ),
        GraphError::InputTaken { node, .. } => {
            ("prompt-graph-input-taken", vec![("node", node.clone())])
        }
        GraphError::Cycle => ("prompt-graph-cycle", Vec::new()),
        GraphError::UnknownLibraryPrompt(id) => (
            "prompt-graph-unknown-library-prompt",
            vec![("id", id.clone())],
        ),
        GraphError::ConditionNeedsRule(node) => (
            "prompt-graph-condition-needs-rule",
            vec![("node", node.clone())],
        ),
        GraphError::RuleOnNonCondition(node) => (
            "prompt-graph-rule-on-non-condition",
            vec![("node", node.clone())],
        ),
        GraphError::NoTrigger => ("prompt-graph-no-trigger", Vec::new()),
        GraphError::Unreachable(node) => ("prompt-graph-unreachable", vec![("node", node.clone())]),
        GraphError::UnknownOption { node, key, option } => (
            "prompt-graph-unknown-option",
            vec![
                ("node", node.clone()),
                ("key", key.clone()),
                ("option", option.clone()),
            ],
        ),
        GraphError::BranchNeeded(node) => {
            ("prompt-graph-branch-needed", vec![("node", node.clone())])
        }
    }
}
