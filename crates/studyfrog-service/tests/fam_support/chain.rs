use super::*;

pub fn chain(dir: &Dir, ratings: &[Rating], settings: &VaultSettings, o: &Opts) -> Chain {
    let (mut session, _) = open_vault(dir.0.to_str().unwrap()).unwrap();
    if let Some(at) = o.exam_at {
        let entry = Session {
            id: Uid(0xE),
            title: "Exam".into(),
            stack: Some(Uid(1)),
            start: LocalTime {
                date: date_from_days(at.div_euclid(DAY)),
                minute: 600,
            },
            duration_min: 60,
            repeat: Repeat::Never,
            ends: Ends::Forever,
            cancelled: Vec::new(),
            notes: String::new(),
            kind: EventKind::Exam,
            reminders: Vec::new(),
        };
        save_session(&mut session.conn, &entry).unwrap();
    }
    if o.views {
        for h in 0..60 {
            let at = UnixMs(START + 3 * DAY + h * 3_600_000);
            let e = ViewEvent {
                item: ITEM,
                kind: ViewKind::View,
                at,
                active_ms: 20_000,
                expected_ms: None,
            };
            insert_view(&session.conn, &e).unwrap();
        }
    }
    let mut out = Chain {
        intervals: Vec::new(),
        stored: Vec::new(),
        starts: Vec::new(),
    };
    let mut now = START;
    for (i, r) in ratings.iter().enumerate() {
        let before = load_mem_state(&session.conn, ITEM).unwrap();
        rate(&mut session.conn, (i as u32, *r, o.timing), now, settings);
        let (due, stored) = if o.sm2 {
            let s = load_sm2_state(&session.conn, ITEM).unwrap().unwrap();
            (s.due.0, s.state.interval_days as f32)
        } else {
            let m = load_mem_state(&session.conn, ITEM).unwrap().unwrap();
            let plain = apply_rating(before.as_ref(), ITEM, *r, UnixMs(now), &params_default()).1;
            assert_eq!(
                m.state,
                plain.state,
                "familiarity never changes the stored memory state (review {})",
                i + 1
            );
            (m.due.0, m.state.stability)
        };
        out.starts.push(now);
        out.intervals.push((due - now) / DAY);
        out.stored.push(stored);
        now = due;
    }
    out
}

pub fn off() -> VaultSettings {
    VaultSettings {
        familiarity_strength: 0.0,
        ..vault_settings_default()
    }
}

pub fn on() -> VaultSettings {
    vault_settings_default()
}
