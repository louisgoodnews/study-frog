//! The inputs to a comparison and the result it produces.

use super::verdict::Verdict;

/// What is compared.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Comparison<'a> {
    /// The reference answer.
    pub reference: &'a str,
    /// What the user typed.
    pub answer: &'a str,
    /// Other acceptable answers.
    pub accepted: &'a [String],
    /// Key points the answer should contain.
    pub rubric: &'a [String],
    /// Score at which the answer counts as correct.
    pub min_score: f32,
}

/// The result of a comparison.
#[derive(Debug, Clone, PartialEq)]
pub struct Score {
    /// 0 to 1.
    pub value: f32,
    /// The judgement.
    pub verdict: Verdict,
    /// Per rubric point: was it covered?
    pub rubric_hits: Vec<bool>,
}
