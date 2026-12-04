use super::*;

#[test]
fn every_kind_round_trips_through_its_name() {
    for kind in [PointerKind::Mouse, PointerKind::Touch, PointerKind::Pen] {
        assert_eq!(parse_pointer(pointer_name(kind)), Some(kind));
    }
    assert_eq!(parse_pointer("Touch"), None);
}
