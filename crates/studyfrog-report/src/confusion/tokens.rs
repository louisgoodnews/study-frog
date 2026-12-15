//! Hashing words and tags into sorted, unique sets that can be compared quickly.

/// FNV-1a hash of a word.
fn hash(word: &str) -> u32 {
    word.bytes().fold(0x811c_9dc5_u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

/// The words of a text (letters and digits, lower case, three characters or more), hashed, sorted, unique.
pub fn token_set(text: &str) -> Vec<u32> {
    let mut out: Vec<u32> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 3)
        .map(|w| hash(&w.to_lowercase()))
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// Hashed tag names, sorted and unique.
pub fn tag_set<'a>(tags: impl IntoIterator<Item = &'a str>) -> Vec<u32> {
    let mut out: Vec<u32> = tags.into_iter().map(|t| hash(&t.to_lowercase())).collect();
    out.sort_unstable();
    out.dedup();
    out
}
