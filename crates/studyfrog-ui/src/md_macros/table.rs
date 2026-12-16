//! The table of every text macro, in the order the hint lists them.

use super::base::Macro;
use crate::md_macros_more as m;

/// Every macro, in the order the hint lists them.
pub const MACROS: &[Macro] = &[
    Macro {
        name: "table",
        usage: "{table} or {table:3x4}",
        help: "A table: columns by body rows",
        expand: m::table,
    },
    Macro {
        name: "toc",
        usage: "{toc}",
        help: "The table of contents of the note",
        expand: m::toc,
    },
    Macro {
        name: "code",
        usage: "{code} or {code:python}",
        help: "A code block, with a language",
        expand: m::code,
    },
    Macro {
        name: "quote",
        usage: "{quote}",
        help: "A quotation",
        expand: m::quote,
    },
    Macro {
        name: "image",
        usage: "{image}",
        help: "Choose a picture to add",
        expand: m::image,
    },
    Macro {
        name: "color",
        usage: "{color:red}",
        help: "Coloured text",
        expand: m::colour,
    },
    Macro {
        name: "rule",
        usage: "{rule}",
        help: "Horizontal dividing rule (---)",
        expand: m::rule,
    },
    Macro {
        name: "header",
        usage: "{header:2} or {h:3}",
        help: "Section heading with level",
        expand: m::header,
    },
    Macro {
        name: "h",
        usage: "{h:2}",
        help: "Shorthand heading",
        expand: m::header,
    },
    Macro {
        name: "arrow_right",
        usage: "{arrow_right} or {->}",
        help: "Right arrow (->)",
        expand: m::arrow_right,
    },
    Macro {
        name: "->",
        usage: "{->}",
        help: "Right arrow shorthand",
        expand: m::arrow_right,
    },
    Macro {
        name: "arrow_left",
        usage: "{arrow_left} or {<-}",
        help: "Left arrow (<-)",
        expand: m::arrow_left,
    },
    Macro {
        name: "<-",
        usage: "{<-}",
        help: "Left arrow shorthand",
        expand: m::arrow_left,
    },
    Macro {
        name: "hide",
        usage: "{hide} or {spoiler}",
        help: "Hidden answer drawer",
        expand: m::hide,
    },
    Macro {
        name: "spoiler",
        usage: "{spoiler}",
        help: "Collapsible spoiler",
        expand: m::hide,
    },
    Macro {
        name: "panel",
        usage: "{panel} or {panel:WARNING}",
        help: "Callout note or warning block",
        expand: m::panel,
    },
    Macro {
        name: "callout",
        usage: "{callout}",
        help: "Callout block",
        expand: m::panel,
    },
    Macro {
        name: "link",
        usage: "{link} or {link:https://...}",
        help: "Markdown link template",
        expand: m::link,
    },
    Macro {
        name: "bold",
        usage: "{bold:text} or {b:text}",
        help: "Bold text (**text**)",
        expand: m::bold,
    },
    Macro {
        name: "b",
        usage: "{b:text}",
        help: "Bold text shorthand",
        expand: m::bold,
    },
    Macro {
        name: "italic",
        usage: "{italic:text} or {i:text}",
        help: "Italic text (*text*)",
        expand: m::italic,
    },
    Macro {
        name: "i",
        usage: "{i:text}",
        help: "Italic text shorthand",
        expand: m::italic,
    },
    Macro {
        name: "graph",
        usage: "{graph:Topic}",
        help: "Mermaid flowchart diagram template",
        expand: m::graph,
    },
];
