use studyfrog_pdf::annotate::{Mark, MarkKind, pdf_with_marks};
use studyfrog_pdf::doc::pdf_info;
use studyfrog_pdf::edit::{Properties, pdf_build};
use studyfrog_pdf::render::PageRect;

use crate::common::{bytes, three};
use crate::spec;

fn mark(page: usize, kind: MarkKind) -> Mark {
    Mark {
        page,
        kind,
        rects: vec![PageRect {
            x: 72.0,
            y: 80.0,
            width: 100.0,
            height: 14.0,
        }],
        color: [1.0, 0.9, 0.2],
        contents: "Maths: key idea".into(),
    }
}

#[test]
fn highlights_and_notes_become_standard_annotations_with_flipped_coordinates() {
    let copy = pdf_with_marks(
        &bytes(three()),
        &[
            mark(0, MarkKind::Highlight),
            mark(0, MarkKind::Note),
            mark(2, MarkKind::Highlight),
        ],
        None,
    )
    .unwrap();
    assert_eq!(copy.skipped, 0);
    let doc = lopdf::Document::load_mem(&copy.bytes).unwrap();
    let pages = doc.get_pages();
    let annots = |n: u32| -> Vec<lopdf::Dictionary> {
        let page = doc.get_dictionary(pages[&n]).unwrap();
        page.get(b"Annots")
            .ok()
            .and_then(|a| a.as_array().ok())
            .map(|a| {
                a.iter()
                    .map(|r| {
                        doc.get_dictionary(r.as_reference().unwrap())
                            .unwrap()
                            .clone()
                    })
                    .collect()
            })
            .unwrap_or_default()
    };
    let first = annots(1);
    assert_eq!(first.len(), 2);
    assert_eq!(
        first[0].get(b"Subtype").unwrap().as_name().unwrap(),
        b"Highlight"
    );
    assert_eq!(
        first[1].get(b"Subtype").unwrap().as_name().unwrap(),
        b"Text"
    );
    let rect: Vec<f32> = first[0]
        .get(b"Rect")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_float().unwrap())
        .collect();
    assert_eq!(
        rect,
        [72.0, 792.0 - 94.0, 172.0, 792.0 - 80.0],
        "top-left points become bottom-left points"
    );
    assert_eq!(
        first[0]
            .get(b"QuadPoints")
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        8
    );
    assert!(annots(2).is_empty() && annots(3).len() == 1);
}

#[test]
fn marks_on_rotated_pages_are_left_out_and_counted_and_the_file_still_reads() {
    let turned = pdf_build(&[bytes(three())], &[spec(0, 0, 90), spec(0, 1, 0)]).unwrap();
    let copy = pdf_with_marks(
        &bytes(turned),
        &[mark(0, MarkKind::Highlight), mark(1, MarkKind::Highlight)],
        Some(&Properties {
            title: Some("Marked".into()),
            ..Properties::default()
        }),
    )
    .unwrap();
    assert_eq!(copy.skipped, 1);
    let info = pdf_info(&bytes(copy.bytes.clone())).unwrap();
    assert_eq!(
        (info.page_count, info.title.as_deref()),
        (2, Some("Marked"))
    );
    assert!(pdf_with_marks(&bytes(three()), &[mark(9, MarkKind::Note)], None).is_err());
}
