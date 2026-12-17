use super::*;

#[test]
pub(super) fn test_form_validation_and_adversarial_date_syntax() {
    let mut m = dialog_model(Some(NewKind::Card));
    for msg in [
        ModalMsg::SetParent(Some("french".into())),
        ModalMsg::Edit(Field::Title, "Card".into()),
        ModalMsg::Edit(Field::Text, "Front".into()),
        ModalMsg::Edit(Field::Answer, "Back".into()),
    ] {
        apply(&mut m, Msg::Modal(msg));
    }

    for valid in ["2026-12-31", "2026-01-01", "", "   "] {
        apply(&mut m, Msg::Modal(ModalMsg::Edit(Field::Due, valid.into())));
        let Some(Modal::Create(f)) = &m.state.modal else {
            panic!()
        };
        assert_eq!(problem(f), None);
    }

    let bad_dates = [
        "2026-02-31",
        "2026-13-40",
        "hello",
        "2026/12/31",
        "2026-1-1",
    ];
    for kind in [
        NewKind::Card,
        NewKind::Note,
        NewKind::Question,
        NewKind::Stack,
    ] {
        apply(&mut m, Msg::Modal(ModalMsg::SetKind(kind)));
        for bad in bad_dates {
            apply(&mut m, Msg::Modal(ModalMsg::Edit(Field::Due, bad.into())));
            let Some(Modal::Create(f)) = &m.state.modal else {
                panic!()
            };
            assert_eq!(problem(f), Some("The due date must look like 2026-12-31."));
        }
    }
}

#[test]
pub(super) fn test_note_modal_auto_expansion_write_view_and_resizing() {
    let mut h = harness(dialog_model(Some(NewKind::Card)));
    h.run_steps(4);
    assert_eq!(width(&h.ctx, NewKind::Card), NORMAL);

    apply(
        &mut h.state_mut().0,
        Msg::Modal(ModalMsg::SetKind(NewKind::Note)),
    );
    h.run_steps(4);
    let full = widest(&h.ctx);
    assert_eq!(width(&h.ctx, NewKind::Note), full);
    assert!(
        h.query_by_label("Body: write").is_some()
            && h.query_by_label("Body: preview below").is_some()
    );

    h.get_by_label("Shrink the dialog").click();
    h.run_steps(4);
    assert_eq!(width(&h.ctx, NewKind::Note), NORMAL);

    h.get_by_label("Enlarge the dialog").click();
    h.run_steps(4);
    assert_eq!(width(&h.ctx, NewKind::Note), full);

    set_width(&h.ctx, NewKind::Note, 750.0);
    assert_eq!(width(&h.ctx, NewKind::Note), 750.0);

    for (k, expected) in [(NewKind::Card, NORMAL), (NewKind::Note, 750.0)] {
        apply(&mut h.state_mut().0, Msg::Modal(ModalMsg::SetKind(k)));
        h.run_steps(4);
        assert_eq!(width(&h.ctx, k), expected);
    }

    reset(&h.ctx);
    assert_eq!(width(&h.ctx, NewKind::Note), full);
}
