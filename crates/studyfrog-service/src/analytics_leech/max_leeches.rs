use super::*;

/// Leeches shown at most.
pub const MAX_LEECHES: usize = 50;

/// Confusion pairs shown at most.
pub const MAX_PAIRS: usize = 30;

/// A leech with what the screen shows of it.
#[derive(Debug, Clone, PartialEq)]
pub struct LeechRow {
    /// The item.
    pub uid: Uid,
    /// Its title.
    pub title: String,
    /// The folder of its stack (`""` for a loose item).
    pub folder: String,
    /// The diagnosis.
    pub leech: LeechItem,
}

/// A confusion pair with what the screen shows of it.
#[derive(Debug, Clone, PartialEq)]
pub struct PairRow {
    /// The first item and its title.
    pub a: (Uid, String),
    /// The second item and its title.
    pub b: (Uid, String),
    /// The folders of their stacks.
    pub folders: (String, String),
    /// The diagnosis.
    pub pair: ConfusionPair,
}

/// The day number of `ms` (Unix milliseconds) in the local offset `offset` minutes from UTC.
pub(super) fn day_of(ms: i64, offset: i32) -> i64 {
    (ms + i64::from(offset) * 60_000).div_euclid(86_400_000)
}

/// Ratings and lapse days of each item, in order.
pub(super) fn histories(h: &History) -> HashMap<Uid, (Vec<Rating>, Vec<i64>)> {
    let mut by: HashMap<Uid, (Vec<Rating>, Vec<i64>)> = HashMap::new();
    for r in h.rows {
        let e = by.entry(r.item).or_default();
        if r.rating == Rating::Again && !e.0.is_empty() {
            let day = day_of(r.at_ms, (h.offset_of)(r.at_ms));
            if e.1.last() != Some(&day) {
                e.1.push(day);
            }
        }
        e.0.push(r.rating);
    }
    by
}

/// The words of an item's file without its front matter, or none when it cannot be read.
pub(super) fn words(session: &VaultSession, f: &ItemFact) -> Vec<u32> {
    let text = std::fs::read_to_string(session.root.join(&f.path)).unwrap_or_default();
    let body = text
        .strip_prefix("---")
        .and_then(|t| t.split_once("\n---").map(|x| x.1))
        .unwrap_or(&text);
    token_set(&format!("{} {body}", f.title))
}

/// The lowercase file name of a Markdown path, without its `.md` extension.
pub(super) fn stem(path: &str) -> String {
    let file = path.rsplit('/').next().unwrap_or(path);
    file.trim_end_matches(".md").to_lowercase()
}

/// Lookup tables from titles to item numbers, and the tags and links of each item.
pub(super) struct Lookup {
    pub(super) by_name: HashMap<String, u64>,
    pub(super) tags: HashMap<Uid, Vec<String>>,
    pub(super) links: HashMap<Uid, Vec<String>>,
}

/// Builds the lookup tables for the vault `facts`; fails when the store cannot be read.
pub(super) fn lookup(session: &VaultSession, facts: &[ItemFact]) -> Result<Lookup, StoreError> {
    let mut by_name = HashMap::new();
    for (i, f) in facts.iter().enumerate() {
        by_name.insert(f.title.to_lowercase(), i as u64);
        by_name.insert(stem(&f.path), i as u64);
    }
    let mut tags: HashMap<Uid, Vec<String>> = HashMap::new();
    for (u, t) in load_all_tags(&session.conn)? {
        tags.entry(u).or_default().push(t);
    }
    let mut links: HashMap<Uid, Vec<String>> = HashMap::new();
    for (u, t) in load_all_links(&session.conn)? {
        links.entry(u).or_default().push(t.to_lowercase());
    }
    Ok(Lookup {
        by_name,
        tags,
        links,
    })
}

/// Builds the input of one item for the leech analysis, with its links, tags and tokens.
pub(super) fn pair_input(
    session: &VaultSession,
    l: &Lookup,
    i: usize,
    f: &ItemFact,
    group: u32,
    lapses: &[i64],
) -> PairInput {
    let mut links: Vec<u64> = l
        .links
        .get(&f.uid)
        .into_iter()
        .flatten()
        .filter_map(|t| l.by_name.get(t.split('#').next().unwrap_or(t)).copied())
        .collect();
    links.sort_unstable();
    links.dedup();
    let tags = l.tags.get(&f.uid).map(Vec::as_slice).unwrap_or_default();
    PairInput {
        item: i as u64,
        group,
        tokens: words(session, f),
        tags: tag_set(tags.iter().map(String::as_str)),
        links,
        lapse_days: lapses.to_vec(),
    }
}
