use super::*;

#[test]
pub(super) fn a_notification_list_belongs_to_its_vault() {
    let mut m = loaded();
    raise(&mut m, "mine");
    let fx = apply(&mut m, Msg::Vault(MsgVault::CloseVault));
    assert!(
        m.state.chrome.notifications.is_empty(),
        "leaving the vault leaves its list"
    );
    assert!(adds(&fx).is_empty());
    let fx = apply(
        &mut m,
        Msg::Vault(MsgVault::VaultOpened(Ok(common::views::info()))),
    );
    assert!(
        fx.contains(&Effect::Notifications(NotifyEffect::Load)),
        "the next vault's list is asked for"
    );
}
