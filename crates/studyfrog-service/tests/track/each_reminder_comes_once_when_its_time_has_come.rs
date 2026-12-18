use super::*;

#[test]
pub(super) fn each_reminder_comes_once_when_its_time_has_come() {
    let (_d, mut s) = vault("remind");
    let due = DueDate {
        date: date_new(2027, 3, 1).unwrap(),
        minute: 540,
        reminders: vec![60, 1440],
    };
    create_tracked(
        &mut s,
        &item(NewKind::Stack, "Exam", None),
        Some(&due),
        ids(6),
    )
    .unwrap();
    let at = |d: u8, h: i64, m: i64| {
        let day = studyfrog_core::civil::date_to_days(date_new(2027, 2, d).unwrap());
        UnixMs(day * 86_400_000 + (h * 60 + m) * 60_000)
    };
    assert!(
        take_due_reminders(&s, at(27, 8, 0), 0)
            .unwrap()
            .sessions
            .is_empty(),
        "a day and an hour early is too early"
    );
    let day_before = take_due_reminders(&s, at(28, 9, 5), 0).unwrap().sessions;
    assert_eq!(
        day_before
            .iter()
            .map(|r| r.minutes_before)
            .collect::<Vec<_>>(),
        [1440]
    );
    assert!(
        take_due_reminders(&s, at(28, 9, 10), 0)
            .unwrap()
            .sessions
            .is_empty(),
        "shown once"
    );
    let march = UnixMs(
        studyfrog_core::civil::date_to_days(date_new(2027, 3, 1).unwrap()) * 86_400_000
            + 8 * 3_600_000
            + 30 * 60_000,
    );
    let hour = take_due_reminders(&s, march, 0).unwrap().sessions;
    assert_eq!(
        hour.iter().map(|r| r.minutes_before).collect::<Vec<_>>(),
        [60]
    );
    let after = UnixMs(march.0 + 3 * 3_600_000);
    assert!(
        take_due_reminders(&s, after, 0)
            .unwrap()
            .sessions
            .is_empty()
    );
    let _ = utc_to_local(after, 0);
}

#[test]
pub(super) fn imported_cards_and_the_library_card_form_get_board_cards_with_a_cap() {
    use studyfrog_ext::types::ImportedCard;
    use studyfrog_service::import::import_cards;
    use studyfrog_service::track::{MAX_BOARD_CARDS_PER_IMPORT, create_card_tracked, track_cards};
    let (_d, mut s) = vault("import");
    let cards: Vec<ImportedCard> = (0..30)
        .map(|n| ImportedCard {
            front: format!("front {n}"),
            back: "b".into(),
            ..ImportedCard::default()
        })
        .collect();
    let (info, report) = import_cards(&mut s, "deck", &cards, ids(9)).unwrap();
    assert_eq!(report.titles.len(), 30);
    assert!(track_cards(&mut s, &info, ("deck", &report.titles), ids(10)).is_empty());
    let board = board_or_default(&mut s, ids(11)).unwrap();
    let col = &board.columns[0].cards;
    assert_eq!(col.len(), MAX_BOARD_CARDS_PER_IMPORT + 1);
    assert_eq!(col.last().unwrap().title, "5 more cards in Deck");
    assert_eq!(col[0].stack, Some(Uid(1)));

    create_card_tracked(&mut s, ("deck", "", "Capital of Peru?", "Lima"), ids(12)).unwrap();
    let board = board_or_default(&mut s, ids(13)).unwrap();
    assert!(
        board.columns[0]
            .cards
            .iter()
            .any(|c| c.title.starts_with("Card: Capital of Peru"))
    );
}
