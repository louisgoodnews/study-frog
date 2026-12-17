use super::*;

#[test]
pub(super) fn working_on_the_item_adds_an_edit_event_and_opening_another_item_ends_the_visit() {
    let mut m = open_model();
    at(&mut m, 0.0);
    open(&mut m, CARD, 0xA);
    apply(
        &mut m,
        Msg::Editor(MsgEditor::Edit(EditAction::Title("Salut".into()))),
    );
    work(&mut m, 1, 20);
    let other = CARD.replace("0000000000000000000000000A", "0000000000000000000000000B");
    let doc = studyfrog_md::parse::parse_doc(&other).unwrap();
    let loaded = LoadedDoc {
        path: "s/b.md".into(),
        doc,
        hash: 2,
    };
    let fx = apply(
        &mut m,
        Msg::Editor(MsgEditor::DocumentLoaded(Uid(0xB), Ok(loaded))),
    );
    assert_eq!(
        recorded(&fx),
        [(ViewKind::View, 20_000), (ViewKind::Edit, 20_000)]
    );
    assert_eq!(
        m.state.view.as_ref().unwrap().uid,
        Uid(0xB),
        "a new visit has begun"
    );
}

#[test]
pub(super) fn nothing_is_recorded_when_tracking_is_switched_off() {
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::SetTrackViews(false)));
    assert!(m.state.app.views_untracked);
    at(&mut m, 0.0);
    open(&mut m, CARD, 0xA);
    assert!(m.state.view.is_none(), "no visit is timed");
    work(&mut m, 1, 30);
    assert!(
        recorded(&apply(
            &mut m,
            Msg::Vault(MsgVault::Navigate(Screen::Library))
        ))
        .is_empty()
    );
    let fx = apply(&mut m, Msg::Vault(MsgVault::SetTrackViews(true)));
    assert!(
        matches!(&fx[..], [Effect::Vault(EffectVault::SaveAppSettings(a))] if !a.views_untracked),
        "the choice is stored"
    );
}

#[test]
pub(super) fn switching_off_during_a_visit_drops_it_without_recording() {
    let mut m = open_model();
    at(&mut m, 0.0);
    open(&mut m, CARD, 0xA);
    work(&mut m, 1, 20);
    let fx = apply(&mut m, Msg::Vault(MsgVault::SetTrackViews(false)));
    assert!(recorded(&fx).is_empty() && m.state.view.is_none());
}

#[test]
pub(super) fn a_visit_records_how_long_the_text_should_take_to_read() {
    let mut m = open_model();
    at(&mut m, 0.0);
    open(&mut m, CARD, 0xA);
    work(&mut m, 1, 10);
    let fx = apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Library)));
    let expected: Vec<Option<u32>> = fx
        .iter()
        .filter_map(|e| match e {
            Effect::Rehearsal(EffectRehearsal::RecordView(v)) => Some(v.expected_ms),
            _ => None,
        })
        .collect();
    assert_eq!(
        expected,
        [Some(504)],
        "two words (front and back) at 238 words a minute"
    );
}
