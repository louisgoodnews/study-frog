//! Deciding whether two items interfere, and how strongly.

use super::*;

/// The confused pair of two items, or none when they do not lapse together or share nothing of their look, tags or links.
pub(super) fn judge(a: &PairInput, b: &PairInput, r: &PairRules) -> Option<ConfusionPair> {
    let co = co_lapses(&a.lapse_days, &b.lapse_days, r.window_days);
    if co < r.min_co_lapses {
        return None;
    }
    let similarity = jaccard(&a.tokens, &b.tokens);
    let shared_tags = common(&a.tags, &b.tags) as u32;
    let linked = a.links.binary_search(&b.item).is_ok() || b.links.binary_search(&a.item).is_ok();
    if similarity < r.min_similarity && shared_tags == 0 && !linked {
        return None;
    }
    let context = 0.25 * shared_tags.min(2) as f32 + if linked { 0.5 } else { 0.0 };
    Some(ConfusionPair {
        a: a.item.min(b.item),
        b: a.item.max(b.item),
        similarity,
        co_lapses: co,
        shared_tags,
        linked,
        same_group: a.group == b.group,
        score: co as f32 * (similarity + context),
    })
}
