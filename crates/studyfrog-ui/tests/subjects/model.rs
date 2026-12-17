use super::*;

pub(super) fn model() -> Model {
    let mut m = open_model();
    m.state.screen = Screen::Settings;
    m.state.app.settings_tab = Some("subjects".into());
    let book = SubjectBook {
        teachers: vec!["Rivera".into()],
        subjects: vec![Subject {
            name: "Maths".into(),
            teacher: Some("Rivera".into()),
        }],
    };
    apply(&mut m, Msg::Subjects(SubjectsMsg::Loaded(Ok((book, None)))));
    m
}

pub(super) fn open_doc(m: &mut Model, path: &str, text: &str) {
    use studyfrog_core::uid::Uid;
    use studyfrog_service::document::LoadedDoc;
    let doc = studyfrog_md::parse::parse_doc(text).unwrap();
    apply(
        m,
        Msg::Editor(MsgEditor::DocumentLoaded(
            Uid(0xA),
            Ok(LoadedDoc {
                path: path.into(),
                doc,
                hash: 1,
            }),
        )),
    );
}

#[test]
pub(super) fn the_settings_list_teachers_and_subjects_with_their_teacher() {
    let mut h = harness(model());
    h.run_steps(2);
    for text in [
        "Subjects and teachers",
        "Rivera",
        "Maths",
        "Remove teacher Rivera",
        "Remove subject Maths",
        "Teacher of Maths",
    ] {
        assert!(h.query_all_by_label(text).count() >= 1, "missing {text}");
    }
    assert_all_named(&h, "subjects section");
}

#[test]
pub(super) fn adding_and_removing_store_the_whole_book() {
    let mut m = model();
    apply(
        &mut m,
        Msg::Subjects(SubjectsMsg::TeacherDraft("Chen".into())),
    );
    let fx = apply(&mut m, Msg::Subjects(SubjectsMsg::AddTeacher));
    let [Effect::Vault(EffectVault::SaveSubjects(book))] = &fx[..] else {
        panic!("{fx:?}")
    };
    assert_eq!(book.teachers, ["Rivera", "Chen"]);
    apply(
        &mut m,
        Msg::Subjects(SubjectsMsg::SubjectDraft("Physics".into())),
    );
    apply(
        &mut m,
        Msg::Subjects(SubjectsMsg::SubjectTeacher(Some("Chen".into()))),
    );
    let fx = apply(&mut m, Msg::Subjects(SubjectsMsg::AddSubject));
    let [Effect::Vault(EffectVault::SaveSubjects(book))] = &fx[..] else {
        panic!("{fx:?}")
    };
    assert_eq!(
        book.subjects[1],
        Subject {
            name: "Physics".into(),
            teacher: Some("Chen".into())
        }
    );
    let fx = apply(
        &mut m,
        Msg::Subjects(SubjectsMsg::SetTeacher("Maths".into(), None)),
    );
    assert!(
        matches!(&fx[..], [Effect::Vault(EffectVault::SaveSubjects(b))] if b.subjects[0].teacher.is_none())
    );
    assert!(
        apply(&mut m, Msg::Subjects(SubjectsMsg::AddTeacher)).is_empty(),
        "an empty name is refused"
    );
    assert!(
        m.state
            .notice
            .as_ref()
            .unwrap()
            .text
            .contains("teacher's name")
    );
}

#[test]
pub(super) fn a_failed_save_is_reported_and_the_old_book_stays() {
    let mut m = model();
    apply(
        &mut m,
        Msg::Subjects(SubjectsMsg::Loaded(Err("disk full".into()))),
    );
    assert!(m.state.notice.as_ref().unwrap().text.contains("disk full"));
    assert_eq!(m.state.subjects.book.teachers, ["Rivera"]);
}
