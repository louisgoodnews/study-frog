use super::*;

#[test]
pub(super) fn a_picked_option_replaces_the_one_before_and_goes_with_save() {
    let mut m = open_model();
    apply(&mut m, Msg::Prompts(PromptsMsg::Pick("depth", 1)));
    apply(&mut m, Msg::Prompts(PromptsMsg::Pick("depth", 3)));
    assert_eq!(m.state.prompts_view.picks, [("depth".to_owned(), 3)]);
    let fx = apply(&mut m, Msg::Prompts(PromptsMsg::Save("explain")));
    assert!(fx.contains(&Effect::Prompts(PromptsEffect::Export(
        vec!["explain"],
        vec![("depth".to_owned(), 3)]
    ))));
}

#[test]
pub(super) fn the_assistant_tab_points_to_the_screen_and_the_screen_is_in_the_sidebar() {
    let mut m = open_model();
    apply(&mut m, Msg::Agent(AgentMsg::Tab(AgentTab::Prompts)));
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Agent)));
    let mut h = harness(m);
    h.run_steps(4);
    assert!(h.query_by_label("Open Prompts").is_some());
    assert!(
        h.query_by_label("Copy to clipboard").is_none(),
        "no second copy"
    );
    let mut h = harness(on_the_tab());
    h.run_steps(4);
    assert!(h.query_all_by_label("Prompts").count() >= 1);
}

#[test]
pub(super) fn the_search_matches_the_category_name_too() {
    let mut m = on_the_tab();
    apply(&mut m, Msg::Prompts(PromptsMsg::Query("tutoring".into())));
    assert_eq!(ids(&m), ["exam", "socratic"]);
}
