//! The text a node of the Builder canvas shows: its kind and what it holds (EPIC-095 slice 3). The words come from the
//! catalogue; the text the user typed is shown as written, cut to its first line and a short length.

use studyfrog_core::prompt_graph::{Node, NodeKind, NodeSource, SourceRule};

use crate::model::ui_language::{LangState, label};

/// The most characters of a blank node's text the canvas shows.
const TEXT_CHARS: usize = 26;

/// The kind of a node, as the catalogue names it.
pub fn kind_text(lang: &LangState, kind: NodeKind) -> String {
    let key = match kind {
        NodeKind::Trigger => "graph-canvas-kind-trigger",
        NodeKind::Action => "graph-canvas-kind-action",
        NodeKind::Condition => "graph-canvas-kind-condition",
        NodeKind::Task => "graph-canvas-kind-task",
    };
    label(lang, key).into_owned()
}

/// What a node holds: the id of its library prompt, the first line of its text, or the file type a condition tests.
pub fn source_text(lang: &LangState, node: &Node) -> String {
    match &node.source {
        NodeSource::Library { id, .. } => id.clone(),
        NodeSource::Blank(text) => blank_text(lang, text),
        NodeSource::Rule(rule) => label(lang, rule_key(*rule)).into_owned(),
    }
}

/// The first non-empty line of the text, cut to [`TEXT_CHARS`] characters; a fixed label when the text is empty.
fn blank_text(lang: &LangState, text: &str) -> String {
    let line = text.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or_default();
    if line.is_empty() {
        return label(lang, "graph-canvas-blank-empty").into_owned();
    }
    line.chars().take(TEXT_CHARS).collect()
}

/// The catalogue key of a file type.
pub fn rule_key(rule: SourceRule) -> &'static str {
    match rule {
        SourceRule::Code => "graph-canvas-rule-code",
        SourceRule::Markdown => "graph-canvas-rule-markdown",
        SourceRule::Pdf => "graph-canvas-rule-pdf",
        SourceRule::Csv => "graph-canvas-rule-csv",
        SourceRule::Other => "graph-canvas-rule-other",
    }
}
