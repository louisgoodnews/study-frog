use super::*;

#[test]
pub(super) fn closing_a_filled_dialog_asks_first_and_an_untouched_one_closes_at_once() {
    use studyfrog_ui::modal::Modal;
    let mut m = with_dialog();
    apply(&mut m, Msg::Modal(ModalMsg::Close));
    assert!(m.state.modal.is_none(), "nothing written: no question");

    for change in [
        ModalMsg::Edit(studyfrog_ui::modal::Field::Title, "x".into()),
        ModalMsg::Edit(studyfrog_ui::modal::Field::Text, "front".into()),
        ModalMsg::Edit(studyfrog_ui::modal::Field::Tags, "a".into()),
        ModalMsg::SetPriority(Priority::High),
        ModalMsg::SetDifficulty(Difficulty::Easy),
    ] {
        let mut m = with_dialog();
        apply(&mut m, Msg::Modal(change.clone()));
        apply(&mut m, Msg::Modal(ModalMsg::Close));
        let Some(Modal::Create(f)) = &m.state.modal else {
            panic!("{change:?} closed the dialog")
        };
        assert!(f.confirm_discard, "{change:?} asks first");
    }

    let mut m = with_dialog();
    apply(
        &mut m,
        Msg::Modal(ModalMsg::Edit(studyfrog_ui::modal::Field::Text, "t".into())),
    );
    apply(&mut m, Msg::Modal(ModalMsg::Close));
    apply(&mut m, Msg::Modal(ModalMsg::KeepEditing));
    let Some(Modal::Create(f)) = &m.state.modal else {
        panic!("closed")
    };
    assert!(
        !f.confirm_discard && f.text == "t",
        "keeps what was written"
    );
    apply(&mut m, Msg::Modal(ModalMsg::Close));
    apply(&mut m, Msg::Modal(ModalMsg::Close));
    let Some(Modal::Create(f)) = &m.state.modal else {
        panic!("closed")
    };
    assert!(!f.confirm_discard, "Escape on the question withdraws it");
    apply(&mut m, Msg::Modal(ModalMsg::Close));
    apply(&mut m, Msg::Modal(ModalMsg::Discard));
    assert!(m.state.modal.is_none());
}

#[test]
pub(super) fn the_question_shows_two_named_buttons_in_a_pop_up_window() {
    let mut m = with_dialog();
    apply(
        &mut m,
        Msg::Modal(ModalMsg::Edit(studyfrog_ui::modal::Field::Text, "t".into())),
    );
    apply(&mut m, Msg::Modal(ModalMsg::Close));
    let mut h = harness(m);
    h.run_steps(8);
    assert!(
        h.query_by_label_contains("Discard what you wrote?")
            .is_some()
    );
    h.get_by_label("Keep editing").click();
    h.run_steps(4);
    assert!(
        h.query_by_label_contains("Discard what you wrote?")
            .is_none()
    );
}
