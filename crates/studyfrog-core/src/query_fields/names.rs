//! The names of the fields: the table of field words, lookup by name, and the closest name to a typo.

use crate::query::Field;

/// Every field and the word that names it.
pub const FIELDS: [(Field, &str); 17] = [
    (Field::Text, "text"),
    (Field::Title, "title"),
    (Field::Type, "type"),
    (Field::Status, "status"),
    (Field::Stack, "stack"),
    (Field::Subject, "subject"),
    (Field::Teacher, "teacher"),
    (Field::Tag, "tag"),
    (Field::Priority, "priority"),
    (Field::Difficulty, "difficulty"),
    (Field::Familiarity, "familiarity"),
    (Field::Due, "due"),
    (Field::Reviews, "reviews"),
    (Field::Created, "created"),
    (Field::Updated, "updated"),
    (Field::Path, "path"),
    (Field::Key, "key"),
];

/// The field a word names (without regard to case).
pub fn field_by_name(name: &str) -> Option<Field> {
    let lower = name.to_lowercase();
    FIELDS.iter().find(|(_, n)| *n == lower).map(|(f, _)| *f)
}

/// The word that names a field.
pub fn field_name(f: Field) -> &'static str {
    FIELDS.iter().find(|(x, _)| *x == f).map_or("", |(_, n)| n)
}

/// The edit distance between two strings, counted in characters.
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let keep = row[j + 1];
            row[j + 1] = (prev + usize::from(ca != cb)).min(row[j] + 1).min(keep + 1);
            prev = keep;
        }
    }
    row[b.len()]
}

/// The field whose name is within two edits of `name`, if any.
pub fn suggest(name: &str) -> Option<&'static str> {
    let lower = name.to_lowercase();
    FIELDS
        .iter()
        .map(|(_, n)| (*n, distance(&lower, n)))
        .filter(|(_, d)| *d <= 2)
        .min_by_key(|(_, d)| *d)
        .map(|(n, _)| n)
}
