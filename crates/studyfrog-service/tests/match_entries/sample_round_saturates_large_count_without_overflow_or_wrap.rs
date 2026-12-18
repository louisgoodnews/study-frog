use super::*;

#[test]
pub(super) fn sample_round_saturates_large_count_without_overflow_or_wrap() {
    let entries = vec![
        MatchPairEntry {
            uid: Uid(20),
            prompt: "P1".into(),
            answer: "A1".into(),
            is_due: true,
            familiarity: Some(0.2),
        },
        MatchPairEntry {
            uid: Uid(21),
            prompt: "P2".into(),
            answer: "A2".into(),
            is_due: false,
            familiarity: None,
        },
    ];
    let pairs: Vec<(String, String)> = entries
        .iter()
        .map(|e| (e.prompt.clone(), e.answer.clone()))
        .collect();

    for count in [usize::MAX, (usize::MAX / 2) + 1] {
        for filter in [MatchFilter::DueFirst, MatchFilter::LeastFamiliar] {
            let sampled_entries = sample_match_entry_round(&entries, count, 7, filter);
            assert_eq!(sampled_entries.len(), entries.len());

            let sampled_pairs = sample_match_round(&pairs, count, 7, filter);
            assert_eq!(sampled_pairs.len(), pairs.len());
        }
    }
}
