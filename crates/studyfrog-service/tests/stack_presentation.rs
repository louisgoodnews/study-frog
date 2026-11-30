#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Setting a deck's presentation writes its `_stack.toml`, keeps the rest of the file and reads back in the index
//! (STORY-0258). A deck that never chose one is text first.

mod analytics_common;

use analytics_common::*;
use studyfrog_core::presentation::{Presentation, presentation_or_default};
use studyfrog_service::session::vault_info;
use studyfrog_service::stack_presentation::set_presentation;

fn chosen(s: &studyfrog_service::session::VaultSession, folder: &str) -> Option<Presentation> {
    let info = vault_info(&s.root, &s.conn).unwrap();
    info.overview
        .stacks
        .iter()
        .find(|x| x.folder == folder)
        .unwrap()
        .presentation
}

#[test]
fn a_deck_with_no_choice_is_text_first_and_the_choice_persists() {
    let (d, mut s) = vault(
        "presentation-choice",
        &[("chem", 1, "Chemistry"), ("bio", 2, "Biology")],
        &[],
    );
    assert_eq!(chosen(&s, "chem"), None, "no stored choice");
    assert_eq!(
        presentation_or_default(chosen(&s, "chem")),
        Presentation::TextFirst
    );

    std::fs::write(
        d.0.join("chem/_stack.toml"),
        "# chemistry\ndaily_new_limit = 7\n",
    )
    .unwrap();
    let info = set_presentation(&mut s, "chem", Presentation::TextDiagram).unwrap();
    let text = std::fs::read_to_string(d.0.join("chem/_stack.toml")).unwrap();
    assert_eq!(
        text, "# chemistry\ndaily_new_limit = 7\npresentation = \"text-diagram\"\n",
        "the comment and the other key stay"
    );
    assert!(info.settings_error.is_none());
    assert_eq!(chosen(&s, "chem"), Some(Presentation::TextDiagram));
    assert_eq!(chosen(&s, "bio"), None, "another deck is unchanged");

    set_presentation(&mut s, "chem", Presentation::TextFirst).unwrap();
    let text = std::fs::read_to_string(d.0.join("chem/_stack.toml")).unwrap();
    assert!(
        text.contains("presentation = \"text\"\n"),
        "replaced in place: {text}"
    );
    assert_eq!(text.matches("presentation =").count(), 1);
    assert_eq!(chosen(&s, "chem"), Some(Presentation::TextFirst));
}
