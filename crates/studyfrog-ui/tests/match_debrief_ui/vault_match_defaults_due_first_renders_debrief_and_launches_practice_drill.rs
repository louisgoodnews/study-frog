use super::*;

#[test]
pub(super) fn vault_match_defaults_due_first_renders_debrief_and_launches_practice_drill() {
    let dir = temp_vault("match_debrief_ui");
    put_stack(&dir.0, "stack/_stack.md", 1, "Core");
    for i in 1..=3u128 {
        put_card(
            &dir.0,
            &format!("stack/c{i}.md"),
            10 + i,
            &format!("Prompt {i}"),
            &format!("Answer {i}"),
        );
    }

    let now_ns = T0 * 1_000_000;
    let (mut model, mut worker) = open_and_enter_match(&dir.0, now_ns);
    let ms = model.state.match_state.as_ref().unwrap();
    assert_eq!(ms.filter, MatchFilter::DueFirst);
    assert_eq!(ms.entry_pool.len(), 3);
    assert_eq!(ms.round_entries.len(), 3);

    let (p0, a1) = (
        tile_idx(&model, 0, TileKind::Prompt),
        tile_idx(&model, 1, TileKind::Answer),
    );
    let _ = apply(&mut model, Msg::Match(MatchMsg::SelectTile(p0)));
    let _ = apply(&mut model, Msg::Match(MatchMsg::SelectTile(a1)));
    match_all(&mut model, 3);

    let ms_done = model.state.match_state.as_ref().unwrap();
    let debrief = ms_done.debrief.as_ref().expect("debrief built");
    let expected_uids: Vec<Uid> = debrief
        .missed_pair_ids
        .iter()
        .map(|&pid| ms_done.round_entries[pid].uid)
        .collect();
    assert_eq!(expected_uids.len(), 2);

    let mut h = harness(model);
    h.run_steps(4);
    assert!(h.query_by_label("Match Complete").is_some());
    assert!(
        h.query_by_label_contains("First-try accuracy: 33%")
            .is_some()
    );
    assert_eq!(h.query_all_by_label_contains("Confused with:").count(), 2);
    assert!(h.query_by_label("Drill missed items (2)").is_some());
    assert_all_named(&h, "match debrief screen");

    h.get_by_label("Drill missed items (2)").click();
    h.run_steps(2);
    let (mut model, effects) = h.into_state();
    run_effects(&mut model, &mut worker, effects, now_ns);

    assert_eq!(model.state.screen, Screen::Rehearse);
    let run = &model.state.rehearse.run.as_ref().unwrap().session.run;
    assert_eq!(run.mode, RunMode::Flip);
    assert_eq!(run.plan.effect, ScheduleEffect::PracticeOnly);
    assert_eq!(run.queue, expected_uids);
}

#[test]
pub(super) fn mastered_only_round_shows_anti_farming_nudge_and_switches_to_due_first() {
    let dir = temp_vault("match_nudge_ui");
    put_stack(&dir.0, "mastered/_stack.md", 1, "Mastered");
    put_stack(&dir.0, "due/_stack.md", 2, "Due");
    put_card(&dir.0, "mastered/m1.md", 21, "Mastered P1", "Mastered A1");
    put_card(&dir.0, "mastered/m2.md", 22, "Mastered P2", "Mastered A2");
    put_card(&dir.0, "due/d1.md", 30, "Due P1", "Due A1");
    {
        let (session, _) = open_vault(dir.0.to_str().unwrap()).unwrap();
        seed_mastered(&session, Uid(21));
        seed_mastered(&session, Uid(22));
    }

    let now_ns = (T0 + 8 * DAY_MS) * 1_000_000;
    let (mut model, mut worker) = open_and_enter_match(&dir.0, now_ns);
    let fx = apply(
        &mut model,
        Msg::Match(MatchMsg::SetFilter(MatchFilter::All)),
    );
    run_effects(&mut model, &mut worker, fx, now_ns);

    let ms = model.state.match_state.as_mut().unwrap();
    ms.round_entries = ms
        .entry_pool
        .iter()
        .filter(|e| e.uid != Uid(30))
        .cloned()
        .collect();
    ms.pairs_source = ms
        .round_entries
        .iter()
        .map(|e| (e.prompt.clone(), e.answer.clone()))
        .collect();
    ms.session = match_session_new(&ms.pairs_source, 0, 5);
    match_all(&mut model, 2);

    let mut h = harness(model);
    h.run_steps(4);
    assert!(
        h.query_by_label_contains("This round covered mastered items only")
            .is_some()
    );
    assert!(h.query_by_label("Switch to Due first").is_some());
    assert_all_named(&h, "match mastered-only anti-farming nudge");

    h.get_by_label("Switch to Due first").click();
    h.run_steps(2);
    let (model, _) = h.into_state();
    assert_eq!(
        model.state.match_state.as_ref().unwrap().filter,
        MatchFilter::DueFirst
    );
}
