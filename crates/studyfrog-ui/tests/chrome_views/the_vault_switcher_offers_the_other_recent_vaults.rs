use super::*;

#[test]
pub(super) fn the_vault_switcher_offers_the_other_recent_vaults() {
    let mut m = open_model();
    m.state.app.recent = vec!["/v/notes".into(), "/v/other".into()];
    let mut h = harness(m);
    h.run();
    h.get_by_label("Switch vault").click();
    h.run();
    assert!(
        h.query_by_label("/v/notes").is_none(),
        "the open vault is not offered as a raw path"
    );
    h.get_by_label("other").click();
    h.run();
    assert!(
        h.state()
            .1
            .contains(&Effect::Vault(EffectVault::OpenVault("/v/other".into())))
    );
}
