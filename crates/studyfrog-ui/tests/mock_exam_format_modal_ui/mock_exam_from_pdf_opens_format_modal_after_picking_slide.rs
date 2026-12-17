use super::*;

#[test]
pub(super) fn mock_exam_from_pdf_opens_format_modal_after_picking_slide() {
    let mut m = setup_rehearse();
    apply(&mut m, Msg::MockExam(MockExamMsg::OpenSlides));
    apply(
        &mut m,
        Msg::MockExam(MockExamMsg::Slides(Ok(vec![SlideChoice {
            path: "slides/week1.pdf".to_owned(),
            title: "Week 1 Slides".to_owned(),
        }]))),
    );
    let mut h = harness(m);
    h.run_steps(4);
    h.get_by_label("Week 1 Slides").click();
    h.run_steps(4);
    assert!(matches!(
        &h.state().0.state.modal,
        Some(Modal::MockExamFormat(modal))
            if matches!(&modal.source, ExamSource::Slide(p) if p == "slides/week1.pdf")
    ));
    h.get_by_label("Generate exam").click();
    h.run_steps(4);
    assert!(h.state().1.iter().any(|e| matches!(
        e,
        Effect::MockExam(MockExamEffect::Generate {
            source: ExamSource::Slide(p),
            ..
        }) if p == "slides/week1.pdf"
    )));
}
