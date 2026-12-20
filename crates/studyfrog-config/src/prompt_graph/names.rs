//! The words a prompt graph file uses for the kind of a node and for the rule of a condition.

use studyfrog_core::prompt_graph::{NodeKind, SourceRule};

/// The word a node kind is written as in a prompt graph file.
pub fn kind_name(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Trigger => "trigger",
        NodeKind::Action => "action",
        NodeKind::Condition => "condition",
        NodeKind::Task => "task",
    }
}

/// The node kind that a word in a prompt graph file names, if it names one.
pub fn kind_of(name: &str) -> Option<NodeKind> {
    match name {
        "trigger" => Some(NodeKind::Trigger),
        "action" => Some(NodeKind::Action),
        "condition" => Some(NodeKind::Condition),
        "task" => Some(NodeKind::Task),
        _ => None,
    }
}

/// The word a source rule is written as in a prompt graph file (`rule = "code"`).
pub fn rule_name(rule: SourceRule) -> &'static str {
    match rule {
        SourceRule::Code => "code",
        SourceRule::Markdown => "markdown",
        SourceRule::Pdf => "pdf",
        SourceRule::Csv => "csv",
        SourceRule::Other => "other",
    }
}

/// The source rule that a word in a prompt graph file names, if it names one.
pub fn rule_of(name: &str) -> Option<SourceRule> {
    match name {
        "code" => Some(SourceRule::Code),
        "markdown" => Some(SourceRule::Markdown),
        "pdf" => Some(SourceRule::Pdf),
        "csv" => Some(SourceRule::Csv),
        "other" => Some(SourceRule::Other),
        _ => None,
    }
}
