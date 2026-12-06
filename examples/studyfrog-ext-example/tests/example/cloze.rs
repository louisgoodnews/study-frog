//! Cloze notes: one card per gap, shared numbers, and explained errors.

use studyfrog_ext_example::cloze::expand_cloze;

#[test]
fn a_cloze_note_becomes_one_card_per_gap() {
    let cards =
        expand_cloze("The {{c1::mitochondria}} is the {{c2::powerhouse::energy}} of the cell")
            .unwrap();
    assert_eq!(cards.len(), 2);
    assert_eq!(cards[0].front, "The [...] is the powerhouse of the cell");
    assert_eq!(
        cards[0].back,
        "The **mitochondria** is the powerhouse of the cell"
    );
    assert_eq!(
        cards[1].front, "The mitochondria is the [energy] of the cell",
        "the hint is shown"
    );
    assert_eq!(
        cards[1].back,
        "The mitochondria is the **powerhouse** of the cell"
    );
}

#[test]
fn gaps_with_the_same_number_hide_together() {
    let cards = expand_cloze("{{c1::Paris}} is the capital of {{c1::France}}").unwrap();
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].front, "[...] is the capital of [...]");
}

#[test]
fn broken_cloze_sources_are_explained() {
    for (src, needle) in [
        ("no gaps here", "no gaps found"),
        ("open {{c1::never closed", "never closed"),
        ("{{c0::x}}", "start at 1"),
        ("{{cx::x}}", "not a gap number"),
        ("{{c1::}}", "no answer"),
        ("{{d1::x}}", "starts with c"),
        ("{{c1 x}}", "needs ::"),
    ] {
        assert!(expand_cloze(src).unwrap_err().contains(needle), "{src}");
    }
}
