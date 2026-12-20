use super::*;

const MIB: usize = 1024 * 1024;

#[test]
fn a_card_admits_pictures_up_to_its_budget_and_refuses_the_next() {
    let mut card = CardPictures::default();
    assert!(admit_in(&mut card, "a", 10 * MIB));
    assert!(admit_in(&mut card, "b", 10 * MIB));
    assert!(admit_in(&mut card, "c", 10 * MIB));
    assert!(!admit_in(&mut card, "d", 10 * MIB));
}

#[test]
fn a_picture_counted_twice_in_one_card_is_charged_once() {
    let mut card = CardPictures::default();
    for _ in 0..10 {
        assert!(admit_in(&mut card, "same", 10 * MIB));
    }
    assert_eq!(card.bytes, 10 * MIB);
}
