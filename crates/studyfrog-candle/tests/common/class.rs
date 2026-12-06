//! The four labels an answer can get, and the score cut-offs that choose one.

use Class::{OffTopic, Paraphrase, Partial};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Paraphrase,
    Partial,
    OffTopic,
    WrongFact,
}

pub fn verdict(v: f32) -> Class {
    if v >= 0.7 {
        Paraphrase
    } else if v >= 0.5 {
        Partial
    } else {
        OffTopic
    }
}
