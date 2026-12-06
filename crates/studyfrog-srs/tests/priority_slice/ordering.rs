//! Monotonicity of the priority components, and ranking and slicing of cards.

use studyfrog_srs::priority_slice::{
    calculate_effective_priority, default_priority_weights, rank_by_priority, slice_by_budget,
};

#[test]
fn monotonicity_of_components() {
    let weights = default_priority_weights();

    // Higher user priority -> higher score
    let s1 = calculate_effective_priority(0.2, 0.5, 0.5, &weights);
    let s2 = calculate_effective_priority(0.8, 0.5, 0.5, &weights);
    assert!(s2 > s1);

    // Lower retrievability (higher forgetting risk) -> higher urgency score
    let r_fresh = calculate_effective_priority(0.5, 0.9, 0.5, &weights);
    let r_decayed = calculate_effective_priority(0.5, 0.2, 0.5, &weights);
    assert!(r_decayed > r_fresh);

    // Lower familiarity (newer card) -> higher urgency score
    let f_mature = calculate_effective_priority(0.5, 0.5, 0.9, &weights);
    let f_novel = calculate_effective_priority(0.5, 0.5, 0.1, &weights);
    assert!(f_novel > f_mature);
}

#[derive(Debug, Clone, PartialEq)]
struct MockCard {
    id: u32,
    priority: f64,
    retrievability: f64,
    familiarity: f64,
}

#[test]
fn ranking_and_slicing() {
    let weights = default_priority_weights();
    let mut cards = vec![
        MockCard {
            id: 1, // low priority, high retention, mature -> lowest urgency
            priority: 0.1,
            retrievability: 0.95,
            familiarity: 0.9,
        },
        MockCard {
            id: 2, // high priority, low retention -> highest urgency
            priority: 0.9,
            retrievability: 0.1,
            familiarity: 0.1,
        },
        MockCard {
            id: 3, // medium
            priority: 0.5,
            retrievability: 0.5,
            familiarity: 0.5,
        },
    ];

    rank_by_priority(&mut cards, |c| {
        calculate_effective_priority(c.priority, c.retrievability, c.familiarity, &weights)
    });

    assert_eq!(cards[0].id, 2);
    assert_eq!(cards[1].id, 3);
    assert_eq!(cards[2].id, 1);

    // Budget slicing
    let sliced = slice_by_budget(&cards, 2, |c| {
        calculate_effective_priority(c.priority, c.retrievability, c.familiarity, &weights)
    });
    assert_eq!(sliced.len(), 2);
    assert_eq!(sliced[0].id, 2);
    assert_eq!(sliced[1].id, 3);
}

#[test]
fn ranking_preserves_stable_order_for_ties() {
    let mut cards = vec![
        MockCard {
            id: 10,
            priority: 0.5,
            retrievability: 0.5,
            familiarity: 0.5,
        },
        MockCard {
            id: 20,
            priority: 0.5,
            retrievability: 0.5,
            familiarity: 0.5,
        },
        MockCard {
            id: 30,
            priority: 0.5,
            retrievability: 0.5,
            familiarity: 0.5,
        },
    ];

    rank_by_priority(&mut cards, |_| 0.5);
    assert_eq!(cards[0].id, 10);
    assert_eq!(cards[1].id, 20);
    assert_eq!(cards[2].id, 30);
}
