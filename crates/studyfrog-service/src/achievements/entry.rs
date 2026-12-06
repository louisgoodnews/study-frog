//! One row of the achievements screen: an achievement's title, its progress and the stack it belongs to.

use studyfrog_achieve::evaluate::Progress;
use studyfrog_core::achievement::{Metric, Rule};
use studyfrog_core::time::UnixMs;

/// One achievement for the vault or for one stack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The rule's id.
    pub rule: String,
    /// Short name.
    pub title: String,
    /// What it takes.
    pub description: String,
    /// The stack's title for a stack achievement.
    pub stack: Option<String>,
    /// The stack's key (its uid as text) for a stack achievement, else empty.
    pub key: String,
    /// What the rule measures.
    pub metric: Metric,
    /// Current value of the metric.
    pub value: u32,
    /// What it takes.
    pub threshold: u32,
    /// When it was unlocked.
    pub unlocked: Option<UnixMs>,
}

/// The row of progress `p`, named after its rule in `rules` and its stack in `stacks` (key, title pairs).
pub(super) fn entry(rules: &[Rule], p: &Progress, stacks: &[(String, String)]) -> Entry {
    let rule = rules.iter().find(|r| r.id == p.rule);
    Entry {
        rule: p.rule.clone(),
        title: rule.map_or_else(|| p.rule.clone(), |r| r.title.clone()),
        description: rule.map(|r| r.description.clone()).unwrap_or_default(),
        stack: (!p.key.is_empty()).then(|| {
            stacks
                .iter()
                .find(|(k, _)| *k == p.key)
                .map_or_else(|| p.key.clone(), |(_, t)| t.clone())
        }),
        key: p.key.clone(),
        metric: rule.map_or(Metric::ItemsRated, |r| r.metric),
        value: p.value,
        threshold: p.threshold,
        unlocked: p.unlocked,
    }
}
