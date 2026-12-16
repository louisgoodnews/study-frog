//! The types of a vault's teachers and subjects, and the name of the file they are kept in.

/// File name in the vault root.
pub const SUBJECTS_FILE: &str = "subjects.toml";

/// A subject and the teacher who teaches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subject {
    /// Name, unique in the vault.
    pub name: String,
    /// The teacher's name, if the subject has one.
    pub teacher: Option<String>,
}

/// Every teacher and subject of a vault.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SubjectBook {
    /// Teacher names, unique.
    pub teachers: Vec<String>,
    /// Subjects, unique by name.
    pub subjects: Vec<Subject>,
}
