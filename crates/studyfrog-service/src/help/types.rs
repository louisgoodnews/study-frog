//! The data types of the help pages: the section tree, the pages, page references and search hits.

/// Where a supplied page sits in the page tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    /// What StudyFrog is and the first steps.
    Start,
    /// One how-to per screen.
    Screens,
    /// FAQ, glossary and the details.
    Reference,
}

/// The sections of the tree in order, with their names.
pub const SECTIONS: [(Section, &str); 3] = [
    (Section::Start, "Start"),
    (Section::Screens, "Screens"),
    (Section::Reference, "Reference"),
];

/// A page that comes with StudyFrog (read-only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HelpPage {
    /// Stable id, the file name in `docs/help/` without `.md`.
    pub id: &'static str,
    /// Where it is listed.
    pub section: Section,
    /// The Markdown, starting with `# Title`.
    pub text: &'static str,
}

/// A page the user wrote, from `wiki/<file>.md` in the vault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserPage {
    /// The file name without `.md`.
    pub file: String,
    /// The Markdown.
    pub text: String,
}

/// Which page: a supplied one by id or a user page by file name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageRef {
    /// A supplied page.
    Supplied(String),
    /// A page in `wiki/`.
    User(String),
}

/// One search result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    /// The page.
    pub page: PageRef,
    /// Its title.
    pub title: String,
    /// The line that matched, or the start of the page when the title matched.
    pub snippet: String,
}

/// Most search results.
pub const MAX_HITS: usize = 30;
