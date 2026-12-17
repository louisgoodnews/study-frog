use super::*;

#[test]
pub(super) fn a_file_changed_elsewhere_blocks_the_save_until_reloaded() {
    let (mut m, mut w, dir) = open();
    open_item(&mut m, &mut w, 0xA);
    edit(&mut m, EditAction::Field(0, "mine".into()));
    fs::write(
        dir.path.join("s/alpha.md"),
        ALPHA.replace("See", "Elsewhere:"),
    )
    .unwrap();
    let fx = apply(&mut m, Msg::Editor(MsgEditor::SaveClicked));
    run_to_idle(&mut m, &mut w, fx);
    assert_eq!(m.state.notice.as_ref().unwrap().kind, NoticeKind::Error);
    assert!(
        m.state
            .notice
            .as_ref()
            .unwrap()
            .text
            .contains("outside StudyFrog")
    );
    assert!(
        fs::read_to_string(dir.path.join("s/alpha.md"))
            .unwrap()
            .contains("Elsewhere:"),
        "their edit is intact"
    );
    assert!(
        is_dirty(m.state.editor.as_ref().unwrap()),
        "my edit is still in the form"
    );

    let fx = apply(&mut m, Msg::Editor(MsgEditor::ReloadClicked));
    run_to_idle(&mut m, &mut w, fx);
    let e = m.state.editor.as_ref().unwrap();
    assert!(!is_dirty(e) && e.form.fields[0].text.contains("Elsewhere:"));
}
