use super::*;

pub(super) fn modal(m: &mut Model, msg: ModalMsg) -> Vec<Effect> {
    apply(m, Msg::Modal(msg))
}

pub(super) fn form(m: &Model) -> studyfrog_ui::modal::CreateForm {
    match &m.state.modal {
        Some(Modal::Create(f)) => f.clone(),
        other => panic!("no create dialog: {other:?}"),
    }
}

pub(super) fn outcome(path: &str, title: &str, m: &Model) -> Result<Box<CreateOutcome>, String> {
    Ok(Box::new(CreateOutcome {
        info: m.state.vault.clone().unwrap(),
        created: Created {
            title: title.into(),
            path: path.into(),
            uid: None,
        },
        warnings: Vec::new(),
    }))
}

#[test]
pub(super) fn the_dialog_starts_on_a_card_in_the_open_stack_or_on_a_stack_when_there_are_none() {
    let mut m = open_model();
    modal(&mut m, ModalMsg::OpenCreate);
    let f = form(&m);
    assert_eq!(
        (f.kind, f.parent.as_deref()),
        (NewKind::Card, Some("french")),
        "the first stack when none is open"
    );
    apply(
        &mut m,
        Msg::Browse(MsgBrowse::Select(Selection::Stack("maths".into()))),
    );
    modal(&mut m, ModalMsg::OpenCreate);
    assert_eq!(
        form(&m).parent.as_deref(),
        Some("maths"),
        "the stack that is open"
    );
    modal(&mut m, ModalMsg::OpenCreateStack);
    assert_eq!(form(&m).kind, NewKind::Stack);
    modal(&mut m, ModalMsg::Close);
    assert!(m.state.modal.is_none());

    let mut empty = open_model();
    empty.state.vault.as_mut().unwrap().overview = VaultOverview::default();
    modal(&mut empty, ModalMsg::OpenCreate);
    let f = form(&empty);
    assert_eq!(
        (f.kind, f.parent),
        (NewKind::Stack, None),
        "with no stack there is only a stack to make"
    );
}

#[test]
pub(super) fn every_kind_says_what_is_missing_and_everything_but_a_stack_needs_a_parent() {
    let mut m = open_model();
    modal(&mut m, ModalMsg::OpenCreate);
    let mut f = form(&m);
    assert!(problem(&f).unwrap().contains("front and a back"));
    f.text = "Q?".into();
    f.answer = "A".into();
    assert_eq!(problem(&f), None);
    f.parent = None;
    assert!(problem(&f).unwrap().contains("Choose the stack"));
    f.kind = NewKind::Note;
    f.parent = Some("french".into());
    assert!(problem(&f).unwrap().contains("title"));
    f.title = "Plan".into();
    assert_eq!(problem(&f), None, "a note needs a title, not a body");
    f.kind = NewKind::Question;
    f.answer.clear();
    assert!(
        problem(&f)
            .unwrap()
            .contains("prompt and a reference answer")
    );
    f.kind = NewKind::Stack;
    f.parent = None;
    assert_eq!(problem(&f), None, "a top-level stack with a title is fine");
    f.title = " ".into();
    assert!(problem(&f).unwrap().contains("title"));
}

#[test]
pub(super) fn submitting_sends_one_request_with_clean_values_and_a_second_press_waits() {
    let mut m = open_model();
    modal(&mut m, ModalMsg::OpenCreate);
    assert!(
        modal(&mut m, ModalMsg::Submit).is_empty(),
        "nothing typed yet"
    );
    assert!(form(&m).error.is_some());
    modal(&mut m, ModalMsg::Edit(Field::Text, "Bonjour?".into()));
    assert!(form(&m).error.is_none(), "typing clears the complaint");
    modal(&mut m, ModalMsg::Edit(Field::Answer, "Hello".into()));
    modal(&mut m, ModalMsg::Edit(Field::Title, "  Greeting ".into()));
    modal(&mut m, ModalMsg::Edit(Field::Tags, "geo, ,easy ".into()));
    let fx = modal(&mut m, ModalMsg::Submit);
    assert_eq!(
        fx,
        [Effect::Import(EffectImport::CreateItem {
            kind: NewKind::Card,
            title: "Greeting".into(),
            text: "Bonjour?".into(),
            answer: "Hello".into(),
            hint: String::new(),
            tags: vec!["geo".into(), "easy".into()],
            parent: Some("french".into()),
            due: None,
            also_in: None,
            choices: (Some(Priority::Medium), Some(Difficulty::Difficult)),
            answer_type: studyfrog_ui::view::choice_body::AnswerType::Open,
        })]
    );
    assert!(form(&m).busy);
    assert!(
        modal(&mut m, ModalMsg::Submit).is_empty(),
        "no second request while one is running"
    );
}
