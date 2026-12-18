use super::*;

#[test]
pub(super) fn creating_succeeds_clears_the_forms_and_refreshes_the_open_stack() {
    let mut m = Model::default();
    apply(
        &mut m,
        Msg::Browse(MsgBrowse::Select(Selection::Stack("maths".into()))),
    );
    apply(
        &mut m,
        Msg::Browse(MsgBrowse::DraftEdited(DraftField::Front, "f".into())),
    );
    let info = studyfrog_service_info();
    let (state, fx) = update(m.state.clone(), Msg::Browse(MsgBrowse::Created(Ok(info))));
    let fx: Vec<Effect> = fx
        .into_iter()
        .filter(|e| !matches!(e, Effect::Notifications(_)))
        .collect();
    assert!(state.browser.draft.front.is_empty());
    assert_eq!(
        fx,
        [
            Effect::Browse(EffectBrowse::LoadItems(Selection::Stack("maths".into()))),
            Effect::Browse(EffectBrowse::LoadStatusCounts(Selection::Stack(
                "maths".into()
            )))
        ]
    );
    let (state, fx) = update(
        m.state,
        Msg::Browse(MsgBrowse::Created(Err("exists".into()))),
    );
    assert!(
        fx.is_empty() && state.browser.draft.front == "f",
        "a failure keeps what the user typed"
    );
}
