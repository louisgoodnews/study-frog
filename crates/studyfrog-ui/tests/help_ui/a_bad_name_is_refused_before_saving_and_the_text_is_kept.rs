use super::*;

#[test]
pub(super) fn a_bad_name_is_refused_before_saving_and_the_text_is_kept() {
    let (_v, mut m, mut w) = opened("help-bad");
    send(&mut m, &mut w, Msg::Help(HelpMsg::ForScreen));
    help(&mut m, HelpMsg::New);
    help(&mut m, HelpMsg::EditText("# Kept".into()));
    help(&mut m, HelpMsg::EditName("a/b".into()));
    let fx = help(&mut m, HelpMsg::Save);
    assert!(!fx.iter().any(|e| matches!(e, Effect::Help(_))));
    let edit = m.state.help.edit.clone().unwrap();
    assert!(edit.problem.is_some());
    assert_eq!(edit.text, "# Kept");
    help(&mut m, HelpMsg::Cancel);
    assert!(m.state.help.edit.is_none());
}

#[test]
pub(super) fn the_assistant_reads_the_user_pages_only_when_asked_and_shows_them_before_sending() {
    use studyfrog_service::agent_vault::WikiContext;
    use studyfrog_ui::agent_types::AgentMsg;
    let mut m = Model::default();
    apply(
        &mut m,
        Msg::Vault(MsgVault::VaultOpened(Ok(common::views::info()))),
    );
    let page = studyfrog_service::help::UserPage {
        file: "Mine".into(),
        text: "# Mine".into(),
    };
    help(&mut m, HelpMsg::Loaded(Ok(vec![page])));
    let prepared = || Msg::Agent(AgentMsg::WikiPrepared(Ok(Box::new(WikiContext::default()))));
    apply(&mut m, prepared());
    assert!(m.state.agent.pending.as_ref().unwrap().items.is_empty());
    apply(&mut m, Msg::Agent(AgentMsg::UseHelpPages(true)));
    apply(&mut m, prepared());
    let pending = m.state.agent.pending.clone().unwrap();
    assert_eq!(pending.items.len(), 1);
    assert_eq!(pending.items[0].uid, "help:Mine");
    let fx = apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Agent)));
    assert!(fx.contains(&Effect::Help(HelpEffect::Load)), "read fresh");
}
