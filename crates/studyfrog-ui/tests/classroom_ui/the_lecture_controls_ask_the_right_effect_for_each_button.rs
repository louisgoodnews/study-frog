use super::*;

#[test]
pub(super) fn the_lecture_controls_ask_the_right_effect_for_each_button() {
    let (_vault, m, _w) = started();
    let mut h = chat_harness(m);

    h.get_by_label("Continue lecture").click();
    h.run_steps(3);
    assert!(asked(&h, |e| matches!(
        e,
        Effect::Classroom(ClassroomEffect::Advance { .. })
    )));

    h.state_mut().0.state.classroom.busy = false;
    h.get_by_label("Ask Ada").click();
    h.run_steps(3);
    assert!(asked(&h, |e| matches!(
        e,
        Effect::Classroom(ClassroomEffect::AskStudent { student: 2, .. })
    )));

    h.state_mut().0.state.classroom.busy = false;
    h.get_by_label("Assign task").click();
    h.run_steps(3);
    assert!(asked(&h, |e| matches!(
        e,
        Effect::Classroom(ClassroomEffect::AssignTask {
            assignees: Assignees::Solo(1),
            ..
        })
    )));
}
