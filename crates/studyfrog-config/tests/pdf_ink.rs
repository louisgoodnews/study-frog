#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The ink file next to a PDF: its text format, its limits and its damaged files.

use studyfrog_config::pdf_ink::{
    InkFile, InkPoint, MAX_STROKES_PER_PAGE, Stroke, ink_path, parse_ink, render_ink,
};

fn point(x: f32, y: f32) -> InkPoint {
    InkPoint { x, y, ms: None }
}

fn stroke(id: u32, page: usize, points: Vec<InkPoint>) -> Stroke {
    Stroke {
        id,
        page,
        color: "black".into(),
        width: 1.5,
        points,
        pointer: None,
    }
}

fn file(strokes: Vec<Stroke>) -> InkFile {
    InkFile {
        pdf_sha256: "ab".repeat(32),
        pdf_pages: 12,
        strokes,
    }
}

#[test]
fn the_sidecar_is_named_after_the_pdf_and_strokes_survive_a_round_trip() {
    assert_eq!(ink_path("bio/cells.pdf"), "bio/cells.pdf.ink.toml");
    let mut timed = point(10.25, 20.5);
    timed.ms = Some(16);
    let original = file(vec![
        stroke(2, 3, vec![point(72.0, 110.5), timed]),
        stroke(1, 0, vec![point(5.0, 6.0)]),
    ]);
    let text = render_ink(&original);
    assert!(text.contains("version = 1"));
    assert!(text.contains("[[stroke]]\nid = 1\npage = 1"), "{text}");
    let back = parse_ink(&text).unwrap();
    assert_eq!(back.pdf_sha256, original.pdf_sha256);
    assert_eq!(back.pdf_pages, 12);
    let mut expected = original.strokes.clone();
    expected.sort_by_key(|s| (s.page, s.id));
    assert_eq!(back.strokes, expected);
}

#[test]
fn a_file_with_a_bad_value_is_refused_with_its_line() {
    let text = "version = 1\n[[stroke]]\nid = 1\npage = 1\ncolor = \"black\"\nwidth = 1.5\npoints = [[1.0, 2.0],\n";
    let e = parse_ink(text).unwrap_err();
    assert!(e.line.is_some(), "{e:?}");
}

#[test]
fn bad_colour_width_page_points_and_version_are_refused() {
    let head = "version = 1\n";
    let cases = [
        "[[stroke]]\nid = 1\npage = 1\ncolor = \"green\"\nwidth = 1.0\npoints = [[1, 2]]\n",
        "[[stroke]]\nid = 1\npage = 1\ncolor = \"black\"\nwidth = 0.0\npoints = [[1, 2]]\n",
        "[[stroke]]\nid = 1\npage = 0\ncolor = \"black\"\nwidth = 1.0\npoints = [[1, 2]]\n",
        "[[stroke]]\nid = 1\npage = 1\ncolor = \"black\"\nwidth = 1.0\npoints = []\n",
        "[[stroke]]\nid = 1\npage = 1\ncolor = \"black\"\nwidth = 1.0\npoints = [[1]]\n",
        "[[stroke]]\nid = 1\npage = 1\ncolor = \"black\"\nwidth = 1.0\npoints = [[1, 2, 1.5]]\n",
    ];
    for c in cases {
        assert!(parse_ink(&format!("{head}{c}")).is_err(), "{c}");
    }
    assert!(parse_ink("version = 2\n").is_err());
    assert!(parse_ink("").is_err());
}

#[test]
fn repeated_ids_and_too_many_strokes_on_one_page_are_refused() {
    let one = "[[stroke]]\nid = 1\npage = 1\ncolor = \"black\"\nwidth = 1.0\npoints = [[1, 2]]\n";
    assert!(parse_ink(&format!("version = 1\n{one}{one}")).is_err());
    let mut text = String::from("version = 1\n");
    for id in 0..=MAX_STROKES_PER_PAGE {
        text.push_str(&format!(
            "[[stroke]]\nid = {id}\npage = 1\ncolor = \"black\"\nwidth = 1.0\npoints = [[1, 2]]\n"
        ));
    }
    let e = parse_ink(&text).unwrap_err();
    assert!(e.message.contains("page 1"), "{}", e.message);
}
