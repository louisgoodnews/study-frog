//! The labelled answers as one table: the two halves are copied into it at compile time.

use super::class::Class;
use super::facts_a::FACTS_A;
use super::facts_b::FACTS_B;

/// (reference, answer, class): eleven facts, four answers each.
pub const SET: [(&str, &str, Class); 44] = {
    const A_LEN: usize = 24;
    let mut out = [("", "", Class::Paraphrase); 44];
    let mut i = 0;
    while i < A_LEN {
        out[i] = FACTS_A[i];
        i += 1;
    }
    while i < 44 {
        out[i] = FACTS_B[i - A_LEN];
        i += 1;
    }
    out
};
