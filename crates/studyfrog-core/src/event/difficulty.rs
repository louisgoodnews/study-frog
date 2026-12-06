//! How hard an item felt: the difficulty mark and its persisted names.

/// How hard the user found an item, marked while it is on screen. Separate from the rating, which
/// is about recall; this is about how the item felt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Difficulty {
    /// Easy.
    Easy,
    /// Neither.
    Medium,
    /// Difficult.
    Difficult,
}

/// Persisted and displayed name of a difficulty mark.
pub fn difficulty_name(d: Difficulty) -> &'static str {
    match d {
        Difficulty::Easy => "easy",
        Difficulty::Medium => "medium",
        Difficulty::Difficult => "difficult",
    }
}

/// Parse a persisted difficulty name.
pub fn difficulty_from_name(name: &str) -> Option<Difficulty> {
    match name {
        "easy" => Some(Difficulty::Easy),
        "medium" => Some(Difficulty::Medium),
        "difficult" => Some(Difficulty::Difficult),
        _ => None,
    }
}
