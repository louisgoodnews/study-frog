use super::*;

#[test]
pub(super) fn a_file_changed_elsewhere_is_never_overwritten_until_the_user_chooses() {
    let (mut m, mut w, dir) = open();
    fs::write(dir.path.join("s/alpha.md"), ALPHA.replace("body", "theirs")).unwrap();
    let fx = type_text(&mut m, "mine ");
    run_to_idle(&mut m, &mut w, fx);
    let e = m.state.editor.as_ref().unwrap();
    assert!(e.conflict && e.fail.is_some() && is_dirty(e));
    assert!(on_disk(&dir).contains("theirs"));
    m.state.wall_ms = T0 + 10 * SAVE_AFTER_MS;
    assert_eq!(
        saves(&apply(&mut m, Msg::Vault(MsgVault::Tick))),
        0,
        "no retry on a conflict"
    );
    let fx = apply(&mut m, Msg::Editor(MsgEditor::CloseEditor));
    assert_eq!(saves(&fx), 0);
    assert_eq!(
        m.state.screen,
        Screen::Editor,
        "it stays so nothing is lost"
    );

    let fx = apply(&mut m, Msg::Editor(MsgEditor::KeepMineClicked));
    run_to_idle(&mut m, &mut w, fx);
    assert!(on_disk(&dir).contains("mine"));
    let e = m.state.editor.as_ref().unwrap();
    assert!(!e.conflict && e.fail.is_none() && !is_dirty(e));
}

#[test]
pub(super) fn a_failed_save_is_shown_and_retried_after_the_limit() {
    let (mut m, mut w, dir) = open();
    fs::remove_file(dir.path.join("s/alpha.md")).unwrap();
    let fx = type_text(&mut m, "lost ");
    run_to_idle(&mut m, &mut w, fx);
    let e = m.state.editor.as_ref().unwrap();
    assert!(e.fail.is_some() && !e.conflict && is_dirty(e));
    m.state.wall_ms = T0 + SAVE_AFTER_MS;
    assert_eq!(
        saves(&apply(&mut m, Msg::Vault(MsgVault::Tick))),
        1,
        "it tries again"
    );
}

#[test]
pub(super) fn leaving_after_a_save_raises_one_toast_that_goes_away_by_itself() {
    let (mut m, mut w, _dir) = open();
    let fx = type_text(&mut m, "one ");
    run_to_idle(&mut m, &mut w, fx);
    let fx = type_text(&mut m, "one two ");
    run_to_idle(&mut m, &mut w, fx);
    assert!(saved_toasts(&m).is_empty(), "no toast for each auto-save");
    let fx = apply(&mut m, Msg::Editor(MsgEditor::CloseEditor));
    run_to_idle(&mut m, &mut w, fx);
    assert_eq!(saved_toasts(&m), vec!["Saved Alpha".to_owned()]);
    apply(&mut m, Msg::Vault(MsgVault::Tick));
    assert_eq!(saved_toasts(&m).len(), 1, "still there right away");
    m.state.wall_ms += studyfrog_ui::editor_leave::TOAST_MS + 1;
    apply(&mut m, Msg::Vault(MsgVault::Tick));
    assert!(saved_toasts(&m).is_empty());
}

#[test]
pub(super) fn leaving_without_a_save_raises_no_toast() {
    let (mut m, mut w, _dir) = open();
    let fx = apply(&mut m, Msg::Editor(MsgEditor::CloseEditor));
    run_to_idle(&mut m, &mut w, fx);
    assert!(saved_toasts(&m).is_empty());
}
