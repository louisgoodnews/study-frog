use studyfrog_pdf::doc::pdf_info;
use studyfrog_pdf::edit::{parse_page_ranges, pdf_build, pdf_extract_ranges};

use crate::common::{bytes, three};
use crate::{first_word, spec};

#[test]
fn ranges_are_parsed_checked_and_used_to_split() {
    assert_eq!(parse_page_ranges("1-2, 3", 3).unwrap(), [(0, 1), (2, 2)]);
    for bad in ["", "0", "2-1", "4", "a", "1-9"] {
        assert!(parse_page_ranges(bad, 3).is_err(), "{bad:?}");
    }
    let out = pdf_extract_ranges(&bytes(three()), &[(1, 2)]).unwrap();
    assert_eq!(
        (
            pdf_info(&bytes(out.clone())).unwrap().page_count,
            first_word(&out, 0).as_str()
        ),
        (2, "Beta")
    );
}

#[test]
fn a_bad_plan_is_refused() {
    let src = bytes(three());
    assert!(pdf_build(std::slice::from_ref(&src), &[]).is_err());
    assert!(
        pdf_build(std::slice::from_ref(&src), &[spec(1, 0, 0)]).is_err(),
        "no such source"
    );
    assert!(
        pdf_build(std::slice::from_ref(&src), &[spec(0, 0, 45)]).is_err(),
        "only quarter turns"
    );
    assert!(
        pdf_build(std::slice::from_ref(&src), &[spec(0, 9, 0)]).is_err(),
        "no such page"
    );
}
