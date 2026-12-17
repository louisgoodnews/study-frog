use super::*;

#[test]
pub(super) fn undo_and_redo_work_in_the_text_areas() {
    use eframe::egui::{Key, Modifiers};
    let mut h = harness(editing());
    h.run_steps(2);
    let body = |h: &egui_kittest::Harness<'_, common::views::App>| {
        h.state().0.state.editor.as_ref().unwrap().form.fields[0]
            .text
            .clone()
    };
    let before = body(&h);
    let role = eframe::egui::accesskit::Role::MultilineTextInput;
    h.get_by_role_and_label(role, "Body").focus();
    h.get_by_role_and_label(role, "Body")
        .type_text(" added words");
    h.run_steps(2);
    assert_ne!(body(&h), before);

    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(3);
    assert_eq!(body(&h), before, "undo restores the earlier text");
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
    h.run_steps(3);
    assert!(
        body(&h).ends_with(" added words"),
        "redo brings it back: {:?}",
        body(&h)
    );
}
