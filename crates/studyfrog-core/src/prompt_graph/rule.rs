//! The closed list of file types a condition can test (DEC-0106 Q5), and the rule that gives a file's type from its
//! name. No model is asked: the type is read from the extension.

/// The type of a source file, which a condition tests. Each file has exactly one type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceRule {
    /// Source code, by its extension.
    Code,
    /// Markdown text (`.md`, `.markdown`).
    Markdown,
    /// A PDF document (`.pdf`).
    Pdf,
    /// A comma-separated table (`.csv`).
    Csv,
    /// Any file whose extension is none of the above, or that has no extension.
    Other,
}

/// The extensions, in lower case, that count as source code.
const CODE_EXTENSIONS: &[&str] = &[
    "c", "cpp", "cs", "go", "h", "hpp", "java", "js", "jsx", "kt", "php", "py", "rb", "rs", "sh",
    "sql", "swift", "ts", "tsx",
];

/// The type of a file, from the extension of its name. The extension is matched without regard to case.
pub fn rule_of_file(name: &str) -> SourceRule {
    let ext = name
        .rsplit_once('.')
        .map_or("", |(_, e)| e)
        .to_ascii_lowercase();
    match ext.as_str() {
        "md" | "markdown" => SourceRule::Markdown,
        "pdf" => SourceRule::Pdf,
        "csv" => SourceRule::Csv,
        e if CODE_EXTENSIONS.contains(&e) => SourceRule::Code,
        _ => SourceRule::Other,
    }
}
