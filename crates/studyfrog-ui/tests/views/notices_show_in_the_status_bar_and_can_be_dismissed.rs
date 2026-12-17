use super::*;

#[test]
pub(super) fn notices_show_in_the_status_bar_and_can_be_dismissed() {
    let mut m = open_model();
    m.state.notice = Some(studyfrog_ui::state::Notice {
        kind: NoticeKind::Error,
        text: "Checking the vault failed: disk gone".into(),
    });
    let mut h = harness(m);
    h.run();
    assert!(
        h.query_by_label("Checking the vault failed: disk gone")
            .is_some()
    );
    h.get_by_label("Dismiss").click();
    h.run();
    assert!(h.state().0.state.notice.is_none());
    assert!(
        h.query_by_label_contains("2 stacks · 11 items").is_some(),
        "the size of the vault is shown when there is no notice"
    );
}

#[test]
pub(super) fn ticks_never_stack_polls_and_resume_after_a_reply() {
    let mut h = harness(open_model());
    h.run_steps(12); // 3 seconds of egui time at the harness step of 0.25 s
    let polls = |h: &Harness<'_, App>| {
        h.state()
            .1
            .iter()
            .filter(|e| **e == Effect::Vault(EffectVault::PollVault))
            .count()
    };
    assert_eq!(
        polls(&h),
        1,
        "one poll stays outstanding however many ticks pass"
    );

    apply(
        &mut h.state_mut().0,
        Msg::Vault(MsgVault::VaultPolled(Ok(None))),
    );
    h.run_steps(8);
    assert_eq!(polls(&h), 2, "after the reply, the next tick polls again");
}

#[test]
pub(super) fn vault_switcher_shows_clean_folder_names_and_disambiguates_duplicates() {
    let mut m = open_model();
    m.state.app.recent = vec![
        "/home/user/Studium/WiSe/Kognitive Neurowissenschaft".into(),
        "/home/user/Studium/WiSe/Psychologische Diagnostik".into(),
        "/home/user/Master/WiSe/Psychologische Diagnostik".into(),
    ];
    apply(
        &mut m,
        Msg::Chrome(studyfrog_ui::chrome::ChromeMsg::ToggleMenu(
            studyfrog_ui::chrome::Menu::Vaults,
        )),
    );
    let mut h = harness(m);
    h.run();
    assert!(
        h.query_by_label("Kognitive Neurowissenschaft").is_some(),
        "unique vault shows only its folder basename"
    );
    assert!(
        h.query_by_label("Psychologische Diagnostik · Studium")
            .is_some()
            && h.query_by_label("Psychologische Diagnostik · Master")
                .is_some(),
        "clashing vault basenames disambiguate with the differing ancestor"
    );
    h.get_by_label("Kognitive Neurowissenschaft").click();
    h.run_steps(3);
    assert!(h.state().1.contains(&Effect::Vault(EffectVault::OpenVault(
        "/home/user/Studium/WiSe/Kognitive Neurowissenschaft".into()
    ))));
}
