//! The data types of the familiarity report: one item, one stack or subject, and the whole report.

use studyfrog_core::uid::Uid;

/// One item of the report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamRow {
    /// The item.
    pub uid: Uid,
    /// Its title.
    pub title: String,
    /// Its familiarity in percent.
    pub percent: u8,
    /// The inputs behind the value, in words.
    pub drivers: String,
}

/// A stack or a subject with its roll-up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamGroup {
    /// Its name.
    pub name: String,
    /// Its folder for a stack; empty for a subject.
    pub folder: String,
    /// The roll-up in percent, `None` when no item has a history.
    pub percent: Option<u8>,
    /// Items in it.
    pub items: usize,
    /// The least familiar items.
    pub least: Vec<FamRow>,
}

/// The whole report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamReport {
    /// Items per tenth of the scale (0-9 %, 10-19 %, ... 90-100 %).
    pub spread: [u32; 10],
    /// Items with no history yet.
    pub unscored: usize,
    /// Per stack.
    pub stacks: Vec<FamGroup>,
    /// Per subject.
    pub subjects: Vec<FamGroup>,
}
