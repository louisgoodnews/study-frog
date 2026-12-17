use super::*;

#[test]
pub(super) fn stored_lectures_are_listed_after_a_restart() {
    // BUG-0044: the Timetable view drew `planner.timetable`, which only a save filled.
    let (vault, _model, _worker) = opened("tt-restart");
    let path = vault.path.display().to_string();
    {
        let (mut session, _) = studyfrog_service::session::open_vault(&path).unwrap();
        save_timetable_entry_checked(&mut session, statistik_lecture()).unwrap();
    }

    // Restart: a fresh app on the same vault, then the calendar is opened.
    let mut model = Model::default();
    model.state.app.tutorial_offered = true;
    let mut worker = worker_new(None);
    run_to_idle(
        &mut model,
        &mut worker,
        vec![Effect::Vault(EffectVault::OpenVault(path))],
    );
    send(
        &mut model,
        &mut worker,
        studyfrog_ui::msg::Msg::Vault(MsgVault::Navigate(Screen::Calendar)),
    );

    assert_eq!(model.state.planner.timetable, vec![statistik_lecture()]);
}

#[test]
pub(super) fn the_homework_screen_gets_the_timetable_beside_its_items() {
    // BUG-0043: the homework planner lists the lessons beside the due items.
    let (vault, _model, _worker) = opened("tt-homework");
    let path = vault.path.display().to_string();
    {
        let (mut session, _) = studyfrog_service::session::open_vault(&path).unwrap();
        save_timetable_entry_checked(&mut session, statistik_lecture()).unwrap();
    }
    let mut model = Model::default();
    model.state.app.tutorial_offered = true;
    let mut worker = worker_new(None);
    run_to_idle(
        &mut model,
        &mut worker,
        vec![Effect::Vault(EffectVault::OpenVault(path))],
    );
    send(
        &mut model,
        &mut worker,
        studyfrog_ui::msg::Msg::Vault(MsgVault::Navigate(Screen::Homework)),
    );
    assert_eq!(model.state.planner.timetable, vec![statistik_lecture()]);
}
