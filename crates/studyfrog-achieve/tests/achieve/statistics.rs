//! Statistics kept for everything and for each stack.

use studyfrog_achieve::stats::{Mastered, compute_stats};
use studyfrog_core::review::Rating;
use studyfrog_core::uid::Uid;

use super::fact;

#[test]
fn statistics_are_kept_for_everything_and_for_each_stack() {
    let facts = [
        fact(1, Some("a"), Rating::Easy, 10),
        fact(1, Some("a"), Rating::Good, 11),
        fact(2, Some("a"), Rating::Easy, 11),
        fact(3, Some("b"), Rating::Good, 11),
        fact(4, None, Rating::Easy, 11),
    ];
    let mastered = [
        Mastered {
            item: Uid(1),
            stack: Some("a".into()),
        },
        Mastered {
            item: Uid(3),
            stack: Some("b".into()),
        },
        Mastered {
            item: Uid(9),
            stack: None,
        },
    ];
    let (g, stacks) = compute_stats(&facts, &mastered, &[], 4, 11);
    assert_eq!(
        (
            g.runs_finished,
            g.items_rated,
            g.easy_ratings,
            g.items_learned
        ),
        (4, 5, 3, 4)
    );
    assert_eq!((g.items_mastered, g.streak_days), (3, 2));
    let a = stacks["a"];
    assert_eq!(
        (
            a.items_rated,
            a.easy_ratings,
            a.items_learned,
            a.items_mastered,
            a.streak_days
        ),
        (3, 2, 2, 1, 2)
    );
    assert_eq!(stacks["b"].items_learned, 1);
    assert_eq!(
        stacks.len(),
        2,
        "items outside any stack only count globally"
    );
}
