use super::*;

#[test]
pub(super) fn a_finished_creation_closes_the_dialog_or_keeps_it_for_the_next_one() {
    let mut m = open_model();
    modal(&mut m, ModalMsg::OpenCreate);
    modal(&mut m, ModalMsg::Edit(Field::Text, "Q?".into()));
    modal(&mut m, ModalMsg::Edit(Field::Answer, "A".into()));
    modal(&mut m, ModalMsg::Edit(Field::Tags, "t".into()));
    modal(&mut m, ModalMsg::SetAnother(true));
    modal(&mut m, ModalMsg::Submit);
    let fx = {
        let o = outcome("french/q.md", "Q?", &m);
        modal(&mut m, ModalMsg::Created(o))
    };
    assert!(
        fx.contains(&Effect::Planner(EffectPlanner::LoadBoard))
            && fx.contains(&Effect::Planner(EffectPlanner::LoadSessions))
    );
    let f = form(&m);
    assert_eq!(
        (f.text.as_str(), f.answer.as_str(), f.title.as_str(), f.busy),
        ("", "", "", false),
        "fields are cleared"
    );
    assert_eq!(
        (f.kind, f.parent.as_deref(), f.tags.as_str(), f.another),
        (NewKind::Card, Some("french"), "t", true),
        "kind, stack and tags stay"
    );
    assert_eq!(m.state.notice.as_ref().unwrap().text, "Created \"Q?\".");

    modal(&mut m, ModalMsg::SetAnother(false));
    modal(&mut m, ModalMsg::Edit(Field::Text, "Q2?".into()));
    modal(&mut m, ModalMsg::Edit(Field::Answer, "A2".into()));
    modal(&mut m, ModalMsg::Submit);
    {
        let o = outcome("french/q2.md", "Q2?", &m);
        modal(&mut m, ModalMsg::Created(o))
    };
    assert!(
        m.state.modal.is_none(),
        "without 'create another' the dialog closes"
    );
}

#[test]
pub(super) fn a_new_stack_is_opened_and_a_refusal_keeps_the_form_with_its_reason() {
    let mut m = open_model();
    modal(&mut m, ModalMsg::OpenCreateStack);
    modal(&mut m, ModalMsg::Edit(Field::Title, "Verbs".into()));
    modal(&mut m, ModalMsg::Submit);
    modal(
        &mut m,
        ModalMsg::Created(Err("that folder is not a stack".into())),
    );
    let f = form(&m);
    assert_eq!(
        (f.busy, f.error.as_deref(), f.title.as_str()),
        (false, Some("that folder is not a stack"), "Verbs")
    );

    modal(&mut m, ModalMsg::Submit);
    let fx = {
        let o = outcome("french/verbs/_stack.md", "Verbs", &m);
        modal(&mut m, ModalMsg::Created(o))
    };
    assert_eq!(
        m.state.browser.selection,
        Selection::Stack("french/verbs".into())
    );
    assert_eq!(m.state.screen, Screen::Library);
    assert_eq!(
        fx,
        [
            Effect::Browse(EffectBrowse::LoadItems(Selection::Stack(
                "french/verbs".into()
            ))),
            Effect::Browse(EffectBrowse::LoadStatusCounts(Selection::Stack(
                "french/verbs".into()
            ))),
            Effect::Planner(EffectPlanner::LoadBoard),
            Effect::Planner(EffectPlanner::LoadSessions),
            Effect::Library(studyfrog_ui::library_bulk::LibraryEffect::LoadSummary(
                "french/verbs".into(),
                0
            )),
            Effect::Reports(EffectReports::BuildReports),
        ]
    );
}
