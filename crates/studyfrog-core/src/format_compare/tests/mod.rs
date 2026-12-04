use super::*;

fn uids(n: u128) -> Vec<Uid> {
    (1..=n).map(Uid).collect()
}

fn count(assigned: &[(Uid, ComparedFormat)], f: ComparedFormat) -> usize {
    assigned.iter().filter(|(_, g)| *g == f).count()
}

#[test]
fn names_round_trip_and_match_is_recognition_word() {
    for f in COMPARED_FORMATS {
        assert_eq!(compared_format_from_name(compared_format_name(f)), Some(f));
    }
    assert_eq!(compared_format_from_name("exam"), None);
    assert_eq!(compared_format_name(ComparedFormat::Match), "match");
}

#[test]
fn same_seed_gives_same_assignment_and_input_order_does_not_matter() {
    let items = uids(10);
    let mut reversed = items.clone();
    reversed.reverse();
    let a = assign_formats(&items, &COMPARED_FORMATS, 42);
    let b = assign_formats(&reversed, &COMPARED_FORMATS, 42);
    assert_eq!(a, b);
}

#[test]
fn a_different_seed_can_give_a_different_assignment() {
    let items = uids(12);
    let a = assign_formats(&items, &COMPARED_FORMATS, 1);
    let differs = (2..20u64).any(|s| assign_formats(&items, &COMPARED_FORMATS, s) != a);
    assert!(differs, "some seed in 2..20 should change the order");
}

#[test]
fn formats_are_counterbalanced_within_one_item() {
    for n in [4u128, 8, 9, 10, 11, 23] {
        let assigned = assign_formats(&uids(n), &COMPARED_FORMATS, 7);
        assert_eq!(assigned.len(), n as usize);
        let counts: Vec<usize> = COMPARED_FORMATS
            .iter()
            .map(|f| count(&assigned, *f))
            .collect();
        let lo = counts.iter().min().copied().unwrap_or(0);
        let hi = counts.iter().max().copied().unwrap_or(0);
        assert!(hi - lo <= 1, "n={n}: {counts:?}");
    }
}

#[test]
fn each_full_block_holds_every_format_once() {
    let assigned = assign_formats(&uids(8), &COMPARED_FORMATS, 99);
    for block in assigned.chunks(4) {
        for f in COMPARED_FORMATS {
            assert_eq!(block.iter().filter(|(_, g)| *g == f).count(), 1);
        }
    }
}

#[test]
fn presentation_follows_the_assignment_where_a_run_can_show_it() {
    assert_eq!(
        presented_format(ComparedFormat::Flip, false),
        Some(ComparedFormat::Flip)
    );
    assert_eq!(
        presented_format(ComparedFormat::Type, false),
        Some(ComparedFormat::Type)
    );
    assert_eq!(
        presented_format(ComparedFormat::Cloze, true),
        Some(ComparedFormat::Cloze)
    );
    assert_eq!(presented_format(ComparedFormat::Cloze, false), None);
    assert_eq!(presented_format(ComparedFormat::Match, true), None);
    assert!(is_typed_format(ComparedFormat::Type));
    assert!(is_typed_format(ComparedFormat::Cloze));
    assert!(!is_typed_format(ComparedFormat::Flip));
}

#[test]
fn no_formats_or_no_items_assigns_nothing() {
    assert!(assign_formats(&uids(5), &[], 3).is_empty());
    assert!(assign_formats(&[], &COMPARED_FORMATS, 3).is_empty());
}
