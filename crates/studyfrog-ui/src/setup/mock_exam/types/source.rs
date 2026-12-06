/// A lecture PDF of the vault that an exam can be made from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlideChoice {
    /// Vault-relative path.
    pub path: String,
    /// Its title.
    pub title: String,
}

/// Where an exam's text comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExamSource {
    /// The notes of a folder (the inbox when `None`).
    Notes(Option<String>),
    /// The text of a lecture PDF, by its vault path.
    Slide(String),
}
