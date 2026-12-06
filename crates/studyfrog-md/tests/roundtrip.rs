#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! `parse(render(x)) == x` for generated documents of every kind (TASK-0022).

mod roundtrip_gen;

use proptest::prelude::*;
use roundtrip_gen::any_doc;
use studyfrog_md::error::RenderError;
use studyfrog_md::parse::parse_doc;
use studyfrog_md::render::render_doc;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    #[test]
    fn render_then_parse_is_identity(doc in any_doc()) {
        match render_doc(&doc) {
            Ok(text) => prop_assert_eq!(parse_doc(&text), Ok(doc), "{}", text),
            Err(RenderError::AmbiguousSeparator) => {}
            Err(e) => prop_assert!(false, "{e}"),
        }
    }

    #[test]
    fn rendering_is_stable(doc in any_doc()) {
        if let Ok(text) = render_doc(&doc) {
            let reparsed = parse_doc(&text).unwrap();
            prop_assert_eq!(render_doc(&reparsed).unwrap(), text);
        }
    }

    #[test]
    fn parser_never_panics_on_arbitrary_input(text in "(\\PC|\n){0,200}") {
        let _ = parse_doc(&text);
    }
}
