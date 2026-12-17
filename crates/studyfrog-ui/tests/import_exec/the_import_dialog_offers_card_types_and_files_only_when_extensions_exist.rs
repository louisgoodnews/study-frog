use super::*;

#[test]
pub(super) fn the_import_dialog_offers_card_types_and_files_only_when_extensions_exist() {
    let mut h = harness(model_in_stack());
    h.run();
    assert!(
        h.query_by_label("Card front").is_none(),
        "the page holds no card form any more"
    );
    h.get_by_label("More actions").click();
    h.run();
    h.get_by_label("Add from extension…").click();
    h.run();
    assert_all_named(&h, "import dialog");
    for text in [
        "Card type:",
        "Two cards",
        "Import cards",
        "Reads: Comma lines",
        "File to import",
        "Browse…",
    ] {
        assert!(h.query_by_label(text).is_some(), "missing {text}");
    }
    h.get_by_label("Two cards").click();
    h.run();
    assert_eq!(
        h.state().0.state.browser.card_type.as_deref(),
        Some("twice")
    );
    assert!(
        h.query_by_label("Source text").is_some() && h.query_by_label("Write a word.").is_some()
    );
    assert!(h.query_by_label("Add cards").is_some());

    let mut plain = open_model();
    apply(
        &mut plain,
        Msg::Browse(MsgBrowse::Select(Selection::Stack("french".into()))),
    );
    let mut h = harness(plain);
    h.run();
    assert!(
        h.query_by_label("Add from extension…").is_none(),
        "without extensions there is nothing to add from"
    );
}
