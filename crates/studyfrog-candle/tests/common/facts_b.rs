//! The remaining five facts, four answers each.

use super::class::Class;
use Class::{OffTopic, Paraphrase, Partial, WrongFact};

/// (reference, answer, class) for facts seven to eleven.
pub const FACTS_B: [(&str, &str, Class); 20] = [
    (
        "Gravity pulls objects towards the centre of the earth",
        "objects are attracted towards the earth's centre by gravity",
        Paraphrase,
    ),
    (
        "Gravity pulls objects towards the centre of the earth",
        "gravity is a force",
        Partial,
    ),
    (
        "Gravity pulls objects towards the centre of the earth",
        "the opera was sung in Italian",
        OffTopic,
    ),
    (
        "Gravity pulls objects towards the centre of the earth",
        "gravity pushes objects away from the earth",
        WrongFact,
    ),
    (
        "A noun is a word that names a person, place or thing",
        "nouns are words for people, places and things",
        Paraphrase,
    ),
    (
        "A noun is a word that names a person, place or thing",
        "a noun is a kind of word",
        Partial,
    ),
    (
        "A noun is a word that names a person, place or thing",
        "the river flooded in spring",
        OffTopic,
    ),
    (
        "A noun is a word that names a person, place or thing",
        "a verb is a word that names an action",
        WrongFact,
    ),
    (
        "Insulin lowers the level of sugar in the blood",
        "the hormone insulin brings blood glucose down",
        Paraphrase,
    ),
    (
        "Insulin lowers the level of sugar in the blood",
        "insulin is a hormone",
        Partial,
    ),
    (
        "Insulin lowers the level of sugar in the blood",
        "the train leaves at noon",
        OffTopic,
    ),
    (
        "Insulin lowers the level of sugar in the blood",
        "insulin raises the level of sugar in the blood",
        WrongFact,
    ),
    (
        "Supply and demand determine the price of goods",
        "prices of goods are set by how much is offered and wanted",
        Paraphrase,
    ),
    (
        "Supply and demand determine the price of goods",
        "prices matter in a shop",
        Partial,
    ),
    (
        "Supply and demand determine the price of goods",
        "the cat sat on the mat",
        OffTopic,
    ),
    (
        "Supply and demand determine the price of goods",
        "the weather determines the price of goods",
        WrongFact,
    ),
    (
        "The Pythagorean theorem relates the sides of a right triangle",
        "in a right triangle the squares of the two short sides add up to the square of the long side",
        Paraphrase,
    ),
    (
        "The Pythagorean theorem relates the sides of a right triangle",
        "it is about triangles",
        Partial,
    ),
    (
        "The Pythagorean theorem relates the sides of a right triangle",
        "enzymes speed up reactions",
        OffTopic,
    ),
    (
        "The Pythagorean theorem relates the sides of a right triangle",
        "the Pythagorean theorem relates the sides of a circle",
        WrongFact,
    ),
];
