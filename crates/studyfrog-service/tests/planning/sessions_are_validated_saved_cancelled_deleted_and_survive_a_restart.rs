use super::*;

#[test]
pub(super) fn sessions_are_validated_saved_cancelled_deleted_and_survive_a_restart() {
    let d = vault("sessions");
    let (mut s, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    let reason = |r: Result<_, ServiceError>| match r {
        Err(ServiceError::Invalid(m)) => m,
        other => panic!("expected a refusal: {other:?}"),
    };
    assert!(
        reason(save_session_checked(
            &mut s,
            Session {
                title: " ".into(),
                ..session(1)
            }
        ))
        .contains("title")
    );
    assert!(
        reason(save_session_checked(
            &mut s,
            Session {
                duration_min: 0,
                ..session(1)
            }
        ))
        .contains("duration")
    );
    assert!(
        reason(save_session_checked(
            &mut s,
            Session {
                ends: Ends::After(0),
                ..session(1)
            }
        ))
        .contains("occurrences")
    );
    assert!(
        list_sessions(&s).unwrap().is_empty(),
        "refused sessions are not stored"
    );

    save_session_checked(&mut s, session(1)).unwrap();
    save_session_checked(
        &mut s,
        Session {
            title: "Second".into(),
            start: LocalTime {
                date: date_new(2026, 12, 1).unwrap(),
                minute: 0,
            },
            ..session(2)
        },
    )
    .unwrap();
    let after = cancel_occurrence(&mut s, Uid(1), date_new(2026, 11, 10).unwrap()).unwrap();
    assert_eq!(after[0].cancelled, [date_new(2026, 11, 10).unwrap()]);
    assert_eq!(
        cancel_occurrence(&mut s, Uid(1), date_new(2026, 11, 10).unwrap()).unwrap()[0]
            .cancelled
            .len(),
        1,
        "cancelling twice is harmless"
    );

    drop(s); // restart
    let (mut s, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    let all = list_sessions(&s).unwrap();
    assert_eq!(
        all.iter().map(|x| x.title.as_str()).collect::<Vec<_>>(),
        ["Review", "Second"]
    );
    assert_eq!(delete_session_checked(&mut s, Uid(2)).unwrap().len(), 1);
    assert!(matches!(
        delete_session_checked(&mut s, Uid(2)),
        Err(ServiceError::Invalid(_))
    ));
}

#[test]
pub(super) fn the_board_is_created_once_changed_through_commands_and_survives_a_restart() {
    let d = vault("board");
    let (mut s, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    let first = board_or_default(&mut s, ids(1)).unwrap();
    assert_eq!(
        first
            .columns
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>(),
        ["Backlog", "Doing", "Review", "Done"]
    );
    assert_eq!(
        board_or_default(&mut s, ids(99)).unwrap(),
        first,
        "later calls read the stored board, not new ids"
    );

    let backlog = first.columns[0].id;
    let mut board = first;
    for (i, title) in ["one", "two", "three", "four"].into_iter().enumerate() {
        board = apply_board_op(
            &mut s,
            &BoardOp::AddCard {
                column: backlog,
                title: title.into(),
            },
            ids(10 + i as u8),
        )
        .unwrap();
    }
    let cards: Vec<Uid> = board.columns[0].cards.iter().map(|c| c.id).collect();
    assert_eq!(cards.len(), 4);
    for id in &cards[..3] {
        apply_board_op(&mut s, &BoardOp::Push(*id, MoveMode::Strict), ids(50)).unwrap();
    }
    let refused = apply_board_op(&mut s, &BoardOp::Push(cards[3], MoveMode::Strict), ids(50));
    assert!(
        matches!(&refused, Err(ServiceError::Invalid(m)) if m.contains("\"Doing\" is full") && m.contains('3')),
        "{refused:?}"
    );
    let forced =
        apply_board_op(&mut s, &BoardOp::Push(cards[3], MoveMode::Force), ids(50)).unwrap();
    assert_eq!(over_limit(&forced).len(), 1);

    drop(s); // restart
    let (mut s, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    let again = board_or_default(&mut s, ids(7)).unwrap();
    assert_eq!(again, forced, "the board is exactly as it was left");
    assert_eq!(find_card(&again, cards[3]).map(|p| p.0), Some(1));
}
