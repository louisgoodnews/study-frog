#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Achievement statistics and unlocking.

#[path = "achieve/rules.rs"]
mod rules;
#[path = "achieve/statistics.rs"]
mod statistics;

use std::collections::BTreeSet;

use studyfrog_achieve::evaluate::{Unlock, new_unlocks, progress};
use studyfrog_achieve::stats::{Fact, compute_stats, streak_days};
use studyfrog_core::achievement::{AchievementScope, Metric, Rule};
use studyfrog_core::review::Rating;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;

fn fact(item: u128, stack: Option<&str>, rating: Rating, day: i64) -> Fact {
    Fact {
        item: Uid(item),
        stack: stack.map(str::to_owned),
        rating,
        day,
    }
}

fn days(list: &[i64]) -> BTreeSet<i64> {
    list.iter().copied().collect()
}

#[test]
fn a_streak_counts_back_from_today_or_yesterday() {
    assert_eq!(streak_days(&days(&[]), 10), 0);
    assert_eq!(streak_days(&days(&[8, 9, 10]), 10), 3);
    assert_eq!(
        streak_days(&days(&[7, 8, 9]), 10),
        3,
        "yesterday still counts: today is not over"
    );
    assert_eq!(
        streak_days(&days(&[6, 7, 8]), 10),
        0,
        "two days without a review break it"
    );
    assert_eq!(
        streak_days(&days(&[5, 6, 8, 9, 10]), 10),
        3,
        "a gap ends the count"
    );
    assert_eq!(streak_days(&days(&[10]), 10), 1);
}

#[test]
fn a_stack_without_history_still_shows_its_goals() {
    let (_, stacks) = compute_stats(&[], &[], &["empty".to_owned()], 0, 5);
    assert_eq!(
        stacks["empty"],
        studyfrog_core::achievement::Stats::default()
    );
}

#[test]
fn a_rule_unlocks_once_and_stack_rules_unlock_per_stack() {
    let rules = vec![
        Rule {
            id: "easy-2".into(),
            title: "T".into(),
            description: String::new(),
            scope: AchievementScope::Global,
            metric: Metric::EasyRatings,
            threshold: 2,
        },
        Rule {
            id: "learned-2".into(),
            title: "S".into(),
            description: String::new(),
            scope: AchievementScope::Stack,
            metric: Metric::ItemsLearned,
            threshold: 2,
        },
    ];
    let facts = [
        fact(1, Some("a"), Rating::Easy, 1),
        fact(2, Some("a"), Rating::Easy, 1),
        fact(3, Some("b"), Rating::Good, 1),
    ];
    let (g, stacks) = compute_stats(&facts, &[], &[], 0, 1);
    let p = progress(&rules, &g, &stacks, &[]);
    let fresh: Vec<(&str, &str)> = new_unlocks(&p)
        .iter()
        .map(|x| (x.rule.as_str(), x.key.as_str()))
        .collect();
    assert_eq!(
        fresh,
        [("easy-2", ""), ("learned-2", "a")],
        "stack b has only one item"
    );

    let known = [Unlock {
        rule: "easy-2".into(),
        key: String::new(),
        at: UnixMs(5),
    }];
    let p = progress(&rules, &g, &stacks, &known);
    assert_eq!(
        new_unlocks(&p).len(),
        1,
        "already unlocked rules do not unlock again"
    );
    assert_eq!(p[0].unlocked, Some(UnixMs(5)));
}
