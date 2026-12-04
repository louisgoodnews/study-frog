use super::*;

#[test]
fn toggle_flips_one_option_and_ignores_out_of_range() {
    assert_eq!(toggled(&[false, false, true], 0), vec![true, false, true]);
    assert_eq!(toggled(&[true, false], 0), vec![false, false]);
    assert_eq!(toggled(&[true, false], 5), vec![true, false]);
}

#[test]
fn single_select_replaces_the_earlier_pick() {
    let first = pick(&[false, false, false], 0, false);
    assert_eq!(first, vec![true, false, false]);
    assert_eq!(pick(&first, 2, false), vec![false, false, true]);
}

#[test]
fn multiple_select_keeps_earlier_picks() {
    let both = pick(&pick(&[false; 3], 0, true), 2, true);
    assert_eq!(both, vec![true, false, true]);
    assert_eq!(pick(&both, 0, true), vec![false, false, true]);
}

#[test]
fn submit_needs_a_pick() {
    assert!(!can_submit(&[false, false]));
    assert!(can_submit(&[false, true]));
    assert!(!can_submit(&[]));
}

#[test]
fn from_indices_rejects_an_index_outside_the_options() {
    assert_eq!(from_indices(3, &[0, 2]), Some(vec![true, false, true]));
    assert_eq!(from_indices(3, &[3]), None);
    assert_eq!(from_indices(3, &[]), Some(vec![false; 3]));
}

#[test]
fn numbers_map_to_options_in_range_only() {
    assert_eq!(option_for_number(1, 3), Some(0));
    assert_eq!(option_for_number(3, 3), Some(2));
    assert_eq!(option_for_number(4, 3), None);
    assert_eq!(option_for_number(0, 3), None);
}

#[test]
fn selection_of_another_item_reads_as_empty() {
    let sel = ChoiceSelection {
        item: Some(Uid(1)),
        picked: vec![true, false],
    };
    assert_eq!(picked_for(&sel, Uid(1), 2), vec![true, false]);
    assert_eq!(picked_for(&sel, Uid(2), 2), vec![false, false]);
    assert_eq!(picked_for(&sel, Uid(1), 3), vec![false; 3]);
}
