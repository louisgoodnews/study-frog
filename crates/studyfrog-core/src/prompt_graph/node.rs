//! A node of a prompt graph: its kind, what it holds, and the ports its kind offers.

use std::collections::BTreeMap;

use crate::prompt_graph::SourceRule;

/// What a node does in the prompt (EPIC-095): what starts it, what the model is asked to do, which branch runs, or a
/// step with its own output format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    /// Starts the prompt, with the file or topic the user gives.
    Trigger,
    /// Asks the model to do something with the source, for example to write questions.
    Action,
    /// Routes the source to one of two branches, for example "if the source is code".
    Condition,
    /// A step with its own output format, for example a CSV of questions.
    Task,
}

/// What a node holds: a prompt-library entry, the text the user wrote in a blank node, or, for a condition, the rule it
/// tests. A condition holds a rule and nothing else; `validate_structure` checks that.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeSource {
    /// A library prompt. `id` is its file name without `.md`. `picks` holds the choices the user changed, as parameter
    /// key to option name; a key that is not listed takes the library's default option.
    Library {
        /// The id of the library prompt.
        id: String,
        /// The changed choices, as parameter key to option name.
        picks: BTreeMap<String, String>,
    },
    /// Text the user typed. It is kept as written; Markdown formatting is applied when the prompt is saved.
    Blank(String),
    /// The file type a condition tests (DEC-0106 Q5).
    Rule(SourceRule),
}

/// The type of a port. An edge may join two ports only when their types are equal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortType {
    /// The material the prompt works on: a file, a topic or a branch of the source.
    Source,
    /// Prompt text produced by a step.
    Text,
}

/// The ports one kind of node offers. Port indices in an edge refer to these lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortSpec {
    /// The input ports, in order.
    pub inputs: &'static [PortType],
    /// The output ports, in order.
    pub outputs: &'static [PortType],
}

/// A node: an id unique in its graph, its kind, what it holds, and where the user placed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    /// The id, unique in the graph. Edges name nodes by this id.
    pub id: String,
    /// What the node does.
    pub kind: NodeKind,
    /// The library prompt or the blank text the node holds.
    pub source: NodeSource,
    /// The top-left corner in whole world units, when the user placed the node (DEC-0114). `None` leaves it to the layout.
    pub position: Option<(i32, i32)>,
}

/// The ports of a kind of node. A trigger has one source output; an action turns a source into text; a condition
/// routes a source to one of two source outputs; a task turns text into text.
pub fn ports_of(kind: NodeKind) -> PortSpec {
    match kind {
        NodeKind::Trigger => PortSpec {
            inputs: &[],
            outputs: &[PortType::Source],
        },
        NodeKind::Action => PortSpec {
            inputs: &[PortType::Source],
            outputs: &[PortType::Text],
        },
        NodeKind::Condition => PortSpec {
            inputs: &[PortType::Source],
            outputs: &[PortType::Source, PortType::Source],
        },
        NodeKind::Task => PortSpec {
            inputs: &[PortType::Text],
            outputs: &[PortType::Text],
        },
    }
}
