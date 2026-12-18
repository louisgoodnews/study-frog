use super::*;

#[test]
pub(super) fn the_executor_refuses_to_change_a_review_that_does_not_exist() {
    let vault = sample_vault("rerate");
    let mut worker = worker_new(None);
    execute(
        &mut worker,
        Effect::Vault(EffectVault::OpenVault(vault.path.display().to_string())),
        NOW_NS,
    );
    let msgs = execute(
        &mut worker,
        Effect::Rehearsal(EffectRehearsal::Rerate {
            item: Uid(10),
            expected: Rating::Good,
            to: Rating::Easy,
        }),
        NOW_NS,
    );
    assert!(
        matches!(&msgs[0], Msg::Rehearsal(MsgRehearsal::Rerated(Uid(10), Err(e))) if e.contains("changed")),
        "{:?}",
        msgs[0]
    );
}
