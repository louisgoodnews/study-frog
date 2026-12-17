use super::*;

#[test]
pub(super) fn build_priority_queue_filters_non_due_and_slices_budget() {
    let items = [
        make_candidate(1, Priority::Lowest, None, None, None, None),
        make_candidate(
            2,
            Priority::Highest,
            None,
            Some(UnixMs(NOW.0 + 24 * HOUR_MS)),
            Some(UnixMs(NOW.0 - HOUR_MS)),
            None,
        ), // future due: excluded
        make_candidate(3, Priority::Highest, None, None, None, None),
        make_candidate(4, Priority::High, None, None, None, None),
    ];

    // Budget 2 should exclude item 2 (not due), and pick the top 2 from items 3, 4, 1.
    // Item 3 is Highest, Item 4 is High, Item 1 is Lowest.
    let queue = build_priority_queue(&items, 2, None, NOW);
    assert_eq!(queue, vec![Uid(3), Uid(4)]);
}

#[test]
pub(super) fn build_priority_queue_respects_custom_weights() {
    // Two new items: item 1 has High priority and low familiarity, item 2 has Lowest priority but familiarity 0.
    // If weights favor retrievability/familiarity shortfall vs priority:
    let item_high_p = make_candidate(1, Priority::Highest, None, None, None, Some(1.0));
    let item_low_p = make_candidate(2, Priority::Lowest, None, None, None, Some(0.0));

    // Priority-heavy weights: item 1 wins
    let p_weights = PriorityWeights {
        priority_weight: 1.0,
        retrievability_weight: 0.0,
        familiarity_weight: 0.0,
    };
    let q_p = build_priority_queue(&[item_high_p, item_low_p], 2, Some(&p_weights), NOW);
    assert_eq!(q_p, vec![Uid(1), Uid(2)]);

    // Familiarity-heavy weights: item 2 (familiarity shortfall 1.0) beats item 1 (shortfall 0.0)
    let f_weights = PriorityWeights {
        priority_weight: 0.0,
        retrievability_weight: 0.0,
        familiarity_weight: 1.0,
    };
    let q_f = build_priority_queue(&[item_high_p, item_low_p], 2, Some(&f_weights), NOW);
    assert_eq!(q_f, vec![Uid(2), Uid(1)]);
}
