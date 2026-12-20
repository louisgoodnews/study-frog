#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The recogniser input: strokes of a page grouped into lines, top to bottom; a selection ignores unknown ids.

use studyfrog_config::pdf_ink::{InkPoint, Stroke};
use studyfrog_service::pdf_recognise::{collect_page, collect_selection};

fn stroke(id: u32, page: usize, y: f32) -> Stroke {
    let points = (0..5)
        .map(|i| InkPoint {
            x: 10.0 + i as f32 * 20.0,
            y: y + (i % 2) as f32 * 4.0,
            ms: None,
        })
        .collect();
    Stroke {
        id,
        page,
        color: "black".into(),
        width: 1.5,
        points,
        pointer: None,
    }
}

#[test]
fn strokes_on_two_lines_group_into_two_lines_top_down() {
    let strokes = vec![
        stroke(1, 0, 300.0),
        stroke(2, 0, 100.0),
        stroke(3, 0, 102.0),
    ];
    let input = collect_page(&strokes, 0);
    assert_eq!(input.lines.len(), 2);
    assert_eq!(input.lines[0].strokes.len(), 2);
    assert_eq!(input.lines[1].strokes.len(), 1);
    assert_eq!(input.lines[0].strokes[0].points.len(), 5);
}

#[test]
fn other_pages_are_not_collected() {
    let strokes = vec![stroke(1, 0, 100.0), stroke(2, 1, 100.0)];
    assert_eq!(collect_page(&strokes, 1).lines.len(), 1);
    assert_eq!(collect_page(&strokes, 2).lines.len(), 0);
}

#[test]
fn selection_ignores_unknown_ids() {
    let strokes = vec![stroke(1, 0, 100.0), stroke(2, 0, 300.0)];
    let input = collect_selection(&strokes, &[2, 99]);
    assert_eq!(input.lines.len(), 1);
    assert_eq!(input.lines[0].strokes.len(), 1);
}
