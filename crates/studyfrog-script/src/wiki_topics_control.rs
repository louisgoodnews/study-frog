//! Operator and control-flow entries of the FrogScript reference, in the format of `wiki_topics`.

use crate::wiki::{Category, Topic, topic_entry as t};

/// Category of the operator entries.
const O: Category = Category::Operators;
/// Category of the control-flow entries.
const C: Category = Category::ControlFlow;

/// The operator and control-flow entries.
pub const OPERATORS_AND_CONTROL: &[Topic] = &[
    t!(
        "==",
        O,
        "a == b",
        "bool",
        "True when the two values are equal.",
        "if priority == \"high\":"
    ),
    t!(
        "!=",
        O,
        "a != b",
        "bool",
        "True when the two values differ.",
        "if status != \"done\":"
    ),
    t!(
        "<",
        O,
        "a < b",
        "bool",
        "True when a is less than b. The same for <=, > and >=.",
        "where familiarity < 0.5"
    ),
    t!(
        "arithmetic",
        O,
        "a + b | a - b | a * b | a / b | a % b",
        "number",
        "Add, subtract, multiply, divide and take the remainder. A unary minus negates.",
        "total = 3 * 4 + 1"
    ),
    t!(
        "and",
        O,
        "a and b",
        "bool",
        "True when both sides are true.",
        "where type \"card\" and tag \"exam\""
    ),
    t!(
        "or",
        O,
        "a or b",
        "bool",
        "True when either side is true.",
        "where priority \"high\" or familiarity < 0.3"
    ),
    t!(
        "not",
        O,
        "not a",
        "bool",
        "True when the value is false.",
        "where not tag \"done\""
    ),
    t!(
        "if",
        C,
        "if <condition>:",
        "Nothing",
        "Runs the indented block when the condition holds. Followed by elif and else.",
        "if familiarity < 0.5:\n    priority = \"high\""
    ),
    t!(
        "elif",
        C,
        "elif <condition>:",
        "Nothing",
        "Another condition, checked when the if above was false.",
        "elif familiarity < 0.8:\n    priority = \"medium\""
    ),
    t!(
        "else",
        C,
        "else:",
        "Nothing",
        "The block that runs when no condition above held.",
        "else:\n    priority = \"low\""
    ),
    t!(
        "for",
        C,
        "for <name> in <collection>:",
        "Nothing",
        "Runs the indented block once for each item of the collection.",
        "for stack in vault.stacks:\n    log_info(stack.name)"
    ),
    t!(
        "in",
        C,
        "for <name> in <collection>",
        "Nothing",
        "Used in a for loop to name the collection to walk through.",
        "for item in items:"
    ),
    t!(
        "def",
        C,
        "def <name>(<parameters>):",
        "Nothing",
        "Declares a function. A parameter may have a default value.",
        "def prioritize(min=0.6):\n    items | where familiarity < min"
    ),
    t!(
        "return",
        C,
        "return <value>",
        "any",
        "Ends the function and gives the value back.",
        "def double(x):\n    return x * 2"
    ),
];
