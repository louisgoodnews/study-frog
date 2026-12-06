use studyfrog_pdf::doc::pdf_info;
use studyfrog_pdf::edit::pdf_build;
use studyfrog_pdf::text::pdf_page_text;

use crate::common::{bytes, make, three};
use crate::{first_word, spec};

#[test]
fn pages_can_be_reordered_dropped_and_repeated() {
    let src = bytes(three());
    let out = pdf_build(std::slice::from_ref(&src), &[spec(0, 2, 0), spec(0, 0, 0)]).unwrap();
    assert_eq!(pdf_info(&bytes(out.clone())).unwrap().page_count, 2);
    assert_eq!(
        (first_word(&out, 0).as_str(), first_word(&out, 1).as_str()),
        ("Gamma", "Alpha")
    );
    assert!(
        out.len() < src.len() + 2000,
        "the dropped page's objects are not carried along"
    );
}

#[test]
fn a_page_is_rotated_in_the_copy_only() {
    let src = bytes(three());
    let out = pdf_build(std::slice::from_ref(&src), &[spec(0, 0, 90), spec(0, 1, 0)]).unwrap();
    let info = pdf_info(&bytes(out.clone())).unwrap();
    assert_eq!(
        (info.pages[0].width, info.pages[0].height),
        (792.0, 612.0),
        "turned"
    );
    assert_eq!((info.pages[1].width, info.pages[1].height), (612.0, 792.0));
    let w = &pdf_page_text(&bytes(out), 0).unwrap().words[0];
    assert!(
        w.x >= 0.0 && w.y >= 0.0 && w.x + w.width <= 792.0 && w.y + w.height <= 612.0,
        "the box follows the page: {w:?}"
    );
    assert_eq!(
        pdf_info(&src).unwrap().pages[0].width,
        612.0,
        "the original is unchanged"
    );
}

#[test]
fn files_are_merged_in_the_order_of_the_plan() {
    let a = bytes(three());
    let b = bytes(make(&[vec![("Delta other file", 72.0, 700.0)]], None));
    let out = pdf_build(
        &[a, b],
        &[spec(0, 0, 0), spec(1, 0, 0), spec(0, 1, 0), spec(0, 2, 0)],
    )
    .unwrap();
    let words: Vec<String> = (0..4).map(|i| first_word(&out, i)).collect();
    assert_eq!(words, ["Alpha", "Delta", "Beta", "Gamma"]);
}
