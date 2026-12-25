//! The table of every text macro, in the order the hint lists them.

use super::base::Macro;
use crate::md_macros_more as m;

/// Every macro, in the order the hint lists them.
pub const MACROS: &[Macro] = &[
    Macro {
        name: "table",
        usage: "{table} or {table:3x4}",
        help: "ui-editor-macro-table-help",
        expand: m::table,
    },
    Macro {
        name: "toc",
        usage: "{toc}",
        help: "ui-editor-macro-toc-help",
        expand: m::toc,
    },
    Macro {
        name: "code",
        usage: "{code} or {code:python}",
        help: "ui-editor-macro-code-help",
        expand: m::code,
    },
    Macro {
        name: "quote",
        usage: "{quote}",
        help: "ui-editor-macro-quote-help",
        expand: m::quote,
    },
    Macro {
        name: "image",
        usage: "{image}",
        help: "ui-editor-macro-image-help",
        expand: m::image,
    },
    Macro {
        name: "color",
        usage: "{color:red}",
        help: "ui-editor-macro-color-help",
        expand: m::colour,
    },
    Macro {
        name: "rule",
        usage: "{rule}",
        help: "ui-editor-macro-rule-help",
        expand: m::rule,
    },
    Macro {
        name: "header",
        usage: "{header:2} or {h:3}",
        help: "ui-editor-macro-header-help",
        expand: m::header,
    },
    Macro {
        name: "h",
        usage: "{h:2}",
        help: "ui-editor-macro-h-help",
        expand: m::header,
    },
    Macro {
        name: "arrow_right",
        usage: "{arrow_right} or {->}",
        help: "ui-editor-macro-arrow-right-help",
        expand: m::arrow_right,
    },
    Macro {
        name: "->",
        usage: "{->}",
        help: "ui-editor-macro-arrow-right-short-help",
        expand: m::arrow_right,
    },
    Macro {
        name: "arrow_left",
        usage: "{arrow_left} or {<-}",
        help: "ui-editor-macro-arrow-left-help",
        expand: m::arrow_left,
    },
    Macro {
        name: "<-",
        usage: "{<-}",
        help: "ui-editor-macro-arrow-left-short-help",
        expand: m::arrow_left,
    },
    Macro {
        name: "hide",
        usage: "{hide} or {spoiler}",
        help: "ui-editor-macro-hide-help",
        expand: m::hide,
    },
    Macro {
        name: "spoiler",
        usage: "{spoiler}",
        help: "ui-editor-macro-spoiler-help",
        expand: m::hide,
    },
    Macro {
        name: "panel",
        usage: "{panel} or {panel:WARNING}",
        help: "ui-editor-macro-panel-help",
        expand: m::panel,
    },
    Macro {
        name: "callout",
        usage: "{callout}",
        help: "ui-editor-macro-callout-help",
        expand: m::panel,
    },
    Macro {
        name: "link",
        usage: "{link} or {link:https://...}",
        help: "ui-editor-macro-link-help",
        expand: m::link,
    },
    Macro {
        name: "bold",
        usage: "{bold:text} or {b:text}",
        help: "ui-editor-macro-bold-help",
        expand: m::bold,
    },
    Macro {
        name: "b",
        usage: "{b:text}",
        help: "ui-editor-macro-b-help",
        expand: m::bold,
    },
    Macro {
        name: "italic",
        usage: "{italic:text} or {i:text}",
        help: "ui-editor-macro-italic-help",
        expand: m::italic,
    },
    Macro {
        name: "i",
        usage: "{i:text}",
        help: "ui-editor-macro-i-help",
        expand: m::italic,
    },
    Macro {
        name: "graph",
        usage: "{graph:Topic}",
        help: "ui-editor-macro-graph-help",
        expand: m::graph,
    },
];
