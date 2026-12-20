#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Converting handwriting with a fake recogniser: lines are joined top to bottom, blank lines dropped, and an
//! empty page is refused before the recogniser runs.

use studyfrog_config::pdf_ink::{InkPoint, Stroke};
use studyfrog_config::pdf_recognise::{InputLine, RecogniseError, Recogniser};
use studyfrog_service::pdf_recognise::{convert_page, convert_selection};

/// Answers each line with the number of its strokes, or blank when it has one stroke.
struct Fake;

impl Recogniser for Fake {
    fn name(&self) -> &str {
        "fake"
    }

    fn recognise_line(&self, line: &InputLine) -> Result<String, RecogniseError> {
        Ok(match line.strokes.len() {
            1 => "   ".to_owned(),
            n => format!(" line of {n} "),
        })
    }
}

fn stroke(id: u32, page: usize, y: f32) -> Stroke {
    Stroke {
        id,
        page,
        color: "black".into(),
        width: 1.5,
        points: vec![
            InkPoint {
                x: 10.0,
                y,
                ms: None,
            },
            InkPoint {
                x: 40.0,
                y,
                ms: None,
            },
        ],
        pointer: None,
    }
}

#[test]
fn lines_are_joined_and_blank_ones_dropped() {
    let strokes = vec![
        stroke(1, 0, 100.0),
        stroke(2, 0, 100.0),
        stroke(3, 0, 300.0),
    ];
    let text = convert_page(&strokes, 0, &Fake).unwrap();
    assert_eq!(text, "line of 2");
}

#[test]
fn a_page_without_ink_is_refused_before_recognition() {
    let strokes = vec![stroke(1, 0, 100.0)];
    assert_eq!(convert_page(&strokes, 3, &Fake), Err(RecogniseError::NoInk));
}

#[test]
fn a_selection_converts_only_its_strokes() {
    let strokes = vec![stroke(1, 0, 100.0), stroke(2, 0, 100.0)];
    assert_eq!(
        convert_selection(&strokes, &[1, 2], &Fake).unwrap(),
        "line of 2"
    );
    assert_eq!(
        convert_selection(&strokes, &[9], &Fake),
        Err(RecogniseError::NoInk)
    );
}
