//! The `graph-run` entries of the key registry: running a prompt graph from the prompt run (EPIC-095 slice 5).
//! Generated from `locales/en/common.ftl`.

use super::{KeyEntry, entry};

/// Registry entries of the `common` area, the graph run.
pub const GRAPH_RUN: &[KeyEntry] = &[
    entry("graph-run-heading", "Run a prompt graph", "common"),
    entry("graph-run-path-label", "Graph file (TOML)", "common"),
    entry("graph-run-path-hint", "/path/to/graph.toml", "common"),
    entry("graph-run-load", "Load graph", "common"),
    entry(
        "graph-run-load-hint",
        "Reads the graph file. It runs with the file to attach, if there is one.",
        "common",
    ),
    entry("graph-run-loaded", "Graph: { $name }", "common"),
    entry(
        "graph-run-branch-needed",
        "No file is attached: choose the branch of the condition { $node }.",
        "common",
    ),
    entry("graph-run-branch-first", "First branch", "common"),
    entry("graph-run-branch-second", "Second branch", "common"),
    entry("graph-run-no-path", "Choose a graph file first.", "common"),
    entry("graph-run-no-graph", "Load a graph first.", "common"),
    entry(
        "graph-run-branch-first-hint",
        "Takes the first branch of the condition for this run.",
        "common",
    ),
    entry(
        "graph-run-branch-second-hint",
        "Takes the second branch of the condition for this run.",
        "common",
    ),
];
