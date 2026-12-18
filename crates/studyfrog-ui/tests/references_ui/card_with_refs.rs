use super::*;

pub(super) const CARD_WITH_REFS: &str = "---\nid: 0000000000000000000000000A\nkind: card\ntitle: Vocab\nreferenced_by: [00000000000000000000000002]\n---\nPrompt\n???\nAnswer\n";

#[test]
pub(super) fn the_create_dialog_offers_an_also_in_choice_and_passes_it_to_create_effect() {
    let mut m = open_model();
    apply(&mut m, Msg::Modal(ModalMsg::OpenCreate));
    let mut h = harness(m);
    h.run_steps(4);
    assert_all_named(&h, "create dialog with also_in");
    assert!(h.query_by_label("Also in (optional)").is_some());

    // Selecting another stack sets also_in
    let fx = apply(
        &mut h.state_mut().0,
        Msg::Modal(ModalMsg::SetAlsoIn(Some("maths".into()))),
    );
    assert!(fx.is_empty());
    assert_eq!(
        h.state().0.state.modal.as_ref().and_then(|m| match m {
            studyfrog_ui::modal::Modal::Create(f) => f.also_in.clone(),
            _ => None,
        }),
        Some("maths".into())
    );

    // Submitting produces CreateItem with also_in: Some("maths")
    apply(
        &mut h.state_mut().0,
        Msg::Modal(ModalMsg::Edit(
            studyfrog_ui::modal::Field::Text,
            "Question?".into(),
        )),
    );
    apply(
        &mut h.state_mut().0,
        Msg::Modal(ModalMsg::Edit(
            studyfrog_ui::modal::Field::Answer,
            "Answer".into(),
        )),
    );
    let fx = apply(&mut h.state_mut().0, Msg::Modal(ModalMsg::Submit));
    assert!(matches!(
        &fx[..],
        [Effect::Import(EffectImport::CreateItem {
            also_in: Some(s),
            ..
        })] if s == "maths"
    ));
}

#[test]
pub(super) fn the_item_page_shows_primary_and_referenced_stacks_with_add_and_remove() {
    let mut m = open_model();
    // Add stack 2 to overview
    if let Some(v) = &mut m.state.vault {
        let mut german = stack("German", "german", 1, 1);
        german.uid = Uid(2);
        v.overview.stacks.push(german);
    }
    let doc = parse_doc(CARD_WITH_REFS).unwrap();
    apply(
        &mut m,
        Msg::Editor(MsgEditor::DocumentLoaded(
            Uid(0xA),
            Ok(LoadedDoc {
                path: "french/vocab.md".into(),
                doc,
                hash: 1,
            }),
        )),
    );

    let mut h = harness(m);
    h.run_steps(4);
    h.get_by_label("Relations").click();
    h.run_steps(2);
    assert!(h.query_by_label("Stacks & references").is_some());
    assert!(h.query_by_label("Remove from German").is_some());
    assert!(h.query_by_label("Add to stack…").is_some());

    // Remove reference action
    apply(
        &mut h.state_mut().0,
        Msg::Editor(MsgEditor::Edit(EditAction::RemoveReference(
            "00000000000000000000000002".into(),
        ))),
    );
    assert!(
        h.state()
            .0
            .state
            .editor
            .as_ref()
            .unwrap()
            .form
            .referenced_by
            .is_empty()
    );

    // Add reference action
    apply(
        &mut h.state_mut().0,
        Msg::Editor(MsgEditor::Edit(EditAction::AddReference(
            "00000000000000000000000002".into(),
        ))),
    );
    assert_eq!(
        h.state()
            .0
            .state
            .editor
            .as_ref()
            .unwrap()
            .form
            .referenced_by,
        vec!["00000000000000000000000002"]
    );
}
