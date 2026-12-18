use super::*;

/// Maps lower-case item titles, tags and links to item ids, for finding leech pairs.
struct Lookup {
    by_name: HashMap<String, u64>,
    tags: HashMap<Uid, Vec<String>>,
    links: HashMap<Uid, Vec<String>>,
}

/// Builds the title, tag and link lookup for a set of item facts in a vault session.
fn lookup(session: &VaultSession, facts: &[ItemFact]) -> Result<Lookup, StoreError> {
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

/// Builds the analysis input for one pair of items, resolving their links through the lookup.
fn pair_input(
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

/// The leeches and confusion pairs, strongest first.
pub fn leeches_of(
    session: &VaultSession,
    h: &History,
    samples: &[SessionSample],
) -> Result<(Vec<LeechRow>, Vec<PairRow>), StoreError> {
    let facts = load_item_facts(&session.conn)?;
    let mut folders: Vec<String> = facts
        .iter()
        .map(|f| f.stack_path.clone().unwrap_or_default())
        .collect();
    folders.sort();
    folders.dedup();
    let group = |f: &ItemFact| {
        folders
            .binary_search(&f.stack_path.clone().unwrap_or_default())
            .unwrap_or(0) as u32
    };
    let hist = histories(h);
    let mut time: HashMap<Uid, u64> = HashMap::new();
    for s in samples {
        *time.entry(s.item).or_default() += u64::from(s.item_ms);
    }
    let mem = load_all_mem_states(&session.conn)?;
    let inputs: Vec<LeechInput> = facts
        .iter()
        .enumerate()
        .filter_map(|(i, f)| {
            let (ratings, _) = hist.get(&f.uid)?;
            Some(LeechInput {
                item: i as u64,
                group: group(f),
                ratings: ratings.clone(),
                total_ms: time.get(&f.uid).copied().unwrap_or(0),
                stability: mem.get(&f.uid).map(|m| m.state.stability),
            })
        })
        .collect();
    let folder = |i: u64| facts[i as usize].stack_path.clone().unwrap_or_default();
    let leeches = find_leeches(&inputs, &leech_rules_default())
        .into_iter()
        .take(MAX_LEECHES)
        .map(|leech| LeechRow {
            uid: facts[leech.item as usize].uid,
            title: facts[leech.item as usize].title.clone(),
            folder: folder(leech.item),
            leech,
        })
        .collect();
    let rules = pair_rules_default();
    let l = lookup(session, &facts)?;
    let pair_inputs: Vec<PairInput> = facts
        .iter()
        .enumerate()
        .filter_map(|(i, f)| {
            let (_, lapses) = hist.get(&f.uid).filter(|x| x.1.len() >= rules.min_lapses)?;
            Some(pair_input(session, &l, i, f, group(f), lapses))
        })
        .collect();
    let named = |i: u64| (facts[i as usize].uid, facts[i as usize].title.clone());
    let pairs = confusion_pairs(&pair_inputs, &rules)
        .into_iter()
        .take(MAX_PAIRS)
        .map(|pair| PairRow {
            a: named(pair.a),
            b: named(pair.b),
            folders: (folder(pair.a), folder(pair.b)),
            pair,
        })
        .collect();
    Ok((leeches, pairs))
}
