use super::*;

#[test]
pub(super) fn achievements_list_the_entries_with_their_progress() {
    let (vault, logs) = (sample_vault("ctl-ach"), temp_dir("ctl-ach-logs"));
    let mut e = engine(&vault.path, &logs.path, policy_default());
    let r = ask(&mut e, "achievements");
    assert_eq!(r["ok"], true, "{r}");
    let entries = r["result"]["entries"].as_array().unwrap();
    assert!(!entries.is_empty(), "{r}");
    assert!(
        entries[0]["title"].is_string() && entries[0]["unlocked"].is_boolean(),
        "{r}"
    );
    let stacks = ask(&mut e, "achievements filter stack french");
    assert_eq!(stacks["ok"], true, "{stacks}");
    assert!(
        stacks["result"]["count"].as_u64().unwrap() <= entries.len() as u64,
        "{stacks}"
    );
}

#[test]
pub(super) fn the_graph_answers_its_nodes_and_edges() {
    let (vault, logs) = (sample_vault("ctl-graph"), temp_dir("ctl-graph-logs"));
    let mut e = engine(&vault.path, &logs.path, policy_default());
    let r = ask(&mut e, "graph");
    assert_eq!(r["ok"], true, "{r}");
    assert_eq!(r["result"]["nodes"], 4, "{r}");
    assert!(r["result"]["edges"].is_u64(), "{r}");
}

#[test]
pub(super) fn the_assistant_without_a_model_answers_not_configured() {
    let (vault, logs) = (sample_vault("ctl-agent"), temp_dir("ctl-agent-logs"));
    let mut e = engine(&vault.path, &logs.path, policy_default());
    let r = ask(&mut e, "assistant");
    assert_eq!(r["ok"], true, "{r}");
    assert_eq!(r["result"]["configured"], false, "{r}");
    let sent = ask(&mut e, "assistant send Explain recall");
    assert_eq!(sent["ok"], false, "{sent}");
    assert!(
        sent["error"].as_str().unwrap().contains("not configured"),
        "{sent}"
    );
}

#[test]
pub(super) fn settings_list_the_sections_and_set_the_slow_answer_notice() {
    let (vault, logs) = (sample_vault("ctl-settings"), temp_dir("ctl-settings-logs"));
    let mut e = engine(&vault.path, &logs.path, policy_default());
    let r = ask(&mut e, "settings");
    assert_eq!(r["ok"], true, "{r}");
    assert!(
        r["result"]["sections"].as_array().unwrap().len() >= 5,
        "{r}"
    );
    let off = ask(&mut e, "settings slow-answer off");
    assert_eq!(off["result"]["slow_answer_notice"], false, "{off}");
    let on = ask(&mut e, "settings slow-answer on");
    assert_eq!(on["result"]["slow_answer_notice"], true, "{on}");
}

#[test]
pub(super) fn match_is_inactive_until_started_and_then_has_tiles() {
    let (vault, logs) = (sample_vault("ctl-match"), temp_dir("ctl-match-logs"));
    // Match mode deduplicates identical pairs; give `b.md` distinct content so 2+ pairs exist.
    std::fs::write(
        vault.path.join("french/b.md"),
        "---\nid: 0000000000000000000000000B\nkind: card\ntitle: B\n---\nq2\n???\na2\n",
    )
    .unwrap();
    let mut e = engine(&vault.path, &logs.path, policy_default());
    assert_eq!(ask(&mut e, "match")["result"]["active"], false);
    let started = ask(&mut e, "match start");
    assert_eq!(started["ok"], true, "{started}");
    assert_eq!(started["result"]["active"], true, "{started}");
    assert!(
        started["result"]["tiles"].as_u64().unwrap() >= 2,
        "{started}"
    );
}

#[test]
pub(super) fn folders_list_the_entries_and_open_a_folder_with_its_children() {
    let (vault, logs) = (sample_vault("ctl-folders"), temp_dir("ctl-folders-logs"));
    let mut e = engine(&vault.path, &logs.path, policy_default());
    let r = ask(&mut e, "folders");
    assert_eq!(r["ok"], true, "{r}");
    assert!(
        r["result"]["entries"]
            .to_string()
            .contains("\"path\":\"french\""),
        "{r}"
    );
    let opened = ask(&mut e, "folders open french");
    assert_eq!(opened["ok"], true, "{opened}");
    assert_eq!(opened["result"]["expanded"], true, "{opened}");
    assert!(
        opened["result"]["children"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c == "a.md"),
        "{opened}"
    );
    let missing = ask(&mut e, "folders open nowhere");
    assert!(
        missing["error"]
            .as_str()
            .unwrap()
            .contains("no file or folder"),
        "{missing}"
    );
}
