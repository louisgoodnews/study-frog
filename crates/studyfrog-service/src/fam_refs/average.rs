//! Averages over references: an item's value over the stacks that hold it, and its overall familiarity.

use std::collections::HashMap;

use studyfrog_core::uid::Uid;

use super::types::{RefScore, RefView};

/// The average of the values, `None` for none.
pub fn average_over(values: impl IntoIterator<Item = f32>) -> Option<f32> {
    let (sum, n) = values
        .into_iter()
        .fold((0.0_f32, 0_u32), |(s, n), v| (s + v, n + 1));
    (n > 0).then(|| sum / n as f32)
}

/// The value of every item that has one, as the average over its references.
pub fn item_averages(scores: &[RefScore]) -> HashMap<Uid, f32> {
    let mut by_item: HashMap<Uid, Vec<f32>> = HashMap::new();
    for s in scores {
        if let Some(f) = s.fam {
            by_item.entry(s.uid).or_default().push(f.value);
        }
    }
    by_item
        .into_iter()
        .filter_map(|(uid, v)| average_over(v).map(|a| (uid, a)))
        .collect()
}

/// The average familiarity of an item over its references (0 to 1) and the average FSRS difficulty.
pub fn overall(refs: &[RefView]) -> (Option<f32>, Option<f32>) {
    let fam = average_over(refs.iter().filter_map(|r| r.value));
    (fam, average_over(refs.iter().filter_map(|r| r.difficulty)))
}
