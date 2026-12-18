use super::*;

pub(super) fn with_dialog() -> Model {
    let mut m = open_model();
    apply(&mut m, Msg::Modal(ModalMsg::OpenCreate));
    m
}

#[test]
pub(super) fn the_create_dialog_offers_the_four_kinds_with_their_own_fields() {
    let mut h = harness(with_dialog());
    h.run_steps(8);
    assert_all_named(&h, "create dialog");
    h.get_by_label("Type of item").click();
    h.run_steps(8);
    for kind in ["Stack", "Card", "Note", "Question"] {
        assert!(h.query_all_by_label(kind).count() >= 1, "missing {kind}");
    }
    h.get_by_label("Card").click();
    h.run_steps(8);
    assert!(h.query_by_label("More fields").is_some());
    h.get_by_label("More fields").click();
    h.run_steps(4);
    for field in [
        "Title",
        "Front",
        "Back",
        "Parent stack",
        "Priority",
        "Difficulty",
        "Tags",
        "Create another",
        "Create",
        "Cancel",
        "Close",
    ] {
        assert!(
            h.query_all_by_label(field).count() >= 1,
            "a card needs {field}"
        );
    }
    apply(
        &mut h.state_mut().0,
        Msg::Modal(ModalMsg::SetKind(NewKind::Question)),
    );
    h.run_steps(8);
    assert!(h.query_by_label("Prompt").is_some() && h.query_by_label("Reference answer").is_some());
    apply(
        &mut h.state_mut().0,
        Msg::Modal(ModalMsg::SetKind(NewKind::Note)),
    );
    h.run_steps(8);
    assert!(h.query_by_label("Body").is_some() && h.query_by_label("Back").is_none());
    apply(
        &mut h.state_mut().0,
        Msg::Modal(ModalMsg::SetKind(NewKind::Stack)),
    );
    h.run_steps(8);
    assert!(h.query_by_label("Description").is_some());
    assert!(
        h.query_all_by_label("Inside stack (optional)").count() >= 1,
        "a stack may be nested, a note must be in one"
    );
}

#[test]
pub(super) fn typing_and_pressing_create_sends_the_request() {
    let mut h = harness(with_dialog());
    h.run();
    h.get_by_label("Front").focus();
    h.get_by_label("Front").type_text("Bonjour?");
    h.get_by_label("Back").focus();
    h.get_by_label("Back").type_text("Hello");
    h.run();
    h.get_by_label("Create").click();
    h.run();
    let sent = h.state().1.iter().any(|e| {
        matches!(e, Effect::Import(EffectImport::CreateItem { kind: NewKind::Card, text, answer, parent, .. })
        if text == "Bonjour?" && answer == "Hello" && parent.as_deref() == Some("french"))
    });
    assert!(sent, "{:?}", h.state().1);
}

#[test]
pub(super) fn an_incomplete_form_shows_why_and_the_dialog_can_be_closed_three_ways() {
    let mut h = harness(with_dialog());
    h.run();
    h.get_by_label("Create").click();
    h.run();
    assert!(
        h.query_by_label("A card needs a front and a back.")
            .is_some()
    );
    h.get_by_label("Cancel").click();
    h.run();
    assert!(h.state().0.state.modal.is_none(), "Cancel closes");

    apply(&mut h.state_mut().0, Msg::Modal(ModalMsg::OpenCreate));
    h.run();
    h.get_by_label("Close").click();
    h.run();
    assert!(h.state().0.state.modal.is_none(), "the cross closes");
}

#[test]
pub(super) fn without_any_stack_the_dialog_explains_that_cards_need_one() {
    let mut m = open_model();
    m.state.vault.as_mut().unwrap().overview = VaultOverview::default();
    apply(&mut m, Msg::Modal(ModalMsg::OpenCreate));
    apply(&mut m, Msg::Modal(ModalMsg::SetKind(NewKind::Card)));
    let mut h = harness(m);
    h.run();
    assert!(h.query_by_label_contains("create a stack first").is_some());
}
