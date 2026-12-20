use super::*;

#[test]
pub(super) fn answering_widgets_accept_text_gaps_radio_and_checkbox_input() {
    let mut h = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(eframe::egui::vec2(1000.0, 1200.0))
        .build_ui_state(
            |ui, (model, effects): &mut common::views::App| {
                effects.extend(studyfrog_ui::model::frame(model, ui));
            },
            (answering_model(false), Vec::new()),
        );
    h.run_steps(2);
    assert_all_named(&h, "mock exam answering");
    for role in [Role::CheckBox, Role::RadioButton] {
        for node in h.query_all_by_role(role) {
            let lbl = node.accesskit_node().label().unwrap_or_default();
            assert!(!lbl.trim().is_empty(), "{role:?} missing label");
        }
    }

    h.get_by_label("Answer 1: Open question").focus();
    h.get_by_label("Answer 1: Open question")
        .type_text("Consistency");
    h.run_steps(2);

    h.get_by_label("Question 4 gap 1").focus();
    h.get_by_label("Question 4 gap 1").type_text("consistency");
    h.run_steps(1);
    h.key_press(Key::Tab);
    h.run_steps(1);
    h.get_by_label("Question 4 gap 2").focus();
    h.get_by_label("Question 4 gap 2").type_text("repeated");
    h.run_steps(2);

    h.get_by_label("Question 5: B. Consistency").click();
    h.run_steps(2);
    h.get_by_label("Question 6: A. Test-retest").click();
    h.run_steps(2);
    h.get_by_label("Question 6: C. Parallel forms").click();
    h.run_steps(2);

    let answers = &h.state().0.state.rehearse.mock.as_ref().unwrap().answers;
    assert_eq!(answers[0], ExamAnswer::Text("Consistency".to_owned()));
    assert_eq!(
        answers[3],
        ExamAnswer::Gaps(vec!["consistency".to_owned(), "repeated".to_owned()])
    );
    assert_eq!(answers[4], ExamAnswer::Single(Some(1)));
    assert_eq!(answers[5], ExamAnswer::Multiple(vec![true, false, true]));
}

#[test]
pub(super) fn locked_exam_disables_edits_and_hides_finish_button() {
    let mut m = answering_model(true);
    apply(&mut m, Msg::MockExam(MockExamMsg::AnswerSingle(4, 0)));
    let mut h = harness(m);
    h.run_steps(2);
    assert!(h.query_by_label("Finish and grade").is_none());
    let answers = &h.state().0.state.rehearse.mock.as_ref().unwrap().answers;
    assert_eq!(answers[4], ExamAnswer::Single(None));
}
