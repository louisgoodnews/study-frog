#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The scoring contract, checked on the lexical runtime and on a second, hand-made runtime.

mod bands;
mod contract;
mod properties;
mod runtimes;

use studyfrog_slm::lexical::Lexical;
use studyfrog_slm::score::{Comparison, Score, score_answer};

fn cmp<'a>(reference: &'a str, answer: &'a str) -> Comparison<'a> {
    Comparison {
        reference,
        answer,
        accepted: &[],
        rubric: &[],
        min_score: 0.7,
    }
}

fn lexical(reference: &str, answer: &str) -> Score {
    score_answer(&Lexical, &cmp(reference, answer)).unwrap()
}
