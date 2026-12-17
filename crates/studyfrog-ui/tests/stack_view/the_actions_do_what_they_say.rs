use super::*;

#[test]
pub(super) fn the_actions_do_what_they_say() {
    let mut h = harness(open_french());
    h.run_steps(4);
    h.get_by_label("Start rehearsal").click();
    h.run_steps(4);
    assert_eq!(h.state().0.state.screen, Screen::Rehearse);

    let mut h = harness(open_french());
    h.run_steps(4);
    h.get_by_label("More actions").click();
    h.run_steps(4);
    h.get_by_label("Details").click();
    h.run_steps(4);
    assert!(
        h.state()
            .1
            .iter()
            .any(|e| matches!(e, Effect::Editor(EffectEditor::LoadDocument(_)))),
        "{:?}",
        h.state().1
    );
}

#[test]
pub(super) fn through_the_worker_the_summary_arrives_and_the_status_chip_writes_the_stack_file() {
    let (vault, mut model, mut worker) = opened("stack-view");
    send(
        &mut model,
        &mut worker,
        Msg::Vault(MsgVault::Navigate(Screen::Library)),
    );
    send(
        &mut model,
        &mut worker,
        Msg::Browse(MsgBrowse::Select(Selection::Stack("french".into()))),
    );
    let (folder, _, sum) = model
        .state
        .library
        .stack_view
        .summary
        .clone()
        .expect("summary read");
    assert_eq!(folder, "french");
    assert_eq!(sum.types, [1, 2, 0], "one note and two cards");
    assert!(model.state.library.stack_view.loading.is_none());

    send(
        &mut model,
        &mut worker,
        stack(StackViewMsg::SetStatus(Uid(1), Some(Status::Paused))),
    );
    assert!(
        std::fs::read_to_string(vault.path.join("french/_stack.md"))
            .unwrap()
            .contains("status: paused")
    );
    let row = model.state.vault.as_ref().unwrap().overview.stacks[0].status;
    assert_eq!(row, Some(Status::Paused));
    std::fs::create_dir_all(vault.path.join("verbs")).unwrap();
    std::fs::write(
        vault.path.join("verbs/_stack.md"),
        "---\nid: 00000000000000000000000002\nkind: stack\ntitle: Verbs\n---\n",
    )
    .unwrap();
    send(
        &mut model,
        &mut worker,
        stack(StackViewMsg::MoveStack("verbs".into(), "french".into())),
    );
    assert!(vault.path.join("french/verbs/_stack.md").is_file());
    send(
        &mut model,
        &mut worker,
        stack(StackViewMsg::MoveStack(
            "french/verbs".into(),
            String::new(),
        )),
    );
    assert!(vault.path.join("verbs/_stack.md").is_file());
}
