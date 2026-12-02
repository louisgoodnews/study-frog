#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! STORY-0266: each stroke records the kind of pointer that drew it in the ink file, and a file
//! written before the field existed still reads (the pointer is then unknown).

use studyfrog_config::pdf_ink::{parse_ink, render_ink};
use studyfrog_config::pdf_ink_pointer::PointerKind;

const TWO_STROKES: &str = "version = 1\npdf_sha256 = \"\"\npdf_pages = 1\n\
[[stroke]]\nid = 1\npage = 1\ncolor = \"black\"\nwidth = 1.5\npoints = [[1.0, 2.0], [3.0, 4.0, 16]]\npointer = \"touch\"\n\
[[stroke]]\nid = 2\npage = 1\ncolor = \"black\"\nwidth = 1.5\npoints = [[5.0, 6.0]]\n";

#[test]
fn the_pointer_a_stroke_was_drawn_with_survives_a_round_trip() {
    let file = parse_ink(TWO_STROKES).expect("the file reads");
    assert_eq!(file.strokes[0].pointer, Some(PointerKind::Touch));
    assert_eq!(
        file.strokes[1].pointer, None,
        "an older stroke has no pointer"
    );
    let again = parse_ink(&render_ink(&file)).expect("the rendered file reads");
    assert_eq!(again, file);
    assert!(render_ink(&file).contains("pointer = \"touch\""));
}

#[test]
fn a_stroke_recorded_as_pen_keeps_that_kind_through_the_file() {
    // DEC-0010: no input path produces `pen` in v1, but a stroke recorded as pen must keep its kind.
    let pen = TWO_STROKES.replace("\"touch\"", "\"pen\"");
    let file = parse_ink(&pen).expect("the file reads");
    assert_eq!(file.strokes[0].pointer, Some(PointerKind::Pen));
    let again = parse_ink(&render_ink(&file)).expect("the rendered file reads");
    assert_eq!(again.strokes[0].pointer, Some(PointerKind::Pen));
    assert!(render_ink(&file).contains("pointer = \"pen\""));
}

#[test]
fn an_unknown_pointer_is_refused() {
    let bad = TWO_STROKES.replace("\"touch\"", "\"stylus\"");
    assert!(
        parse_ink(&bad).is_err(),
        "a pointer outside mouse, touch and pen is refused"
    );
}
