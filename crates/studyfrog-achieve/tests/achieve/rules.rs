//! The built-in rules, rule validation and the statistics invariants checked over random input.

use std::collections::{BTreeMap, BTreeSet};

use proptest::prelude::*;
use studyfrog_achieve::defaults::default_rules;
use studyfrog_achieve::stats::{Fact, compute_stats, streak_days};
use studyfrog_core::achievement::{AchievementScope, Metric, Rule, rule_problem};
use studyfrog_core::uid::Uid;

#[test]
fn the_built_in_achievements_are_valid_and_unique() {
    let rules = default_rules();
    assert!(rules.len() >= 6);
    let ids: BTreeSet<&str> = rules.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids.len(), rules.len());
    assert!(rules.iter().all(|r| rule_problem(r).is_none()));
    assert!(
        rules
            .iter()
            .any(|r| r.metric == Metric::StreakDays && r.threshold == 7)
    );
    assert!(
        rules
            .iter()
            .any(|r| r.metric == Metric::ItemsMastered && r.threshold == 100)
    );
}

#[test]
fn unusable_rules_are_explained() {
    let base = default_rules()
        .into_iter()
        .find(|r| r.metric == Metric::RunsFinished)
        .unwrap();
    let bad = |f: fn(&mut Rule)| {
        let mut r = base.clone();
        f(&mut r);
        rule_problem(&r).unwrap()
    };
    assert!(bad(|r| r.threshold = 0).contains("at least 1"));
    assert!(bad(|r| r.title = " ".into()).contains("title"));
    assert!(bad(|r| r.id = "two words".into()).contains("id"));
    assert!(bad(|r| r.scope = AchievementScope::Stack).contains("global"));
}

proptest! {
    #[test]
    fn a_streak_never_exceeds_the_days_with_reviews(list in prop::collection::vec(0_i64..40, 0..40), today in 0_i64..45) {
        let d: BTreeSet<i64> = list.into_iter().collect();
        prop_assert!(streak_days(&d, today) as usize <= d.len());
    }

    #[test]
    fn stack_statistics_add_up_to_the_global_ones(
        raw in prop::collection::vec((0_u128..12, 0_u8..3, 1_u8..5, 0_i64..20), 0..60)
    ) {
        let facts: Vec<Fact> = raw.iter().map(|(i, s, r, d)| Fact {
            item: Uid(*i),
            stack: (*s < 2).then(|| format!("s{s}")),
            rating: studyfrog_core::review::rating_from_value(*r).unwrap(),
            day: *d,
        }).collect();
        let (g, stacks) = compute_stats(&facts, &[], &[], 0, 20);
        let in_stacks: u32 = stacks.values().map(|s| s.items_rated).sum();
        let outside = facts.iter().filter(|f| f.stack.is_none()).count() as u32;
        prop_assert_eq!(g.items_rated, in_stacks + outside);
        let per: BTreeMap<_, _> = stacks.iter().map(|(k, s)| (k.clone(), s.easy_ratings)).collect();
        prop_assert!(per.values().sum::<u32>() <= g.easy_ratings);
    }
}
