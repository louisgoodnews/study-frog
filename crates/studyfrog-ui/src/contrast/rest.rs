use super::*;

/// For each item: whether its chosen slot holds its own answer.
pub fn right(c: &Contrast) -> Vec<bool> {
    c.picks
        .iter()
        .enumerate()
        .map(|(i, p)| p.is_some_and(|k| c.order.get(k) == Some(&i)))
        .collect()
}

/// The words of `text` longer than three letters (lower case, each once) that none of `others` has.
pub fn own_words(text: &str, others: &[&str]) -> Vec<String> {
    let norm = |w: &str| {
        w.trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase()
    };
    let theirs: std::collections::HashSet<String> = others
        .iter()
        .flat_map(|o| o.split_whitespace().map(norm))
        .collect();
    let mut seen = std::collections::HashSet::new();
    text.split_whitespace()
        .map(norm)
        .filter(|w| w.chars().count() > 3 && !theirs.contains(w) && seen.insert(w.clone()))
        .collect()
}

/// Handle one message.
pub fn update(state: &mut State, m: ContrastMsg) -> Vec<Effect> {
    if let ContrastMsg::Open(uids) = m {
        return open(state, uids);
    }
    let seed = state.wall_ms as u64;
    let Some(c) = state.recall.contrast.as_mut() else {
        return Vec::new();
    };
    match m {
        ContrastMsg::Loaded(Ok(items)) => {
            c.busy = false;
            c.order = shuffled(items.len(), seed);
            c.picks = vec![None; items.len()];
            c.items = items;
        }
        ContrastMsg::Loaded(Err(e)) | ContrastMsg::Saved(Err(e)) => {
            c.busy = false;
            c.error = Some(e);
        }
        ContrastMsg::Pick(i, k) if i < c.picks.len() && k < c.order.len() && !c.checked => {
            c.picks[i] = Some(k)
        }
        ContrastMsg::Check if c.picks.iter().all(Option::is_some) => c.checked = true,
        ContrastMsg::Distinction(t) => c.distinction = t,
        ContrastMsg::Target(t) => c.target = t,
        ContrastMsg::Save if !c.busy && !c.distinction.trim().is_empty() => {
            c.busy = true;
            let save = ContrastSave {
                uids: c.uids.clone(),
                text: c.distinction.clone(),
                target: c.target,
            };
            return vec![effect(RecallEffect::SaveContrast(Box::new(save)))];
        }
        ContrastMsg::Saved(Ok(done)) => return saved(state, *done),
        ContrastMsg::Close => state.recall.contrast = None,
        _ => {}
    }
    Vec::new()
}

/// Starts a contrastive drill on the chosen items when their count is in the allowed range, and loads them, or reports an error.
pub(in crate::contrast) fn open(state: &mut State, uids: Vec<Uid>) -> Vec<Effect> {
    let (lo, hi) = CONTRAST_SIZE;
    if !(lo..=hi).contains(&uids.len()) {
        let text = format!("Choose {lo} to {hi} items for a contrastive drill.");
        notice(state, NoticeKind::Error, text);
        return Vec::new();
    }
    state.recall.contrast = Some(Contrast {
        uids: uids.clone(),
        busy: true,
        ..Contrast::default()
    });
    vec![effect(RecallEffect::LoadContrast(uids))]
}

/// Records the kept distinction, refreshes the vault and library, and reloads the browser selection.
pub(in crate::contrast) fn saved(state: &mut State, done: ContrastSaved) -> Vec<Effect> {
    let text = format!("Kept the distinction in {}.", done.written.join(", "));
    if let Some(c) = state.recall.contrast.as_mut() {
        c.busy = false;
        c.saved = Some(text.clone());
    }
    state.vault = Some(done.info);
    state.library.undo = Some(done.undo);
    state.library.stale = true;
    notice(state, NoticeKind::Info, text);
    crate::browse::reload(&state.browser.selection)
}
