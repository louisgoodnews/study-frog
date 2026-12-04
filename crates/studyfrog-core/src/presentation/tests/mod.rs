use super::*;

#[test]
fn names_round_trip() {
    for p in [Presentation::TextFirst, Presentation::TextDiagram] {
        assert_eq!(presentation_from_name(presentation_name(p)), Some(p));
    }
    assert_eq!(presentation_from_name("audio"), None);
}
