use super::*;

#[test]
pub(super) fn the_browser_buttons_ask_the_right_effects_and_delete_waits_for_the_confirm_button() {
    let (_vault, mut m, _w, _cfg) = saved_one();
    m.state.screen = Screen::Classroom;
    m.state.classroom.section = studyfrog_ui::classroom_types::ClassroomSection::Saved;
    let id = first_id(&m);
    let mut h = sized(m, 960.0, 640.0);

    h.get_by_label("Resume Classroom").click();
    h.run_steps(3);
    assert!(asked(&h, |e| matches!(
        e,
        Effect::Classroom(ClassroomEffect::Saved(SavedEffect::Load { .. }))
    )));

    h.state_mut().0.state.classroom.busy = false;
    h.get_by_label("Export Classroom to Markdown").click();
    h.run_steps(3);
    assert!(asked(&h, |e| matches!(
        e,
        Effect::Classroom(ClassroomEffect::Saved(SavedEffect::Export { id: x })) if *x == id
    )));

    h.get_by_label("Delete Classroom").click();
    h.run_steps(3);
    assert!(
        h.query_by_label("Keep it").is_some(),
        "the question is shown"
    );
    h.get_by_label("Confirm delete").click();
    h.run_steps(3);
    assert!(asked(&h, |e| matches!(
        e,
        Effect::Classroom(ClassroomEffect::Saved(SavedEffect::Delete { id: x })) if *x == id
    )));
}

#[test]
pub(super) fn a_session_started_from_the_form_is_listed_when_it_is_left() {
    let (_vault, mut m, _w) = started();
    assert!(
        m.state
            .classroom
            .saved
            .iter()
            .any(|s| s.title == "Classroom"),
        "the start stored the session and the list read it back"
    );
    let fx = classroom(&mut m, ClassroomMsg::Leave);
    assert!(
        fx.iter().any(|e| matches!(
            e,
            Effect::Classroom(ClassroomEffect::Saved(SavedEffect::List))
        )),
        "leaving asks for the list again"
    );
}
