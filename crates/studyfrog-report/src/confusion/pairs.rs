//! The strongest confused pairs among a set of items.

use super::*;

/// Pairs of items that lapse close together and are alike, tagged alike or linked; the strongest first.
pub fn confusion_pairs(items: &[PairInput], rules: &PairRules) -> Vec<ConfusionPair> {
    let mut cand: Vec<&PairInput> = items
        .iter()
        .filter(|i| i.lapse_days.len() >= rules.min_lapses)
        .collect();
    cand.sort_by(|a, b| {
        b.lapse_days
            .len()
            .cmp(&a.lapse_days.len())
            .then(a.item.cmp(&b.item))
    });
    cand.truncate(rules.max_candidates);
    let mut out: Vec<ConfusionPair> = Vec::new();
    for (i, a) in cand.iter().enumerate() {
        out.extend(cand[i + 1..].iter().filter_map(|b| judge(a, b, rules)));
    }
    out.sort_by(|x, y| {
        y.score
            .total_cmp(&x.score)
            .then((x.a, x.b).cmp(&(y.a, y.b)))
    });
    out
}
