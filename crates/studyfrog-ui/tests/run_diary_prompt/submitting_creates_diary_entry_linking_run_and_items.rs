use super::*;

#[test]
#[allow(clippy::cognitive_complexity)]
pub(super) fn submitting_creates_diary_entry_linking_run_and_items() {
    let mut h = harness(running_model(RunMode::Flip));
    finish_run(&mut h);

    let run_uid = h
        .state()
        .0
        .state
        .rehearse
        .run
        .as_ref()
        .unwrap()
        .session
        .run
        .uid;
    let reviewed = h
        .state()
        .0
        .state
        .rehearse
        .run
        .as_ref()
        .unwrap()
        .session
        .queue
        .clone();

    h.get_by_label("Rate Energy level level 4").click();
    h.run_steps(2);
    h.get_by_label("Rate Focus & Attention level 5").click();
    h.run_steps(2);
    h.get_by_label("Rate Satisfaction & Retention level 4")
        .click();
    h.run_steps(2);

    h.get_by_label("Reflection").focus();
    h.get_by_label("Reflection").type_text("Felt in the zone");
    h.run_steps(2);

    h.get_by_label("Save entry (Enter)").click();
    h.run_steps(2);

    let save_effect = h
        .state()
        .1
        .iter()
        .find_map(|e| {
            if let Effect::Diary(DiaryEffect::SaveEntry(draft)) = e {
                Some(draft.clone())
            } else {
                None
            }
        })
        .expect("SaveEntry effect was dispatched");

    assert_eq!(save_effect.runs, vec![run_uid]);
    assert_eq!(save_effect.items, reviewed);
    assert_eq!(
        save_effect.ratings.get("energy"),
        Some(&RatingValue::Int(4))
    );
    assert_eq!(save_effect.ratings.get("focus"), Some(&RatingValue::Int(5)));
    assert_eq!(
        save_effect.ratings.get("satisfaction"),
        Some(&RatingValue::Int(4))
    );
    assert_eq!(save_effect.content, "Felt in the zone");
    assert!(save_effect.study_minutes.is_some());

    let dir = sample_vault("diary-prompt");
    let mut worker = worker_new(None);
    let msgs = execute(
        &mut worker,
        Effect::Vault(EffectVault::OpenVault(dir.path.to_string_lossy().into())),
        1000,
    );
    assert!(msgs.iter().any(|m| matches!(
        m,
        studyfrog_ui::msg::Msg::Vault(MsgVault::VaultOpened(Ok(_)))
    )));

    let save_msgs = execute(
        &mut worker,
        Effect::Diary(DiaryEffect::SaveEntry(save_effect.clone())),
        2000,
    );
    assert!(save_msgs.iter().any(|m| {
        matches!(
            m,
            studyfrog_ui::msg::Msg::Diary(studyfrog_ui::diary_msg::DiaryMsg::Saved(Ok(_)))
        )
    }));

    let date_str = studyfrog_core::civil::format_date(save_effect.date);
    let md_path = dir.path.join(format!("diary/{date_str}.md"));
    assert!(md_path.exists(), "Diary file was written");
    let content = std::fs::read_to_string(md_path).unwrap();
    assert!(content.contains(&format_ulid(run_uid)));
    for item_uid in &reviewed {
        assert!(content.contains(&format_ulid(*item_uid)));
    }
    assert!(content.contains("energy: 4"));
    assert!(content.contains("focus: 5"));
    assert!(content.contains("satisfaction: 4"));
    assert!(content.contains("Felt in the zone"));

    assert!(h.query_by_label("Session logged in diary.").is_some());
    h.get_by_label("Back to setup").click();
    h.run_steps(2);
    assert!(h.state().0.state.rehearse.run.is_none());
}
