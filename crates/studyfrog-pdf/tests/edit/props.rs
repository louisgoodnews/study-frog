use studyfrog_pdf::doc::pdf_info;
use studyfrog_pdf::edit::{Properties, pdf_set_properties};

use crate::common::{bytes, make, three};

#[test]
fn properties_are_written_and_unicode_survives() {
    let out = pdf_set_properties(
        &bytes(three()),
        &Properties {
            title: Some("Übung 日本".into()),
            author: None,
            subject: Some("Maths".into()),
        },
    )
    .unwrap();
    let info = pdf_info(&bytes(out)).unwrap();
    assert_eq!(
        (
            info.title.as_deref(),
            info.author.as_deref(),
            info.subject.as_deref()
        ),
        (Some("Übung 日本"), Some("Ada"), Some("Maths"))
    );
    let plain = make(&[vec![("x", 72.0, 700.0)]], None);
    let out = pdf_set_properties(
        &bytes(plain),
        &Properties {
            title: Some("New".into()),
            ..Properties::default()
        },
    )
    .unwrap();
    assert_eq!(
        pdf_info(&bytes(out)).unwrap().title.as_deref(),
        Some("New"),
        "an Info dictionary is created when there is none"
    );
}
