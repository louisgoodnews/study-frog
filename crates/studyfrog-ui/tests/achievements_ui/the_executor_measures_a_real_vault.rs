use super::*;

#[test]
pub(super) fn the_executor_measures_a_real_vault() {
    let vault = sample_vault("ach");
    let mut worker = worker_new(None);
    execute(
        &mut worker,
        Effect::Vault(EffectVault::OpenVault(vault.path.display().to_string())),
        NOW_NS,
    );
    let msgs = execute(
        &mut worker,
        Effect::Reports(EffectReports::CheckAchievements),
        NOW_NS,
    );
    let Msg::Reports(MsgReports::AchievementsChecked(Ok(r))) = &msgs[0] else {
        panic!("{:?}", msgs[0])
    };
    assert!(
        r.entries
            .iter()
            .any(|e| e.rule == "first-run" && e.value == 0)
    );
    assert!(r.new.is_empty());
}
