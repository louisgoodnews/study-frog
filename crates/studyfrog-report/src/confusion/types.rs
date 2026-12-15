//! The inputs and output of the interference analysis: one item's facts and one confused pair.

/// What is known about an item that lapsed.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PairInput {
    /// The item, as a number.
    pub item: u64,
    /// Its group (stack).
    pub group: u32,
    /// Its words, hashed, sorted and without repeats (see `token_set`).
    pub tokens: Vec<u32>,
    /// Its tags, hashed, sorted and without repeats.
    pub tags: Vec<u32>,
    /// The items it links to, sorted.
    pub links: Vec<u64>,
    /// Days of its lapses (Again after the first review), sorted.
    pub lapse_days: Vec<i64>,
}

/// Two items that seem to interfere.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConfusionPair {
    /// One item.
    pub a: u64,
    /// The other.
    pub b: u64,
    /// Word overlap, 0 to 1.
    pub similarity: f32,
    /// Lapses of the two within the window of each other.
    pub co_lapses: u32,
    /// Tags both have.
    pub shared_tags: u32,
    /// One links to the other.
    pub linked: bool,
    /// Both are in the same group.
    pub same_group: bool,
    /// How strongly they seem to interfere.
    pub score: f32,
}
