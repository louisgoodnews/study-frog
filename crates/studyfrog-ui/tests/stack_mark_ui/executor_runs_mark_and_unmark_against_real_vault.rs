use super::*;

#[test]
pub(super) fn executor_runs_mark_and_unmark_against_real_vault() {
    let vault = sample_vault("stack-mark-ui");
    let mut w = worker_new(None);
    execute(
        &mut w,
        Effect::Vault(EffectVault::OpenVault(vault.path.display().to_string())),
        NOW_NS,
    );

    // 1. Create a normal folder on disk
    let msgs = execute(
        &mut w,
        Effect::StackMark(StackMarkEffect::CreateFolder {
            parent: None,
            name: "notes".into(),
        }),
        NOW_NS,
    );
    assert!(matches!(
        &msgs[0],
        Msg::Modal(ModalMsg::CreatedFolder(Ok(_)))
    ));
    assert!(vault.path.join("notes").is_dir());
    assert!(!vault.path.join("notes/_stack.md").exists());

    // 2. Mark the folder as a stack
    let msgs = execute(
        &mut w,
        Effect::StackMark(StackMarkEffect::Mark("notes".into())),
        NOW_NS,
    );
    let Msg::Modal(ModalMsg::Marked(Ok((info, _mark_snap, created)))) = &msgs[0] else {
        panic!("failed to mark: {:?}", msgs[0]);
    };
    assert_eq!(created.title, "notes");
    assert!(vault.path.join("notes/_stack.md").exists());
    assert!(info.overview.stacks.iter().any(|s| s.folder == "notes"));

    // 3. Plan unmark
    let msgs = execute(
        &mut w,
        Effect::StackMark(StackMarkEffect::PlanUnmark("notes".into())),
        NOW_NS,
    );
    assert!(matches!(
        &msgs[0],
        Msg::Modal(ModalMsg::UnmarkPlanLoaded(Ok(_)))
    ));

    // 4. Unmark stack
    let msgs = execute(
        &mut w,
        Effect::StackMark(StackMarkEffect::Unmark("notes".into())),
        NOW_NS,
    );
    let Msg::Modal(ModalMsg::Unmarked(Ok((_info, unmark_snap, _plan)))) = &msgs[0] else {
        panic!("failed to unmark: {:?}", msgs[0]);
    };
    assert!(!vault.path.join("notes/_stack.md").exists());

    // 5. Undo unmark restores stack
    let msgs = execute(
        &mut w,
        Effect::StackMark(StackMarkEffect::Undo(unmark_snap.clone())),
        NOW_NS,
    );
    assert!(matches!(&msgs[0], Msg::Modal(ModalMsg::MarkUndone(Ok(_)))));
    assert!(vault.path.join("notes/_stack.md").exists());
}
