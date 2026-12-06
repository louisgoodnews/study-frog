//! The syntax part of the FrogScript reference. The operator and control-flow entries are in
//! `wiki_topics_control`. Checked against the code by `tests/wiki.rs`, which also reads the keywords
//! from `token_keyword.rs`.

use crate::wiki::{Category, Topic, topic_entry as t};

/// Category of the syntax entries.
const S: Category = Category::Syntax;

/// The syntax entries.
pub const LANGUAGE: &[Topic] = &[
    t!(
        "from",
        S,
        "from stack \"<name>\" | from vault",
        "Collection",
        "Sets the source of the study items: one stack, or the whole vault.",
        "cards = from stack \"French\""
    ),
    t!(
        "stack",
        S,
        "stack \"<name>\"",
        "Collection",
        "Names one stack as the source, inside a pipeline such as from stack.",
        "from stack \"French\" | limit 10"
    ),
    t!(
        "type",
        S,
        "type \"<kind>\"",
        "Collection",
        "Keeps the items of one kind (note, card or question), as the type function does in a condition.",
        "from vault | type \"card\""
    ),
    t!(
        "where",
        S,
        "where <condition>",
        "Collection",
        "Keeps the items for which the condition is true.",
        "from vault | where familiarity < 0.7"
    ),
    t!(
        "set",
        S,
        "set <property> <value>",
        "Collection",
        "Changes a property of the items (priority, difficulty, status).",
        "from stack \"French\" | set priority \"high\""
    ),
    t!(
        "tag",
        S,
        "tag \"<name>\"",
        "Collection",
        "Adds a tag to the items.",
        "from stack \"French\" | tag \"exam\""
    ),
    t!(
        "untag",
        S,
        "untag \"<name>\"",
        "Collection",
        "Removes a tag from the items.",
        "from vault | untag \"old\""
    ),
    t!(
        "sort",
        S,
        "sort <property> [asc|desc]",
        "Collection",
        "Orders the items by a property, such as due or familiarity.",
        "from vault | sort due asc"
    ),
    t!(
        "limit",
        S,
        "limit <n>",
        "Collection",
        "Keeps the first n items.",
        "from vault | limit 20"
    ),
    t!(
        "select",
        S,
        "select <field>, <field>",
        "Table",
        "Shows only the named fields of each item.",
        "from vault | select title, due"
    ),
    t!(
        "export",
        S,
        "export note \"<path>\"",
        "Nothing",
        "Writes the items to a summary note or a CSV file.",
        "from vault | export note \"exports/week.md\""
    ),
    t!(
        "true",
        S,
        "true",
        "bool",
        "The boolean true, the result of a condition that holds.",
        "set flag true"
    ),
    t!(
        "false",
        S,
        "false",
        "bool",
        "The boolean false, the result of a condition that does not hold.",
        "set flag false"
    ),
    t!(
        "null",
        S,
        "null",
        "Nothing",
        "The empty value, for a field with nothing in it. Written null or None.",
        "x = null"
    ),
    t!(
        "literals",
        S,
        "\"text\" | 3 | 0.5 | f\"Hello {name}\"",
        "text or number",
        "Text in double quotes; whole and decimal numbers; f-strings put the value of a name in braces.",
        "log_info(f\"{len(cards)} cards\")"
    ),
];
