//! The first six facts, four answers each.

use super::class::Class;
use Class::{OffTopic, Paraphrase, Partial, WrongFact};

/// (reference, answer, class) for facts one to six.
pub const FACTS_A: [(&str, &str, Class); 24] = [
    (
        "The mitochondria is the powerhouse of the cell",
        "it produces most of the cell's energy",
        Paraphrase,
    ),
    (
        "The mitochondria is the powerhouse of the cell",
        "the mitochondria is part of the cell",
        Partial,
    ),
    (
        "The mitochondria is the powerhouse of the cell",
        "the capital of France is Paris",
        OffTopic,
    ),
    (
        "The mitochondria is the powerhouse of the cell",
        "the nucleus is the powerhouse of the cell",
        WrongFact,
    ),
    (
        "Paris is the capital of France",
        "France's capital city is Paris",
        Paraphrase,
    ),
    (
        "Paris is the capital of France",
        "Paris is a big city",
        Partial,
    ),
    (
        "Paris is the capital of France",
        "photosynthesis converts light to energy",
        OffTopic,
    ),
    (
        "Paris is the capital of France",
        "Lyon is the capital of France",
        WrongFact,
    ),
    (
        "Water boils at 100 degrees Celsius at sea level",
        "at sea level water reaches its boiling point at 100 C",
        Paraphrase,
    ),
    (
        "Water boils at 100 degrees Celsius at sea level",
        "water gets hot when heated",
        Partial,
    ),
    (
        "Water boils at 100 degrees Celsius at sea level",
        "the heart pumps blood around the body",
        OffTopic,
    ),
    (
        "Water boils at 100 degrees Celsius at sea level",
        "water boils at 50 degrees Celsius at sea level",
        WrongFact,
    ),
    (
        "Photosynthesis converts light into chemical energy",
        "plants turn sunlight into stored sugar energy",
        Paraphrase,
    ),
    (
        "Photosynthesis converts light into chemical energy",
        "plants need light",
        Partial,
    ),
    (
        "Photosynthesis converts light into chemical energy",
        "the treaty of Versailles ended the war",
        OffTopic,
    ),
    (
        "Photosynthesis converts light into chemical energy",
        "photosynthesis converts chemical energy into light",
        WrongFact,
    ),
    (
        "The heart pumps blood around the body",
        "it moves blood through the body",
        Paraphrase,
    ),
    (
        "The heart pumps blood around the body",
        "the heart is an organ",
        Partial,
    ),
    (
        "The heart pumps blood around the body",
        "bananas are yellow",
        OffTopic,
    ),
    (
        "The heart pumps blood around the body",
        "the lungs pump blood around the body",
        WrongFact,
    ),
    (
        "The French Revolution began in 1789",
        "the revolution in France started in 1789",
        Paraphrase,
    ),
    (
        "The French Revolution began in 1789",
        "there was a revolution in France",
        Partial,
    ),
    (
        "The French Revolution began in 1789",
        "sodium is a soft metal",
        OffTopic,
    ),
    (
        "The French Revolution began in 1789",
        "the French Revolution began in 1889",
        WrongFact,
    ),
];
