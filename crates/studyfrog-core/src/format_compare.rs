//! The opt-in format comparison (STORY-0260; EPIC-082 research report, section 5). Pure: a deck's items get a
//! rehearsal format by a seeded, counterbalanced assignment. Nothing here assigns a learner type, and nothing picks
//! a format unless the user has turned the comparison on for the deck.

use crate::uid::Uid;

/// Fewest scored items per format before any benefit figure is shown.
pub const MIN_ARM_SAMPLE: usize = 20;

/// The formats the comparison assigns. Each is a retrieval format except `Match`, which is recognition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ComparedFormat {
    /// Flip the card and recall (retrieval).
    Flip,
    /// Type the answer (retrieval).
    Type,
    /// Fill the blanks (retrieval).
    Cloze,
    /// Pair tiles (recognition).
    Match,
}

/// Every format the comparison can assign, in a fixed order.
pub const COMPARED_FORMATS: [ComparedFormat; 4] = [
    ComparedFormat::Flip,
    ComparedFormat::Type,
    ComparedFormat::Cloze,
    ComparedFormat::Match,
];

/// The persisted word of a format.
pub fn compared_format_name(f: ComparedFormat) -> &'static str {
    match f {
        ComparedFormat::Flip => "flip",
        ComparedFormat::Type => "type",
        ComparedFormat::Cloze => "cloze",
        ComparedFormat::Match => "match",
    }
}

/// The format for a persisted word; `None` for an unknown word.
pub fn compared_format_from_name(name: &str) -> Option<ComparedFormat> {
    COMPARED_FORMATS
        .into_iter()
        .find(|f| compared_format_name(*f) == name)
}

/// The format an item is presented in, given the format it was assigned and whether its text has cloze gaps.
/// `None` when a run cannot present that format for the item: match is a round of its own, and a cloze needs gaps.
/// Such an item is not logged in the comparison.
pub fn presented_format(assigned: ComparedFormat, has_gaps: bool) -> Option<ComparedFormat> {
    match assigned {
        ComparedFormat::Flip | ComparedFormat::Type => Some(assigned),
        ComparedFormat::Cloze => has_gaps.then_some(ComparedFormat::Cloze),
        ComparedFormat::Match => None,
    }
}

/// Whether a presented format is answered by typing (type and cloze). Flip is answered by flipping the card.
pub fn is_typed_format(f: ComparedFormat) -> bool {
    matches!(f, ComparedFormat::Type | ComparedFormat::Cloze)
}

/// One step of SplitMix64: a small, well-mixed generator that needs no crate.
fn splitmix_next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Assign a format to each item, counterbalanced and seeded.
///
/// Items are taken in uid order (so the input order does not matter) and split into blocks of `formats.len()`.
/// Each full block gets every format exactly once, in a permutation drawn from `seed`. The last, partial block
/// gets the first formats of its own permutation. So over the whole deck no format is more than one item ahead
/// of another, and the same seed and item set always give the same assignment.
pub fn assign_formats(
    items: &[Uid],
    formats: &[ComparedFormat],
    seed: u64,
) -> Vec<(Uid, ComparedFormat)> {
    if formats.is_empty() {
        return Vec::new();
    }
    let mut sorted: Vec<Uid> = items.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    let mut state = seed;
    let mut out = Vec::with_capacity(sorted.len());
    for block in sorted.chunks(formats.len()) {
        let mut perm = formats.to_vec();
        for i in (1..perm.len()).rev() {
            let j = (splitmix_next(&mut state) % (i as u64 + 1)) as usize;
            perm.swap(i, j);
        }
        out.extend(block.iter().copied().zip(perm));
    }
    out
}

#[cfg(test)]
mod tests;
