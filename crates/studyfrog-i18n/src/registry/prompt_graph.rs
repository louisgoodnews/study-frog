//! The `prompt` entries of the key registry: the faults of a prompt graph (EPIC-095). Their English text is in the
//! `common` file of the English catalogue.

use super::{KeyEntry, entry};

/// Registry entries of the prompt graph faults.
pub const PROMPT_GRAPH: &[KeyEntry] = &[
    entry("prompt-graph-empty-id", "A node has no id.", "prompt"),
    entry(
        "prompt-graph-duplicate-id",
        "Two nodes share the id { $node }.",
        "prompt",
    ),
    entry(
        "prompt-graph-unknown-node",
        "An edge names the node { $node }, which the graph does not have.",
        "prompt",
    ),
    entry(
        "prompt-graph-unknown-port",
        "The node { $node } has no port { $port }.",
        "prompt",
    ),
    entry(
        "prompt-graph-incompatible-ports",
        "{ $from } and { $to } have ports of different types, so they cannot be joined.",
        "prompt",
    ),
    entry(
        "prompt-graph-input-taken",
        "Two edges feed the same input of { $node }.",
        "prompt",
    ),
    entry(
        "prompt-graph-cycle",
        "The edges form a loop, so the prompt would never finish.",
        "prompt",
    ),
    entry(
        "prompt-graph-unknown-library-prompt",
        "The prompt library has no prompt named { $id }.",
        "prompt",
    ),
    entry(
        "prompt-graph-condition-needs-rule",
        "The condition { $node } needs a rule: a condition cannot hold a library prompt or text.",
        "prompt",
    ),
    entry(
        "prompt-graph-rule-on-non-condition",
        "{ $node } holds a rule, but only a condition can.",
        "prompt",
    ),
    entry(
        "prompt-graph-no-trigger",
        "The prompt has no trigger, so nothing starts it.",
        "prompt",
    ),
    entry(
        "prompt-graph-unreachable",
        "{ $node } is not reached from a trigger, so it would be left out of the prompt.",
        "prompt",
    ),
    entry(
        "prompt-graph-unknown-option",
        "{ $node } picks { $option } for { $key }, which the library does not offer.",
        "prompt",
    ),
    entry(
        "prompt-graph-branch-needed",
        "The condition { $node } has no file to check its rule against, and no branch was picked.",
        "prompt",
    ),
];
