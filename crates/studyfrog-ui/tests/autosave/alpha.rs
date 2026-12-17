use super::*;

pub(super) const ALPHA: &str =
    "---\nid: 0000000000000000000000000A\nkind: note\ntitle: Alpha\n---\nbody\n";

pub(super) const BETA: &str =
    "---\nid: 0000000000000000000000000B\nkind: note\ntitle: Beta\n---\nother\n";

pub(super) const T0: i64 = 1_800_000_000_000;

pub(super) fn open() -> (Model, Worker, common::TempDir) {
    let dir = temp_dir("autosave");
    fs::create_dir_all(dir.path.join("s")).unwrap();
    let stack = "---\nid: 00000000000000000000000001\nkind: stack\ntitle: S\n---\n";
    fs::write(dir.path.join("s/_stack.md"), stack).unwrap();
    fs::write(dir.path.join("s/alpha.md"), ALPHA).unwrap();
    fs::write(dir.path.join("s/beta.md"), BETA).unwrap();
    let (mut m, mut w) = (Model::default(), worker_new(None));
    let fx = apply(
        &mut m,
        Msg::Vault(MsgVault::OpenRecent(dir.path.display().to_string())),
    );
    run_to_idle(&mut m, &mut w, fx);
    m.state.wall_ms = T0;
    let fx = apply(&mut m, Msg::Browse(MsgBrowse::OpenItem(Uid(0xA))));
    run_to_idle(&mut m, &mut w, fx);
    (m, w, dir)
}

pub(super) fn type_text(m: &mut Model, text: &str) -> Vec<Effect> {
    apply(
        m,
        Msg::Editor(MsgEditor::Edit(EditAction::Field(0, text.into()))),
    )
}

pub(super) fn on_disk(dir: &common::TempDir) -> String {
    fs::read_to_string(dir.path.join("s/alpha.md")).unwrap()
}

pub(super) fn saved_toasts(m: &Model) -> Vec<String> {
    let titles = m.state.toasts.iter().map(|t| t.title.clone());
    titles.filter(|t| t.starts_with("Saved ")).collect()
}

pub(super) fn saves(fx: &[Effect]) -> usize {
    fx.iter()
        .filter(|e| matches!(e, Effect::Editor(EffectEditor::SaveDocument { .. })))
        .count()
}

#[test]
pub(super) fn a_token_is_finished_by_a_whitespace_or_line_break_typed_into_the_text() {
    assert!(token_done("hello", "hello "));
    assert!(token_done("hello", "hello\n"));
    assert!(token_done("a c", "a b c"), "a space typed in the middle");
    assert!(!token_done("hello", "hello w"));
    assert!(
        !token_done("hello ", "hello"),
        "a deletion finishes nothing"
    );
    assert!(!token_done("same", "same"));
    assert!(token_done("", " "));
    assert!(!token_done("ä", "äö"), "multi-byte characters are fine");
}

#[test]
pub(super) fn typing_a_word_saves_when_the_space_after_it_is_typed_and_not_before() {
    let (mut m, mut w, dir) = open();
    assert_eq!(saves(&type_text(&mut m, "body wor")), 0);
    assert!(is_dirty(m.state.editor.as_ref().unwrap()));
    let fx = type_text(&mut m, "body word ");
    assert_eq!(saves(&fx), 1);
    run_to_idle(&mut m, &mut w, fx);
    assert!(on_disk(&dir).contains("body word"));
    let e = m.state.editor.as_ref().unwrap();
    assert!(!is_dirty(e) && e.saves == 1 && e.dirty_since.is_none());
}

#[test]
pub(super) fn text_without_a_whitespace_is_saved_after_five_seconds_and_a_pause_alone_saves_nothing()
 {
    let (mut m, mut w, dir) = open();
    type_text(&mut m, "body wor");
    m.state.wall_ms = T0 + SAVE_AFTER_MS - 1;
    assert_eq!(
        saves(&apply(&mut m, Msg::Vault(MsgVault::Tick))),
        0,
        "a short pause does not save"
    );
    assert!(!on_disk(&dir).contains("wor"));
    m.state.wall_ms = T0 + SAVE_AFTER_MS;
    let fx = apply(&mut m, Msg::Vault(MsgVault::Tick));
    assert_eq!(saves(&fx), 1);
    run_to_idle(&mut m, &mut w, fx);
    assert!(on_disk(&dir).contains("body wor"));
}

#[test]
pub(super) fn only_one_save_runs_and_what_is_typed_meanwhile_is_saved_right_after() {
    let (mut m, mut w, dir) = open();
    let first = type_text(&mut m, "one ");
    assert_eq!(saves(&first), 1);
    let second = type_text(&mut m, "one two ");
    assert_eq!(saves(&second), 0, "the first save is still running");
    let mut fx = first;
    fx.extend(second);
    run_to_idle(&mut m, &mut w, fx);
    assert!(on_disk(&dir).contains("one two"), "{}", on_disk(&dir));
    assert!(!is_dirty(m.state.editor.as_ref().unwrap()));
}

#[test]
pub(super) fn leaving_the_editor_or_opening_another_item_saves_first() {
    let (mut m, mut w, dir) = open();
    type_text(&mut m, "kept");
    let fx = apply(&mut m, Msg::Editor(MsgEditor::CloseEditor));
    assert_eq!(saves(&fx), 1);
    assert_eq!(
        m.state.screen,
        Screen::Editor,
        "it leaves once the file is safe"
    );
    run_to_idle(&mut m, &mut w, fx);
    assert!(on_disk(&dir).contains("kept"));
    assert_eq!(m.state.screen, Screen::Library);

    let fx = apply(&mut m, Msg::Browse(MsgBrowse::OpenItem(Uid(0xA))));
    run_to_idle(&mut m, &mut w, fx);
    type_text(&mut m, "again");
    let fx = apply(&mut m, Msg::Browse(MsgBrowse::OpenItem(Uid(0xB))));
    run_to_idle(&mut m, &mut w, fx);
    assert!(on_disk(&dir).contains("again"));
    assert_eq!(m.state.editor.as_ref().unwrap().uid, Uid(0xB));
}
