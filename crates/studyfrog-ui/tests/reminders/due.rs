use super::*;

pub(super) fn due(minutes_before: u32) -> DueReminder {
    DueReminder {
        session: Uid(1),
        title: "Due: Exam prep".into(),
        date: date_new(2027, 3, 1).unwrap(),
        start_minute: 540,
        minutes_before,
    }
}

#[test]
pub(super) fn the_calendar_is_checked_on_the_first_tick_and_then_every_so_often() {
    let mut m = open_model();
    let mut checks = Vec::new();
    for tick in 0..=CHECK_EVERY {
        let fx = apply(&mut m, Msg::Vault(MsgVault::Tick));
        if fx.contains(&Effect::Vault(EffectVault::CheckReminders)) {
            checks.push(tick);
        }
        apply(&mut m, Msg::Vault(MsgVault::VaultPolled(Ok(None))));
    }
    assert_eq!(checks, [0, CHECK_EVERY]);
    assert!(
        apply(&mut Model::default(), Msg::Vault(MsgVault::Tick)).is_empty(),
        "no vault, no check"
    );
}

#[test]
pub(super) fn due_reminders_become_toasts_and_notifications_and_a_click_opens_the_calendar() {
    let mut m = open_model();
    assert!(
        apply(
            &mut m,
            Msg::Vault(MsgVault::RemindersDue(Ok(DueAll::default())))
        )
        .is_empty()
    );
    assert!(m.state.toasts.is_empty());
    let before = m.state.chrome.notifications.len();
    let sessions = vec![due(1440), due(60)];
    apply(
        &mut m,
        Msg::Vault(MsgVault::RemindersDue(Ok(DueAll {
            sessions,
            homework: Vec::new(),
        }))),
    );
    assert_eq!(m.state.toasts.len(), 2);
    assert_eq!(
        reminder_text(&due(1440)),
        "Due: Exam prep (in 1 day, 2027-03-01 09:00)"
    );
    assert_eq!(
        m.state.chrome.notifications.len() - before,
        2,
        "both are in the bell list"
    );
    let fx = apply(&mut m, Msg::Modal(ModalMsg::ToastClicked(0)));
    assert_eq!(m.state.screen, Screen::Calendar);
    assert!(fx.contains(&Effect::Planner(EffectPlanner::LoadSessions)));
    apply(
        &mut m,
        Msg::Vault(MsgVault::RemindersDue(Err("disk".into()))),
    );
    assert!(m.state.notice.unwrap().text.contains("disk"));
}

pub(super) fn create_form(m: &mut Model) {
    apply(m, Msg::Modal(ModalMsg::OpenCreateStack));
    apply(
        m,
        Msg::Modal(ModalMsg::Edit(Field::Title, "Exam prep".into())),
    );
}

#[test]
pub(super) fn a_stack_due_date_travels_with_the_create_request() {
    let mut m = open_model();
    create_form(&mut m);
    apply(
        &mut m,
        Msg::Modal(ModalMsg::Edit(Field::Due, "2027-03-01".into())),
    );
    apply(&mut m, Msg::Modal(ModalMsg::ToggleReminder(60)));
    apply(&mut m, Msg::Modal(ModalMsg::ToggleReminder(1440))); // the default one goes off
    let fx = apply(&mut m, Msg::Modal(ModalMsg::Submit));
    let [
        Effect::Import(EffectImport::CreateItem {
            kind, due: Some(d), ..
        }),
    ] = &fx[..]
    else {
        panic!("{fx:?}")
    };
    assert_eq!(*kind, NewKind::Stack);
    assert_eq!(
        (d.date, d.minute, d.reminders.clone()),
        (date_new(2027, 3, 1).unwrap(), 540, vec![60])
    );
}

#[test]
pub(super) fn a_wrong_date_is_refused_and_no_date_means_no_deadline() {
    let mut m = open_model();
    create_form(&mut m);
    apply(
        &mut m,
        Msg::Modal(ModalMsg::Edit(Field::Due, "soon".into())),
    );
    assert!(apply(&mut m, Msg::Modal(ModalMsg::Submit)).is_empty());
    let Some(Modal::Create(f)) = &m.state.modal else {
        panic!()
    };
    assert!(f.error.as_deref().unwrap().contains("2026-12-31"));
    apply(
        &mut m,
        Msg::Modal(ModalMsg::Edit(Field::Due, String::new())),
    );
    let fx = apply(&mut m, Msg::Modal(ModalMsg::Submit));
    assert!(matches!(
        &fx[..],
        [Effect::Import(EffectImport::CreateItem { due: None, .. })]
    ));
}
