//! The table of every format adapter, in the order the file dialog lists them.

use super::adapter::{Adapter, Example};
use super::readers::{anki, csv, json, ron, toml, zip};
use crate::xfer_layouts::{
    ANKI_LAYOUT, CSV_EXAMPLE, JSON_EXAMPLE, JSON_LAYOUT, PDF_LAYOUT, ZIP_LAYOUT,
};

/// Every adapter, in the order the file dialog lists them.
pub const ADAPTERS: [Adapter; 8] = [
    Adapter {
        name: "StudyFrog export (JSON)",
        extensions: &["json"],
        layout: JSON_LAYOUT,
        example: Some(Example {
            file: "studyfrog-example.json",
            text: JSON_EXAMPLE,
        }),
        read: json,
    },
    Adapter {
        name: "StudyFrog export (TOML)",
        extensions: &["toml"],
        layout: crate::xfer_toml::TOML_LAYOUT,
        example: Some(Example {
            file: "studyfrog-example.toml",
            text: crate::xfer_toml::TOML_EXAMPLE,
        }),
        read: toml,
    },
    Adapter {
        name: "StudyFrog export (RON)",
        extensions: &["ron"],
        layout: crate::xfer_ron::RON_LAYOUT,
        example: Some(Example {
            file: "studyfrog-example.ron",
            text: crate::xfer_ron::RON_EXAMPLE,
        }),
        read: ron,
    },
    Adapter {
        name: "StudyFrog export or Obsidian vault (zip)",
        extensions: &["zip"],
        layout: ZIP_LAYOUT,
        example: None,
        read: zip,
    },
    Adapter {
        name: "CSV or TSV cards",
        extensions: &["csv", "tsv", "txt"],
        layout: crate::xfer_layouts::CSV_LAYOUT,
        example: Some(Example {
            file: "studyfrog-example.csv",
            text: CSV_EXAMPLE,
        }),
        read: csv,
    },
    Adapter {
        name: "Anki package",
        extensions: &["apkg"],
        layout: ANKI_LAYOUT,
        example: None,
        read: anki,
    },
    Adapter {
        name: crate::xfer_pdf::PDF_NAME,
        extensions: &["pdf"],
        layout: PDF_LAYOUT,
        example: None,
        read: crate::xfer_pdf::from_pdf,
    },
    Adapter {
        name: "Markdown cards (one per ## heading) or one note",
        extensions: &["md"],
        layout: crate::xfer_markdown::MARKDOWN_LAYOUT,
        example: Some(Example {
            file: "studyfrog-example.md",
            text: crate::xfer_markdown::MARKDOWN_EXAMPLE,
        }),
        read: crate::xfer_markdown::from_markdown,
    },
];
